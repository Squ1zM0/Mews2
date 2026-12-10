// POST /api/coach-session — the coach memory endpoint for the Live Voice
// Chat life coach (ui/app/live-voice-chat.html).
//
// One profile and one memory per person, behind the same sign-in front
// door as coach-reply (migration 023 auth + migration 024 memory tables).
// The page sends Authorization: Bearer <access_token> (Supabase Auth
// JWT); this verifies it against GoTrue (GET /auth/v1/user) using the
// server-side env vars already set on Vercel (SUPABASE_URL,
// SUPABASE_SERVICE_ROLE_KEY — the service key is only the apikey for
// the Auth call and the PostgREST calls, never returned). No token, or
// a token GoTrue rejects, answers 401 and nothing else runs. user_id is
// set from the verified token on every write and filters every read; a
// client-supplied user_id in the body is ignored by design.
//
// The database is the source of truth. Verbatim turns are stored, never
// loaded wholesale into the prompt: resume returns a ~400-600 word block
// (profile summary + last session summary + open practice + due
// reminders) and the open session's recent turns for bubble rebuild.
//
// Actions (JSON body, POST only):
//   { action: "resume" }
//       Load the profile block, open (or start) the session, backfill
//       one orphaned open session if one exists, return recent turns.
//   { action: "turn", session_id, seq, role, text }
//       Persist one turn. UNIQUE (session_id, seq, role) makes retries
//       no-ops (409 = already stored). Fire-and-forget from the page.
//   { action: "end", session_id }
//       Session-end summary: ONE extra Nemotron call, off the live path.
//       Writes the session summary, updates coach_profile and
//       coach_facts (supersede-not-overwrite, contradiction-flagged).
//   { action: "end", dry_run: true, turns: [{role, text}] }
//       Proof mode: runs the same summary prompt and returns the parsed
//       JSON WITHOUT touching any profile/session/fact table. This is
//       how the summary call is proven clean before it touches a real
//       profile (see scripts/session-summary-test.md).
//   { action: "review_practice", session_id, done }
//       Mark the last session's practice reviewed (done true/false).
//       practice_done stays NULL until the next session reviews it.
//   { action: "export" }
//       Markdown export of profile + session summaries (companion view).
// GET answers a health probe { ok, configured, brain } — whether the
// Supabase vars and the NVIDIA key are present, never user data.
//
// Server env vars required: SUPABASE_URL, SUPABASE_SERVICE_ROLE_KEY
// (both already set on Vercel, Production); NVIDIA_API_KEY (already set)
// for "end" and orphan backfill only. If the tables have not been
// applied yet, actions answer 503 with setup:true — never a secret,
// never a stack trace, never the raw DB detail.
//
// Session lifecycle: a session opens on first turn / mic start (resume
// creates it), closes on Stop (the page calls "end"), on pagehide beacon
// (same call, keepalive), or after 30 minutes of inactivity (the next
// resume treats the stale open session as an orphan, backfills its
// summary with one extra model call, closes it, and opens a fresh one).
//
// Vercel Node Serverless Function (zero dependencies, global fetch).
// Written in plain-JS style so `node --check` passes on the file itself.

// Per-person auth (Dec 9, 2026: email + Passkey, Freddy) — same pattern
// as api/coach-notes.ts and api/coach-reply.ts. Every call here requires
// a signed-in user; the verified user id scopes everything below.
async function verifyAuth(req) {
  var auth = req.headers && req.headers.authorization
    ? String(req.headers.authorization)
    : "";
  var m = /^Bearer\s+(.+)$/.exec(auth);
  if (!m) return null;
  var token = m[1].trim();
  if (!token) return null;
  var url = process.env.SUPABASE_URL;
  var key = process.env.SUPABASE_SERVICE_ROLE_KEY;
  if (!url || !key) return null;
  var r;
  try {
    r = await fetch(url.replace(/\/$/, "") + "/auth/v1/user", {
      headers: { apikey: key, Authorization: "Bearer " + token },
    });
  } catch (e) {
    return null;
  }
  if (!r.ok) return null;
  var u = null;
  try {
    u = await r.json();
  } catch (e) {
    u = null;
  }
  if (!u || typeof u.id !== "string" || !u.id) return null;
  return { id: u.id, email: typeof u.email === "string" ? u.email : null };
}

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

function setupError() {
  return {
    error:
      "Coach memory is not set up yet. Migration 024 (coach_profile, " +
      "coach_sessions, coach_turns, coach_facts, coach_books, " +
      "coach_concepts) has not been applied, or SUPABASE_URL / " +
      "SUPABASE_SERVICE_ROLE_KEY is missing on the server.",
    setup: true,
    tableMissing: true,
  };
}

var NVIDIA_URL = "https://integrate.api.nvidia.com/v1/chat/completions";
var MODEL = "nvidia/nemotron-3.5-lightning-30b-a3b";
var SUMMARY_MAX_TOKENS = 1024; // same budget as a live turn; thinking off
var FETCH_TIMEOUT_MS = 9000; // under the 10s default serverless limit
var INACTIVITY_CLOSE_MS = 30 * 60 * 1000; // 30-min inactivity closes a session
var RESUME_BLOCK_MAX_WORDS = 600;

// Cut text to a word budget without ending mid-sentence where possible.
function truncateWords(text, maxWords) {
  if (typeof text !== "string") return "";
  var words = text.split(/\s+/).filter(Boolean);
  if (words.length <= maxWords) return text;
  var cut = words.slice(0, maxWords).join(" ");
  var end = -1;
  for (var i = cut.length - 1; i >= 0; i--) {
    var ch = cut[i];
    if (ch === "." || ch === "!" || ch === "?") { end = i + 1; break; }
  }
  if (end > 0) return cut.slice(0, end);
  return cut;
}

function wordCount(text) {
  if (typeof text !== "string") return 0;
  return text.split(/\s+/).filter(Boolean).length;
}

// Reasoning models can leak a <think> block into content; drop it.
function stripThink(text) {
  if (typeof text !== "string") return "";
  return text.replace(/<think>[\s\S]*?<\/think>/gi, "").trim();
}

// Escape literal newlines/tabs inside JSON strings only — same rescue
// as api/coach-reply.ts extractReplyJson (long model replies put real
// newlines inside strings, which strict JSON rejects).
function escapeNewlinesInStrings(s) {
  var out = "";
  var inStr = false;
  for (var i = 0; i < s.length; i++) {
    var ch = s[i];
    if (inStr) {
      if (ch === "\\" && i + 1 < s.length) { out += ch + s[i + 1]; i++; continue; }
      if (ch === '"') { inStr = false; out += ch; continue; }
      if (ch === "\n") { out += "\\n"; continue; }
      if (ch === "\r") { out += "\\r"; continue; }
      if (ch === "\t") { out += "\\t"; continue; }
      out += ch;
    } else {
      if (ch === '"') inStr = true;
      out += ch;
    }
  }
  return out;
}

// Pull the summary JSON out of a model completion. Returns the parsed
// object or null. Same tolerant shape as coach-reply's extractor.
function extractSummaryJson(text) {
  var t = stripThink(text);
  if (!t) return null;
  var m = t.match(/```(?:json)?\s*([\s\S]*?)\s*```/i);
  if (m) t = m[1];
  var start = t.indexOf("{");
  var end = t.lastIndexOf("}");
  if (start < 0 || end <= start) return null;
  var raw = t.slice(start, end + 1);
  try {
    return JSON.parse(raw);
  } catch (e) {
    try {
      return JSON.parse(escapeNewlinesInStrings(raw));
    } catch (e2) {
      return null;
    }
  }
}

function cleanText(v, max) {
  return typeof v === "string" ? v.trim().slice(0, max || 4000) : "";
}

// The session-end summary prompt. The model gets the verbatim turns
// (capped by the caller), the current living profile summary, and the
// ACTIVE facts — and must flag contradictions instead of silently
// overwriting: when a new fact contradicts a stored one, it names both
// and resolves supersede (new wins, old row kept) or keep_old (new fact
// is wrong / a one-off, old row stands). practice_done is NOT set here:
// it stays NULL until the next session reviews the practice.
var SUMMARY_SYSTEM =
  "You are the session summarizer for a professional life coach. " +
  "You receive the verbatim transcript of one coaching session, the " +
  "client's current living profile summary, and their active stored " +
  "facts. Write the session's durable memory — nothing else. " +
  "Respond with ONLY a JSON object, no other text: " +
  "{\"summary\": \"150-300 word summary of what happened, what mattered, " +
  "and what was agreed — plain prose, no bullet list\", " +
  "\"highlights\": [\"up to 5 short highlights\"], " +
  "\"new_facts\": [{\"kind\": \"fact|preference|decision|relationship|commitment\", " +
  "\"fact\": \"one durable claim in the client's own terms\", \"confidence\": 0.0-1.0}], " +
  "\"contradictions\": [{\"old_fact\": \"stored fact, copied exactly\", " +
  "\"new_fact\": \"the contradicting claim from this session\", " +
  "\"resolution\": \"supersede|keep_old\"}], " +
  "\"open_loops\": [\"things left open to pick up next session\"], " +
  "\"practice_assigned\": \"the practice agreed this session, or empty string\", " +
  "\"profile_summary\": \"300-500 word updated living summary of this person, " +
  "carrying forward what still holds from the old summary and folding in this session\"}. " +
  "Rules: only record facts the client actually stated or clearly agreed to — " +
  "never invent profile details. If a new claim contradicts a stored fact, " +
  "it MUST appear in contradictions with the stored fact copied exactly; " +
  "never silently replace a stored fact. A one-off or a joke is not a fact. " +
  "Keep the summary 150-300 words. Attribute coaching ideas to their books " +
  "and authors when named (A Guide to the Good Life is by William B. Irvine; " +
  "The Untethered Soul is by Michael A. Singer).";

export default async function handler(req, res) {
  if (req.method === "GET") {
    return json(res, 200, {
      ok: true,
      configured: !!(process.env.SUPABASE_URL && process.env.SUPABASE_SERVICE_ROLE_KEY),
      brain: !!process.env.NVIDIA_API_KEY,
    });
  }
  if (req.method !== "POST") {
    res.setHeader("Allow", "GET, POST");
    return json(res, 405, { error: "method not allowed" });
  }

  var authUser = await verifyAuth(req);
  if (!authUser) {
    return json(res, 401, { error: "Sign in required." });
  }
  var userId = authUser.id;

  var url = process.env.SUPABASE_URL;
  var key = process.env.SUPABASE_SERVICE_ROLE_KEY;
  if (!url || !key) return json(res, 503, setupError());
  var base = url.replace(/\/$/, "") + "/rest/v1";
  var headers = {
    apikey: key,
    Authorization: "Bearer " + key,
    "Content-Type": "application/json",
  };

  // PostgREST helper. Returns {data} / {netError} / {tableMissing} /
  // {dbError, status}. A 409 on insert is surfaced as {conflict:true}
  // so the caller can treat a retried turn as a no-op.
  async function sb(table, path, method, payload, prefer) {
    var h = Object.assign({}, headers);
    if (prefer) h.Prefer = prefer;
    var r;
    try {
      r = await fetch(base + "/" + table + path, {
        method: method,
        headers: h,
        body: payload ? JSON.stringify(payload) : undefined,
      });
    } catch (e) {
      return { netError: true };
    }
    var data = null;
    try {
      data = await r.json();
    } catch (e) {
      data = null;
    }
    if (!r.ok) {
      if (r.status === 409) return { conflict: true, data: data };
      if (r.status === 404 || (data && data.code === "PGRST205")) {
        return { tableMissing: true };
      }
      return { dbError: true, status: r.status, data: data };
    }
    return { data: data };
  }

  // Best-effort telemetry / failure note into debug_logs. A write
  // failure here never fails the caller's request — it is swallowed.
  // kind is constrained to manual/auto/error (migration 022), so
  // telemetry rows use kind "auto" with a TELEMETRY prefix.
  async function debugNote(text) {
    try {
      await sb("debug_logs", "", "POST", {
        kind: "auto",
        text: String(text).slice(0, 4000),
        user_id: userId,
      }, "return=representation");
    } catch (e) { /* never fail the request for a log line */ }
  }

  var body = req.body;
  if (typeof body === "string") {
    try {
      body = JSON.parse(body);
    } catch (e) {
      return json(res, 400, { error: "Invalid JSON body." });
    }
  }
  body = body || {};
  var action = typeof body.action === "string" ? body.action : "";

  function tableMissing(res, out) {
    if (out.tableMissing) { json(res, 503, setupError()); return true; }
    return false;
  }
  function dbFail(res, out, msg) {
    if (out.netError || out.dbError) {
      json(res, 502, { error: msg || "Could not reach the database. Try again." });
      return true;
    }
    return false;
  }

  // One Nemotron call for a session summary. turns: [{role, text}].
  // Returns {summary} (parsed + validated) or {error}.
  async function summarizeSession(turns, profileSummary, activeFacts) {
    var nvidiaKey = process.env.NVIDIA_API_KEY;
    if (!nvidiaKey) return { error: "brain_not_configured" };
    var transcript = turns.map(function (t) {
      var who = t.role === "assistant" ? "Coach" : t.role === "tool" ? "Tool" : "Client";
      return who + ": " + String(t.text || "").slice(0, 2000);
    }).join("\n");
    var factsBlock = (activeFacts || []).map(function (f) {
      return "- (" + f.kind + ") " + f.fact;
    }).join("\n") || "(no stored facts yet)";
    var userContent =
      "CURRENT PROFILE SUMMARY:\n" + (profileSummary || "(first session — no profile yet)") +
      "\n\nACTIVE STORED FACTS:\n" + factsBlock +
      "\n\nSESSION TRANSCRIPT:\n" + transcript;
    var controller = null;
    var timer = null;
    try {
      controller = new AbortController();
      timer = setTimeout(function () { controller.abort(); }, FETCH_TIMEOUT_MS);
    } catch (e) {
      controller = null;
    }
    var r;
    try {
      r = await fetch(NVIDIA_URL, {
        method: "POST",
        headers: {
          Authorization: "Bearer " + nvidiaKey,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          model: MODEL,
          messages: [
            { role: "system", content: SUMMARY_SYSTEM },
            { role: "user", content: userContent },
          ],
          max_tokens: SUMMARY_MAX_TOKENS,
          temperature: 0.3,
          stream: false,
          chat_template_kwargs: { thinking: false },
        }),
        signal: controller ? controller.signal : undefined,
      });
    } catch (e) {
      if (timer) clearTimeout(timer);
      return { error: "brain_unreachable" };
    }
    if (timer) clearTimeout(timer);
    var data = null;
    try {
      data = await r.json();
    } catch (e) {
      data = null;
    }
    if (!r.ok) return { error: "brain_error", status: r.status };
    var choice = data && data.choices && data.choices[0] ? data.choices[0] : null;
    var content = choice && choice.message && typeof choice.message.content === "string"
      ? choice.message.content
      : "";
    content = stripThink(content);
    if (!content) return { error: "brain_empty" };
    var parsed = extractSummaryJson(content);
    if (!parsed || typeof parsed !== "object") return { error: "summary_unparseable" };
    // Validate the shape before anything touches a real profile.
    if (typeof parsed.summary !== "string" || wordCount(parsed.summary) < 50) {
      return { error: "summary_too_short" };
    }
    if (wordCount(parsed.summary) > 300) {
      parsed.summary = truncateWords(parsed.summary, 300);
    }
    if (typeof parsed.profile_summary !== "string" || !parsed.profile_summary.trim()) {
      parsed.profile_summary = profileSummary || parsed.summary;
    }
    if (!Array.isArray(parsed.highlights)) parsed.highlights = [];
    if (!Array.isArray(parsed.new_facts)) parsed.new_facts = [];
    if (!Array.isArray(parsed.contradictions)) parsed.contradictions = [];
    if (!Array.isArray(parsed.open_loops)) parsed.open_loops = [];
    if (typeof parsed.practice_assigned !== "string") parsed.practice_assigned = "";
    parsed.highlights = parsed.highlights.filter(function (x) { return typeof x === "string"; }).slice(0, 5);
    parsed.new_facts = parsed.new_facts.filter(function (f) {
      return f && typeof f.fact === "string" && f.fact.trim() &&
        ["fact", "preference", "decision", "relationship", "commitment"].indexOf(f.kind) >= 0;
    }).slice(0, 20);
    parsed.contradictions = parsed.contradictions.filter(function (c) {
      return c && typeof c.old_fact === "string" && typeof c.new_fact === "string" &&
        (c.resolution === "supersede" || c.resolution === "keep_old");
    }).slice(0, 20);
    return { summary: parsed };
  }

  // Write a validated summary into the DB: close the session, upsert
  // facts (supersede-not-overwrite), update the living profile.
  // Returns {ok:true} or {error}.
  async function applySummary(sessionId, parsed, source) {
    var now = new Date().toISOString();
    // 1) New facts first, so contradictions can point at them.
    var insertedByFact = {};
    for (var i = 0; i < parsed.new_facts.length; i++) {
      var nf = parsed.new_facts[i];
      var conf = typeof nf.confidence === "number" ? Math.max(0, Math.min(1, nf.confidence)) : 1;
      var ins = await sb("coach_facts", "", "POST", {
        user_id: userId,
        kind: nf.kind,
        fact: nf.fact.trim().slice(0, 2000),
        confidence: conf,
        source: source || ("session:" + sessionId),
      }, "return=representation");
      if (ins.tableMissing) return { error: "tableMissing" };
      if (ins.dbError || ins.netError) return { error: "db" };
      var row = Array.isArray(ins.data) && ins.data[0] ? ins.data[0] : null;
      if (row) insertedByFact[nf.fact.trim().toLowerCase()] = row.id;
    }
    // 2) Contradictions: match the stored fact by exact text (trimmed,
    // case-insensitive). Supersede only when the model said supersede
    // AND the old row is still active. A match that is not found is
    // logged, never silently dropped — the new fact above already stands.
    var active = await sb("coach_facts",
      "?user_id=eq." + encodeURIComponent(userId) +
      "&superseded_by=is.null&order=created_at.desc&limit=100" +
      "&select=id,fact", "GET");
    if (active.tableMissing) return { error: "tableMissing" };
    if (active.dbError || active.netError) return { error: "db" };
    var activeRows = Array.isArray(active.data) ? active.data : [];
    for (var j = 0; j < parsed.contradictions.length; j++) {
      var c = parsed.contradictions[j];
      var oldRow = null;
      for (var k = 0; k < activeRows.length; k++) {
        if (String(activeRows[k].fact || "").trim().toLowerCase() === c.old_fact.trim().toLowerCase()) {
          oldRow = activeRows[k];
          break;
        }
      }
      if (!oldRow) {
        await debugNote("TELEMETRY summary contradiction with no stored match (session " + sessionId + "): old=" + c.old_fact.slice(0, 200) + " new=" + c.new_fact.slice(0, 200));
        continue;
      }
      if (c.resolution === "supersede") {
        var replacement = insertedByFact[c.new_fact.trim().toLowerCase()] || null;
        var upd = await sb("coach_facts",
          "?id=eq." + encodeURIComponent(oldRow.id) +
          "&user_id=eq." + encodeURIComponent(userId),
          "PATCH", { superseded_by: replacement });
        if (upd.tableMissing) return { error: "tableMissing" };
        if (upd.dbError || upd.netError) return { error: "db" };
      }
      // keep_old: nothing to write — the old row stands, the new claim
      // is recorded only if it arrived as a new_fact (it did not, or
      // it did and now stands alongside; the contradiction record lives
      // in the session summary via the debug note below).
    }
    if (parsed.contradictions.length) {
      await debugNote("TELEMETRY summary contradictions (session " + sessionId + "): " +
        parsed.contradictions.map(function (x) { return x.resolution + ": " + x.old_fact.slice(0, 120); }).join(" | ").slice(0, 3000));
    }
    // 3) Close the session.
    var closed = await sb("coach_sessions",
      "?id=eq." + encodeURIComponent(sessionId) +
      "&user_id=eq." + encodeURIComponent(userId),
      "PATCH", {
        status: "closed",
        summary: parsed.summary,
        highlights: parsed.highlights,
        practice_assigned: parsed.practice_assigned || null,
        practice_done: null,
        ended_at: now,
        updated_at: now,
      });
    if (closed.tableMissing) return { error: "tableMissing" };
    if (closed.dbError || closed.netError) return { error: "db" };
    // 4) Update the living profile (upsert; version +1 on update).
    var prof = await sb("coach_profile",
      "?user_id=eq." + encodeURIComponent(userId) + "&select=user_id,version", "GET");
    if (prof.tableMissing) return { error: "tableMissing" };
    if (prof.dbError || prof.netError) return { error: "db" };
    var existing = Array.isArray(prof.data) && prof.data[0] ? prof.data[0] : null;
    var factsCache = {};
    for (var f = 0; f < parsed.new_facts.length; f++) {
      factsCache[parsed.new_facts[f].kind] = factsCache[parsed.new_facts[f].kind] || [];
      factsCache[parsed.new_facts[f].kind].push(parsed.new_facts[f].fact);
    }
    var loops = parsed.open_loops.map(function (t) {
      return { text: String(t).slice(0, 500), opened_at: now, session_id: sessionId };
    });
    var practice = parsed.practice_assigned
      ? { text: parsed.practice_assigned, assigned_at: now, session_id: sessionId }
      : {};
    if (existing) {
      var up = await sb("coach_profile",
        "?user_id=eq." + encodeURIComponent(userId),
        "PATCH", {
          summary: truncateWords(parsed.profile_summary, 500),
          facts: factsCache,
          open_loops: loops,
          current_practice: practice,
          version: (existing.version || 1) + 1,
          updated_at: now,
        });
      if (up.tableMissing) return { error: "tableMissing" };
      if (up.dbError || up.netError) return { error: "db" };
    } else {
      var cr = await sb("coach_profile", "", "POST", {
        user_id: userId,
        summary: truncateWords(parsed.profile_summary, 500),
        facts: factsCache,
        open_loops: loops,
        current_practice: practice,
        version: 1,
      }, "return=representation");
      if (cr.tableMissing) return { error: "tableMissing" };
      if (cr.dbError || cr.netError) return { error: "db" };
    }
    return { ok: true };
  }

  // Load the turns of a session (oldest first, cap 100).
  async function loadTurns(sessionId) {
    var out = await sb("coach_turns",
      "?session_id=eq." + encodeURIComponent(sessionId) +
      "&user_id=eq." + encodeURIComponent(userId) +
      "&order=seq.asc&limit=100&select=seq,role,text,created_at", "GET");
    if (out.tableMissing || out.dbError || out.netError) return { error: out };
    return { turns: Array.isArray(out.data) ? out.data : [] };
  }

  // ================================================================ resume
  if (action === "resume") {
    var profRes = await sb("coach_profile",
      "?user_id=eq." + encodeURIComponent(userId) + "&select=*", "GET");
    if (tableMissing(res, profRes)) return;
    if (dbFail(res, profRes, "Could not read your profile. Try again.")) return;
    var profile = Array.isArray(profRes.data) && profRes.data[0] ? profRes.data[0] : null;

    // Last closed session with a summary (the "what we did last time").
    var lastRes = await sb("coach_sessions",
      "?user_id=eq." + encodeURIComponent(userId) +
      "&status=eq.closed&order=started_at.desc&limit=1" +
      "&select=id,summary,practice_assigned,practice_done,started_at,ended_at", "GET");
    if (tableMissing(res, lastRes)) return;
    if (dbFail(res, lastRes, "Could not read your sessions. Try again.")) return;
    var lastClosed = Array.isArray(lastRes.data) && lastRes.data[0] ? lastRes.data[0] : null;

    // Open sessions, newest first.
    var openRes = await sb("coach_sessions",
      "?user_id=eq." + encodeURIComponent(userId) +
      "&status=eq.open&order=started_at.desc&select=id,started_at,updated_at", "GET");
    if (tableMissing(res, openRes)) return;
    if (dbFail(res, openRes, "Could not read your sessions. Try again.")) return;
    var openSessions = Array.isArray(openRes.data) ? openRes.data : [];

    var nowMs = Date.now();
    var backfilled = null;
    var backfillFailed = false;
    var currentSession = null;

    // Stale open sessions are orphans (abrupt end, no summary): the
    // newest stale one gets its summary now — one extra model call
    // only when an orphan exists. A backfill failure never blocks resume.
    var fresh = [];
    var orphans = [];
    for (var oi = 0; oi < openSessions.length; oi++) {
      var s = openSessions[oi];
      var lastActivity = Math.max(
        new Date(s.updated_at || s.started_at).getTime(),
        new Date(s.started_at).getTime()
      );
      if (nowMs - lastActivity > INACTIVITY_CLOSE_MS) orphans.push(s);
      else fresh.push(s);
    }
    if (fresh.length) {
      currentSession = fresh[0];
      // Any extra fresh open sessions (double resume race) are left
      // alone — the newest one is current; the rest age into orphans.
    }
    if (orphans.length) {
      var orphan = orphans[0];
      var oTurns = await loadTurns(orphan.id);
      if (!oTurns.error && oTurns.turns.length >= 2) {
        var oFacts = await sb("coach_facts",
          "?user_id=eq." + encodeURIComponent(userId) +
          "&superseded_by=is.null&order=created_at.desc&limit=50&select=kind,fact", "GET");
        var oActive = (!oFacts.tableMissing && !oFacts.dbError && !oFacts.netError && Array.isArray(oFacts.data)) ? oFacts.data : [];
        var oSum = await summarizeSession(oTurns.turns, profile ? profile.summary : null, oActive);
        if (oSum.summary) {
          var applied = await applySummary(orphan.id, oSum.summary, "resume-backfill");
          if (applied.ok) {
            backfilled = { session_id: orphan.id, summary: oSum.summary.summary };
            // The backfilled session is now the "last session" for the block.
            lastClosed = { id: orphan.id, summary: oSum.summary.summary, practice_assigned: oSum.summary.practice_assigned, practice_done: null, started_at: orphan.started_at, ended_at: new Date().toISOString() };
          } else {
            backfillFailed = true;
            await debugNote("TELEMETRY resume backfill apply failed (session " + orphan.id + ")");
          }
        } else {
          backfillFailed = true;
          await debugNote("TELEMETRY resume backfill summary failed (session " + orphan.id + "): " + (oSum.error || "unknown"));
        }
      } else if (!oTurns.error && oTurns.turns.length < 2) {
        // Nothing substantive to summarize — close it quietly, no model call.
        await sb("coach_sessions",
          "?id=eq." + encodeURIComponent(orphan.id) +
          "&user_id=eq." + encodeURIComponent(userId),
          "PATCH", { status: "closed", ended_at: new Date().toISOString() });
        backfilled = { session_id: orphan.id, summary: null, note: "closed without summary — fewer than 2 turns" };
      } else {
        backfillFailed = true;
      }
    }

    var isNewSession = false;
    if (!currentSession) {
      var created = await sb("coach_sessions", "", "POST", {
        user_id: userId,
        status: "open",
      }, "return=representation");
      if (tableMissing(res, created)) return;
      if (dbFail(res, created, "Could not open a session. Try again.")) return;
      currentSession = Array.isArray(created.data) && created.data[0] ? created.data[0] : null;
      isNewSession = true;
      if (!currentSession) return json(res, 502, { error: "Could not open a session. Try again." });
    }

    // Recent turns of the current session — the page rebuilds bubbles
    // from these on load instead of starting over.
    var curTurns = await loadTurns(currentSession.id);
    var turns = curTurns.error ? [] : curTurns.turns.slice(-30);

    // Due reminders from coach_notes (same store the page already uses).
    var dueRes = await sb("coach_notes",
      "?kind=eq.reminder&done=eq.false&user_id=eq." + encodeURIComponent(userId) +
      "&due_at=lte." + encodeURIComponent(new Date().toISOString()) +
      "&order=due_at.asc&limit=5&select=id,text,due_at", "GET");
    var dueReminders = (!dueRes.tableMissing && !dueRes.dbError && !dueRes.netError && Array.isArray(dueRes.data)) ? dueRes.data : [];

    // The ~400-600 word block the model reads. Profile summary first,
    // then last session, then open practice, then due reminders, then
    // open loops. Truncated to the word budget at a sentence boundary.
    var parts = [];
    if (profile && profile.summary) {
      parts.push("ABOUT THIS PERSON (living summary):\n" + profile.summary);
    }
    if (lastClosed && lastClosed.summary) {
      parts.push("LAST SESSION:\n" + lastClosed.summary);
      if (lastClosed.practice_assigned && lastClosed.practice_done !== true) {
        parts.push("OPEN PRACTICE FROM LAST TIME: " + lastClosed.practice_assigned +
          " (review whether it was done before assigning more)");
      }
    }
    if (profile && profile.current_practice && profile.current_practice.text) {
      parts.push("CURRENT PRACTICE: " + profile.current_practice.text);
    }
    if (dueReminders.length) {
      parts.push("DUE REMINDERS:\n" + dueReminders.map(function (d) {
        return "- " + d.text + " (due " + d.due_at + ")";
      }).join("\n"));
    }
    if (profile && Array.isArray(profile.open_loops) && profile.open_loops.length) {
      parts.push("OPEN LOOPS:\n" + profile.open_loops.map(function (l) {
        return "- " + (typeof l === "string" ? l : (l.text || ""));
      }).join("\n"));
    }
    var profileBlock = truncateWords(parts.join("\n\n"), RESUME_BLOCK_MAX_WORDS);

    return json(res, 200, {
      ok: true,
      session_id: currentSession.id,
      is_new_session: isNewSession,
      resumed_from_open_session: !isNewSession && turns.length > 0,
      profile_block: profileBlock,
      profile_block_words: wordCount(profileBlock),
      profile: profile ? {
        summary: profile.summary,
        facts: profile.facts,
        open_loops: profile.open_loops,
        current_practice: profile.current_practice,
        version: profile.version,
      } : null,
      last_session_summary: lastClosed ? lastClosed.summary : null,
      last_session_practice: lastClosed ? {
        assigned: lastClosed.practice_assigned || null,
        done: typeof lastClosed.practice_done === "boolean" ? lastClosed.practice_done : null,
      } : null,
      turns: turns,
      due_reminders: dueReminders,
      backfilled: backfilled,
      backfill_failed: backfillFailed,
    });
  }

  // ================================================================== turn
  if (action === "turn") {
    var sessionId = typeof body.session_id === "string" ? body.session_id : "";
    var seq = typeof body.seq === "number" ? Math.floor(body.seq) : -1;
    var role = typeof body.role === "string" ? body.role : "";
    var text = cleanText(body.text, 4000);
    if (!sessionId) return json(res, 400, { error: "No session_id given." });
    if (seq < 0) return json(res, 400, { error: "No seq given." });
    if (role !== "user" && role !== "assistant" && role !== "tool") {
      return json(res, 400, { error: "role must be user, assistant, or tool." });
    }
    if (!text) return json(res, 400, { error: "No turn text given." });
    // The session must belong to this user — a turn can never land in
    // someone else's session, even with a guessed session id.
    var sess = await sb("coach_sessions",
      "?id=eq." + encodeURIComponent(sessionId) +
      "&user_id=eq." + encodeURIComponent(userId) +
      "&select=id,status", "GET");
    if (tableMissing(res, sess)) return;
    if (dbFail(res, sess, "Could not check the session. Try again.")) return;
    if (!Array.isArray(sess.data) || !sess.data[0]) {
      return json(res, 404, { error: "Session not found." });
    }
    if (sess.data[0].status !== "open") {
      return json(res, 409, { error: "Session is closed." });
    }
    var ins = await sb("coach_turns", "", "POST", {
      session_id: sessionId,
      user_id: userId,
      seq: seq,
      role: role,
      text: text,
    }, "return=representation");
    if (ins.tableMissing) { json(res, 503, setupError()); return; }
    if (ins.conflict) return json(res, 200, { ok: true, duplicate: true });
    if (ins.netError || ins.dbError) {
      return json(res, 502, { error: "Could not save the turn. Try again." });
    }
    // Touch the session so inactivity is measured from the last turn.
    await sb("coach_sessions",
      "?id=eq." + encodeURIComponent(sessionId) +
      "&user_id=eq." + encodeURIComponent(userId),
      "PATCH", { updated_at: new Date().toISOString() });
    return json(res, 200, { ok: true, duplicate: false });
  }

  // =================================================================== end
  if (action === "end") {
    // Proof mode: same summary prompt, same validation, ZERO writes.
    // The tester supplies turns; nothing is read from or written to
    // any profile/session/fact table. See scripts/session-summary-test.md.
    if (body.dry_run === true) {
      var dryTurns = Array.isArray(body.turns) ? body.turns.filter(function (t) {
        return t && typeof t.text === "string" && t.text.trim() &&
          (t.role === "user" || t.role === "assistant" || t.role === "tool");
      }).slice(0, 100) : [];
      if (dryTurns.length < 2) {
        return json(res, 400, { error: "dry_run needs at least 2 turns." });
      }
      var dry = await summarizeSession(dryTurns,
        typeof body.profile_summary === "string" ? body.profile_summary : null, []);
      if (dry.error) {
        return json(res, 502, { ok: false, dry_run: true, error: dry.error });
      }
      return json(res, 200, { ok: true, dry_run: true, summary: dry.summary });
    }

    var endSessionId = typeof body.session_id === "string" ? body.session_id : "";
    if (!endSessionId) return json(res, 400, { error: "No session_id given." });
    var endSess = await sb("coach_sessions",
      "?id=eq." + encodeURIComponent(endSessionId) +
      "&user_id=eq." + encodeURIComponent(userId) +
      "&select=id,status", "GET");
    if (tableMissing(res, endSess)) return;
    if (dbFail(res, endSess, "Could not check the session. Try again.")) return;
    if (!Array.isArray(endSess.data) || !endSess.data[0]) {
      return json(res, 404, { error: "Session not found." });
    }
    if (endSess.data[0].status === "closed") {
      var already = await sb("coach_sessions",
        "?id=eq." + encodeURIComponent(endSessionId) +
        "&user_id=eq." + encodeURIComponent(userId) +
        "&select=summary,highlights,practice_assigned,ended_at", "GET");
      var aRow = Array.isArray(already.data) && already.data[0] ? already.data[0] : null;
      return json(res, 200, { ok: true, already_closed: true, summary: aRow ? aRow.summary : null });
    }
    var endTurns = await loadTurns(endSessionId);
    if (endTurns.error) {
      if (tableMissing(res, endTurns.error)) return;
      return json(res, 502, { error: "Could not read the session turns. Try again." });
    }
    if (endTurns.turns.length < 2) {
      // Nothing substantive to summarize — close quietly, no model call.
      await sb("coach_sessions",
        "?id=eq." + encodeURIComponent(endSessionId) +
        "&user_id=eq." + encodeURIComponent(userId),
        "PATCH", { status: "closed", ended_at: new Date().toISOString() });
      return json(res, 200, { ok: true, closed_without_summary: true });
    }
    var eProf = await sb("coach_profile",
      "?user_id=eq." + encodeURIComponent(userId) + "&select=summary", "GET");
    var eProfileSummary = (!eProf.tableMissing && !eProf.dbError && !eProf.netError &&
      Array.isArray(eProf.data) && eProf.data[0]) ? eProf.data[0].summary : null;
    var eFacts = await sb("coach_facts",
      "?user_id=eq." + encodeURIComponent(userId) +
      "&superseded_by=is.null&order=created_at.desc&limit=50&select=kind,fact", "GET");
    var eActive = (!eFacts.tableMissing && !eFacts.dbError && !eFacts.netError && Array.isArray(eFacts.data)) ? eFacts.data : [];
    var eSum = await summarizeSession(endTurns.turns, eProfileSummary, eActive);
    if (eSum.error) {
      await debugNote("TELEMETRY session-end summary failed (session " + endSessionId + "): " + eSum.error);
      // The session stays OPEN so the next resume can backfill it —
      // a failed summary must never lose the session or silence the coach.
      return json(res, 502, { ok: false, error: "The session summary could not be written. It will be retried on your next visit.", summary_error: eSum.error });
    }
    var appliedEnd = await applySummary(endSessionId, eSum.summary, "session:" + endSessionId);
    if (appliedEnd.error === "tableMissing") { json(res, 503, setupError()); return; }
    if (appliedEnd.error) {
      return json(res, 502, { error: "The session summary could not be saved. It will be retried on your next visit." });
    }
    return json(res, 200, { ok: true, session_id: endSessionId, summary: eSum.summary });
  }

  // ======================================================= review_practice
  if (action === "review_practice") {
    var rpSessionId = typeof body.session_id === "string" ? body.session_id : "";
    if (!rpSessionId) return json(res, 400, { error: "No session_id given." });
    if (typeof body.done !== "boolean") {
      return json(res, 400, { error: "done must be true or false." });
    }
    var rp = await sb("coach_sessions",
      "?id=eq." + encodeURIComponent(rpSessionId) +
      "&user_id=eq." + encodeURIComponent(userId),
      "PATCH", { practice_done: body.done, updated_at: new Date().toISOString() });
    if (rp.tableMissing) { json(res, 503, setupError()); return; }
    if (rp.netError || rp.dbError) {
      return json(res, 502, { error: "Could not record the practice review. Try again." });
    }
    return json(res, 200, { ok: true, session_id: rpSessionId, practice_done: body.done });
  }

  // ================================================================ export
  if (action === "export") {
    var xProf = await sb("coach_profile",
      "?user_id=eq." + encodeURIComponent(userId) + "&select=*", "GET");
    if (tableMissing(res, xProf)) return;
    if (dbFail(res, xProf, "Could not read your profile. Try again.")) return;
    var xProfile = Array.isArray(xProf.data) && xProf.data[0] ? xProf.data[0] : null;
    var xFacts = await sb("coach_facts",
      "?user_id=eq." + encodeURIComponent(userId) +
      "&superseded_by=is.null&order=created_at.desc&limit=100&select=kind,fact,confidence,created_at", "GET");
    var xActiveFacts = (!xFacts.tableMissing && !xFacts.dbError && !xFacts.netError && Array.isArray(xFacts.data)) ? xFacts.data : [];
    var xSess = await sb("coach_sessions",
      "?user_id=eq." + encodeURIComponent(userId) +
      "&status=eq.closed&order=started_at.desc&limit=10" +
      "&select=summary,highlights,practice_assigned,practice_done,started_at,ended_at", "GET");
    var xSessions = (!xSess.tableMissing && !xSess.dbError && !xSess.netError && Array.isArray(xSess.data)) ? xSess.data : [];
    var md = [];
    md.push("# Coach memory export");
    md.push("");
    md.push("Exported " + new Date().toISOString() + ". The database stays the source of truth — this is a companion view, not a backup to edit.");
    md.push("");
    md.push("## Profile");
    md.push("");
    md.push(xProfile && xProfile.summary ? xProfile.summary : "(no profile yet)");
    md.push("");
    if (xActiveFacts.length) {
      md.push("## Active facts");
      md.push("");
      xActiveFacts.forEach(function (f) {
        md.push("- (" + f.kind + ") " + f.fact);
      });
      md.push("");
    }
    if (xProfile && Array.isArray(xProfile.open_loops) && xProfile.open_loops.length) {
      md.push("## Open loops");
      md.push("");
      xProfile.open_loops.forEach(function (l) {
        md.push("- " + (typeof l === "string" ? l : (l.text || "")));
      });
      md.push("");
    }
    if (xProfile && xProfile.current_practice && xProfile.current_practice.text) {
      md.push("## Current practice");
      md.push("");
      md.push(xProfile.current_practice.text);
      md.push("");
    }
    md.push("## Sessions (" + xSessions.length + " most recent closed)");
    md.push("");
    xSessions.forEach(function (s, i) {
      md.push("### Session " + (xSessions.length - i) + " — " + (s.started_at || "").slice(0, 10));
      md.push("");
      md.push(s.summary || "(no summary)");
      md.push("");
      if (s.practice_assigned) {
        md.push("Practice: " + s.practice_assigned +
          (s.practice_done === true ? " (done)" : s.practice_done === false ? " (not done)" : " (not yet reviewed)"));
        md.push("");
      }
    });
    return json(res, 200, { ok: true, markdown: md.join("\n") });
  }

  return json(res, 400, { error: "Unknown action." });
}

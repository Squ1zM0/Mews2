// POST /api/coach-notes — coaching notes and reminders for the Live
// Voice Chat life coach (ui/app/live-voice-chat.html).
//
// The browser page calls this with an action; the function talks to the
// Mews2 Supabase project (table public.coach_notes, migration
// data/migrations/021_coach_notes.sql) through PostgREST with the
// service_role key, server-side only. The key never leaves this function
// and is never logged or returned.
//
// Server env vars required: SUPABASE_URL, SUPABASE_SERVICE_ROLE_KEY
// (both already set on Vercel, Production, since Dec 6, 2026).
// If they are missing, or the coach_notes table has not been applied yet,
// this answers 503 with setup:true and a plain message — never a secret,
// never a stack trace.
//
// Actions (JSON body, POST only):
//   { action: "save_note",    text, topic? }
//   { action: "get_notes",    topic?, limit? }
//   { action: "set_reminder", text, minutes? | time? }  (time = "HH:MM" America/Denver)
//   { action: "get_due" }
//   { action: "mark_done",    id }
// If the table is missing, every action answers the same 503; the page
// falls back to on-device storage and says so.
//
// Vercel Node Serverless Function (zero dependencies, global fetch).

// Per-person auth (Dec 9, 2026: email + Passkey, Freddy): every call
// here requires a signed-in user, and every row is that user's own.
// The page sends Authorization: Bearer <access_token> (Supabase Auth
// JWT); this verifies it against GoTrue (GET /auth/v1/user) using the
// server-side env vars already set on Vercel (SUPABASE_URL,
// SUPABASE_SERVICE_ROLE_KEY — the service key is only the apikey for
// the Auth call, never returned). No token, or a token GoTrue rejects,
// answers 401. user_id is set from the verified token on every write
// and filters every read; a client-supplied user_id in the body is
// ignored by design. Requires migration 023 (user_id on coach_notes).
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
      "Coach notes are not set up yet. The Mews2 Supabase table coach_notes " +
      "(migration 021) has not been applied, or SUPABASE_URL / " +
      "SUPABASE_SERVICE_ROLE_KEY is missing on the server.",
    setup: true,
    tableMissing: true,
  };
}

// Next occurrence of wall-clock "HH:MM" in America/Denver, as a Date.
function nextDenverTime(hhmm) {
  var m = /^([01]\d|2[0-3]):([0-5]\d)$/.exec(hhmm);
  if (!m) return null;
  var fmt = new Intl.DateTimeFormat("en-US", {
    timeZone: "America/Denver",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  function parts(d) {
    var o = {};
    fmt.formatToParts(d).forEach(function (x) { o[x.type] = x.value; });
    var h = parseInt(o.hour, 10);
    if (h === 24) h = 0; // hour12:false reports midnight as 24
    return { y: +o.year, mo: +o.month, d: +o.day, h: h, mi: +o.minute };
  }
  var now = new Date();
  var cur = parts(now);
  // Wall-clock candidate interpreted as UTC, then shifted by Denver's
  // offset at that instant.
  var utcGuess = Date.UTC(cur.y, cur.mo - 1, cur.d, +m[1], +m[2]);
  var p2 = parts(new Date(utcGuess));
  var asUtc = Date.UTC(p2.y, p2.mo - 1, p2.d, p2.h, p2.mi);
  var target = utcGuess - (asUtc - utcGuess);
  if (target <= now.getTime()) target += 24 * 3600 * 1000;
  return new Date(target);
}

export default async function handler(req, res) {
  if (req.method !== "POST") {
    res.setHeader("Allow", "POST");
    return json(res, 405, { error: "method not allowed" });
  }

  // Sign-in gate: no valid session, no notes. The verified user id
  // scopes every action below; anonymous rows from before auth are
  // attributed to Freddy's auth id at cutover (migration 023 note).
  var authUser = await verifyAuth(req);
  if (!authUser) {
    return json(res, 401, { error: "Sign in required." });
  }
  var userId = authUser.id;

  var url = process.env.SUPABASE_URL;
  var key = process.env.SUPABASE_SERVICE_ROLE_KEY;
  if (!url || !key) return json(res, 503, setupError());

  var body = req.body;
  if (typeof body === "string") {
    try {
      body = JSON.parse(body);
    } catch (e) {
      return json(res, 400, { error: "Invalid JSON body." });
    }
  }
  var action = body && typeof body.action === "string" ? body.action : "";
  var base = url.replace(/\/$/, "") + "/rest/v1/coach_notes";
  var headers = {
    apikey: key,
    Authorization: "Bearer " + key,
    "Content-Type": "application/json",
  };

  async function sb(path, method, payload) {
    var r;
    try {
      r = await fetch(base + path, {
        method: method,
        headers: method === "POST"
          ? Object.assign({}, headers, { Prefer: "return=representation" })
          : headers,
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
      // Table not applied yet (PostgREST PGRST205) or any other DB error:
      // report it as not-set-up, never the raw detail.
      if (r.status === 404 || (data && data.code === "PGRST205")) {
        return { tableMissing: true };
      }
      return { dbError: true, status: r.status };
    }
    return { data: data };
  }

  function cleanText(v) {
    return typeof v === "string" ? v.trim().slice(0, 2000) : "";
  }

  if (action === "save_note") {
    var text = cleanText(body.text);
    if (!text) return json(res, 400, { error: "No note text given." });
    var topic = cleanText(body.topic);
    var out = await sb("", "POST", {
      kind: "note",
      text: text,
      topic: topic || null,
      user_id: userId,
    });
    if (out.netError) return json(res, 502, { error: "Could not reach the database. Try again." });
    if (out.tableMissing) return json(res, 503, setupError());
    if (out.dbError) return json(res, 502, { error: "Could not save the note. Try again." });
    var row = Array.isArray(out.data) && out.data[0] ? out.data[0] : null;
    return json(res, 200, { ok: true, stored: "mews2", id: row ? row.id : null });
  }

  if (action === "get_notes") {
    var limit = parseInt(body.limit, 10);
    if (!limit || limit < 1) limit = 5;
    if (limit > 20) limit = 20;
    var q = "?kind=eq.note&user_id=eq." + encodeURIComponent(userId) +
      "&order=created_at.desc&limit=" + limit +
      "&select=text,topic,created_at";
    var t = cleanText(body.topic);
    if (t) q += "&topic=ilike.*" + encodeURIComponent(t) + "*";
    var notes = await sb(q, "GET");
    if (notes.netError) return json(res, 502, { error: "Could not reach the database. Try again." });
    if (notes.tableMissing) return json(res, 503, setupError());
    if (notes.dbError) return json(res, 502, { error: "Could not read notes. Try again." });
    return json(res, 200, { ok: true, stored: "mews2", notes: notes.data || [] });
  }

  if (action === "set_reminder") {
    var rtext = cleanText(body.text);
    if (!rtext) return json(res, 400, { error: "No reminder text given." });
    var due = null;
    if (typeof body.minutes === "number" && body.minutes > 0 && body.minutes <= 60 * 24 * 7) {
      due = new Date(Date.now() + Math.round(body.minutes) * 60000);
    } else if (typeof body.time === "string") {
      due = nextDenverTime(body.time.trim());
    }
    if (!due) {
      return json(res, 400, {
        error: "Give a reminder time: minutes from now, or a clock time like 14:30.",
      });
    }
    var rem = await sb("", "POST", {
      kind: "reminder",
      text: rtext,
      topic: null,
      due_at: due.toISOString(),
      user_id: userId,
    });
    if (rem.netError) return json(res, 502, { error: "Could not reach the database. Try again." });
    if (rem.tableMissing) return json(res, 503, setupError());
    if (rem.dbError) return json(res, 502, { error: "Could not save the reminder. Try again." });
    var rrow = Array.isArray(rem.data) && rem.data[0] ? rem.data[0] : null;
    return json(res, 200, {
      ok: true,
      stored: "mews2",
      id: rrow ? rrow.id : null,
      due_at: due.toISOString(),
    });
  }

  if (action === "get_due") {
    var dueQ = "?kind=eq.reminder&done=eq.false&user_id=eq." +
      encodeURIComponent(userId) +
      "&due_at=lte." +
      encodeURIComponent(new Date().toISOString()) +
      "&order=due_at.asc&limit=5&select=id,text,due_at";
    var dueList = await sb(dueQ, "GET");
    if (dueList.netError) return json(res, 502, { error: "Could not reach the database. Try again." });
    if (dueList.tableMissing) return json(res, 503, setupError());
    if (dueList.dbError) return json(res, 502, { error: "Could not read reminders. Try again." });
    return json(res, 200, { ok: true, stored: "mews2", reminders: dueList.data || [] });
  }

  if (action === "mark_done") {
    var id = typeof body.id === "string" ? body.id : "";
    if (!id) return json(res, 400, { error: "No reminder id given." });
    var done = await sb("?id=eq." + encodeURIComponent(id) +
      "&user_id=eq." + encodeURIComponent(userId), "PATCH", { done: true });
    if (done.netError) return json(res, 502, { error: "Could not reach the database. Try again." });
    if (done.tableMissing) return json(res, 503, setupError());
    if (done.dbError) return json(res, 502, { error: "Could not update the reminder. Try again." });
    return json(res, 200, { ok: true, stored: "mews2" });
  }

  return json(res, 400, { error: "Unknown action." });
}

// POST /api/debug-log — debug snapshots for the Live Voice Chat life
// coach (ui/app/live-voice-chat.html).
//
// The page POSTs compact debug snapshots here: automatically every 3
// coach turns and immediately on error events (brain failure/timeout,
// clip timeout or fallback to the device voice, no-reply stall), and
// the full log when Freddy taps Send Debug. The function stores them in
// the Mews2 Supabase project (table public.debug_logs, migration
// data/migrations/022_debug_logs.sql) through PostgREST with the
// service_role key, server-side only. Cobalt reads them back with
// action "get_logs". Same env vars and same safe pattern as
// /api/coach-notes (SUPABASE_URL, SUPABASE_SERVICE_ROLE_KEY, already
// set on Vercel, Production). If the table has not been applied yet,
// saves answer 503 with setup:true and the page says the send didn't
// land — the log is still shown on screen, the send never blocks it.
// No secret is ever returned. Snapshots hold nothing beyond what the
// page's own debug log already holds (state, last events, clip/brain
// status, errors, recent messages).
//
// Actions (JSON body, POST only):
//   { action: "save",     kind: "manual"|"auto"|"error", text }
//   { action: "get_logs", limit? }
// GET answers a health probe { ok, configured } — it only reports
// whether the env vars are present, not whether the table is applied;
// a save or get_logs against a missing table answers 503 setup:true.
//
// Vercel Node Serverless Function (zero dependencies, global fetch).

// Per-person auth (Dec 9, 2026: email + Passkey, Freddy): every POST
// here requires a signed-in user, and snapshots belong to that user.
// The page sends Authorization: Bearer <access_token> (Supabase Auth
// JWT); this verifies it against GoTrue (GET /auth/v1/user) using the
// server-side env vars already set on Vercel (SUPABASE_URL,
// SUPABASE_SERVICE_ROLE_KEY — the service key is only the apikey for
// the Auth call, never returned). No token, or a token GoTrue rejects,
// answers 401. user_id is set from the verified token on save and
// filters get_logs; a client-supplied user_id is ignored by design.
// Requires migration 023 (user_id on debug_logs). Consequence to
// know: Cobalt's direct unauthenticated get_logs reads stop working
// with this gate — read logs from the page's Send Debug screen, or
// from a signed-in session, instead.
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
      "Debug logs are not set up yet. The Mews2 Supabase table debug_logs " +
      "(migration 022) has not been applied, or SUPABASE_URL / " +
      "SUPABASE_SERVICE_ROLE_KEY is missing on the server.",
    setup: true,
    tableMissing: true,
  };
}

export default async function handler(req, res) {
  // Health probe: the page never calls this, Cobalt does, to check the
  // endpoint is live and configured before reading logs.
  if (req.method === "GET") {
    return json(res, 200, {
      ok: true,
      configured: !!(process.env.SUPABASE_URL && process.env.SUPABASE_SERVICE_ROLE_KEY),
    });
  }
  if (req.method !== "POST") {
    res.setHeader("Allow", "GET, POST");
    return json(res, 405, { error: "method not allowed" });
  }

  // Sign-in gate: no valid session, no debug log in or out.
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
  var base = url.replace(/\/$/, "") + "/rest/v1/debug_logs";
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
    return typeof v === "string" ? v.trim().slice(0, 30000) : "";
  }

  if (action === "save") {
    var kind = body.kind === "manual" || body.kind === "error" ? body.kind : "auto";
    var text = cleanText(body.text);
    if (!text) return json(res, 400, { error: "No debug text given." });
    var out = await sb("", "POST", { kind: kind, text: text, user_id: userId });
    if (out.netError) return json(res, 502, { error: "Could not reach the database. Try again." });
    if (out.tableMissing) return json(res, 503, setupError());
    if (out.dbError) return json(res, 502, { error: "Could not save the debug log. Try again." });
    var row = Array.isArray(out.data) && out.data[0] ? out.data[0] : null;
    return json(res, 200, { ok: true, stored: "mews2", id: row ? row.id : null });
  }

  if (action === "get_logs") {
    var limit = parseInt(body.limit, 10);
    if (!limit || limit < 1) limit = 5;
    if (limit > 10) limit = 10;
    var q = "?user_id=eq." + encodeURIComponent(userId) +
      "&order=created_at.desc&limit=" + limit +
      "&select=id,created_at,kind,text";
    var logs = await sb(q, "GET");
    if (logs.netError) return json(res, 502, { error: "Could not reach the database. Try again." });
    if (logs.tableMissing) return json(res, 503, setupError());
    if (logs.dbError) return json(res, 502, { error: "Could not read debug logs. Try again." });
    return json(res, 200, { ok: true, stored: "mews2", logs: logs.data || [] });
  }

  return json(res, 400, { error: "Unknown action." });
}

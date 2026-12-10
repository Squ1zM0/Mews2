// POST /api/clip — same-origin proxy for the Cobalt clip service.
//
// Why: the page used to fetch clips straight from the localtunnel URL,
// and the tunnel edge serves a 511 "Tunnel website ahead!" page to
// browser requests that do not carry the bypass header — and cloud
// browsers cannot be relied on to reach the tunnel at all (Dec 9, 2026:
// every normal-turn clip fetch failed in the cloud browser while the
// service was healthy, and Freddy's iPhone played the same clips fine).
// A server-side fetch does not go through the browser/tunnel edge, so
// this endpoint forwards the request to the clip service and returns
// the audio same-origin. The page tries /api/clip first and keeps the
// tunnel URL as a fallback.
//
// The clip service lives on the Cobalt VM (127.0.0.1:8177) and is exposed
// publicly at https://cold-chipmunk-11.loca.lt/clip (Dec 9, 2026: the
// curly-knives-win subdomain was taken after a VM restart, so the
// tunnel now lives on a fresh random name — see the page's
// CLIP_ENDPOINTS, which must match). Vercel cannot reach
// the VM's localhost, so the proxy forwards to the public tunnel URL
// server-side, with the Bypass-Tunnel-Reminder header the tunnel
// requires. Set CLIP_SERVICE_URL to point it somewhere else.
//
// Limits: text 1..600 chars (the service's cap — the page chunks replies
// under it; oversize gets the service's 413). Voice is passed through;
// the service validates it against its allow-list. The serverless window
// is ~10s, so the forward times out at 9s like /api/coach-reply —
// steady-state renders are ~4s, but a render that runs ~12s, or a render
// queued behind others on the service (which renders one clip at a
// time), misses the window and 504s. That 9s ceiling is the Vercel free
// tier's function limit, not a tunable timeout: the proxy cannot wait
// out a queue, so the page adapts instead (Dec 9, 2026) — a proxy 504
// or 502 puts the proxy on a 60s cooldown and the page goes straight
// to the tunnel, which can wait out a queue, and chunk prefetches never
// use the proxy at all, because a prefetch queues behind the chunk
// still rendering and would 504 the same way. A proxy attempt that
// times out still burns a render slot on the service, so the page
// stops spending them once the proxy has shown it is slow.
//
// Vercel Node Serverless Function (zero dependencies, global fetch).
// Written in plain-JS style so `node --check` passes on the file itself.

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

// Per-person auth (Dec 9, 2026: email + Passkey, Freddy): every POST
// here requires a signed-in user — the clip proxy is gated so nobody
// anonymous can burn the clip service. The page sends
// Authorization: Bearer <access_token> (Supabase Auth JWT); this
// verifies it against GoTrue (GET /auth/v1/user) using the server-side
// env vars already set on Vercel (SUPABASE_URL,
// SUPABASE_SERVICE_ROLE_KEY — the service key is only the apikey for
// the Auth call, never returned). No token, or a token GoTrue rejects,
// answers 401 and nothing renders. The GET health probe stays open:
// it reports only the upstream URL, never user data.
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

var CLIP_SERVICE_URL =
  process.env.CLIP_SERVICE_URL || "https://cold-chipmunk-11.loca.lt/clip";
var MAX_TEXT = 600; // the clip service's cap (HTTP 413 above it)
var FETCH_TIMEOUT_MS = 9000; // under the 10s default serverless limit

export default async function handler(req, res) {
  // Health probe: the page does not call this, but a GET says plainly
  // whether the proxy is up and where it forwards to. No secret is ever
  // returned.
  if (req.method === "GET") {
    return json(res, 200, {
      ok: true,
      service: "clip-proxy",
      upstream: CLIP_SERVICE_URL,
    });
  }
  if (req.method !== "POST") {
    res.setHeader("Allow", "GET, POST");
    return json(res, 405, { error: "method not allowed" });
  }

  // Sign-in gate: no valid session, no clip. The page requires
  // sign-in anyway; this stops anonymous burn of the clip service.
  var authUser = await verifyAuth(req);
  if (!authUser) {
    return json(res, 401, { error: "Sign in required." });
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

  var text = typeof body.text === "string" ? body.text : "";
  if (!text) return json(res, 400, { error: "No text given." });
  if (text.length > MAX_TEXT) {
    return json(res, 413, {
      ok: false,
      error: "text too long (max " + MAX_TEXT + " chars)",
    });
  }
  var voice =
    typeof body.voice === "string" && body.voice ? body.voice : "default";

  var controller = null;
  var timer = null;
  try {
    controller = new AbortController();
    timer = setTimeout(function () {
      controller.abort();
    }, FETCH_TIMEOUT_MS);
  } catch (e) {
    controller = null;
  }

  var r;
  try {
    r = await fetch(CLIP_SERVICE_URL, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "Bypass-Tunnel-Reminder": "1",
      },
      body: JSON.stringify({ text: text, voice: voice }),
      signal: controller ? controller.signal : undefined,
    });
  } catch (e) {
    if (timer) clearTimeout(timer);
    var aborted = e && e.name === "AbortError";
    return json(res, aborted ? 504 : 502, {
      ok: false,
      error: aborted
        ? "Clip render timed out."
        : "Could not reach the clip service.",
    });
  }
  if (timer) clearTimeout(timer);

  if (!r.ok) {
    return json(res, r.status, {
      ok: false,
      error: "Clip service returned HTTP " + r.status + ".",
    });
  }

  var buf = null;
  try {
    buf = Buffer.from(await r.arrayBuffer());
  } catch (e) {
    buf = null;
  }
  if (!buf || !buf.length) {
    return json(res, 502, { ok: false, error: "Clip service returned no audio." });
  }

  res.status(200);
  res.setHeader("Content-Type", "audio/mpeg");
  res.setHeader("Cache-Control", "no-store");
  res.setHeader("Content-Length", String(buf.length));
  res.end(buf);
}

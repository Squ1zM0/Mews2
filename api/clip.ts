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
// publicly at https://sqxmm-2606-54c1-1-230--11-1f6.run.pinggy-free.link/clip
// (Dec 10, 2026: the tunnel moved from localtunnel to Pinggy —
// localtunnel.me allocation is dead from this egress, so the tunnel now
// lives on a random Pinggy URL that rolls on restart — see the page's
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
  process.env.CLIP_SERVICE_URL || "https://sqxmm-2606-54c1-1-230--11-1f6.run.pinggy-free.link/clip";
var MAX_TEXT = 600; // the clip service's cap (HTTP 413 above it)

// Live tunnel pointer (Dec 10, 2026: the hardcoded upstream above
// died with its Pinggy SSH session during Freddy's 6:45 PM session
// and the proxy 502'd every turn until a redeploy re-pointed it).
// The repo carries ui/app/clip-tunnel.json with the current tunnel
// URL; the proxy reads it at RUNTIME from cdn.jsdelivr.net, so a
// tunnel roll is picked up in seconds with no redeploy (the updater
// purges jsDelivr right after pushing the new URL). The hardcoded
// CLIP_SERVICE_URL stays as the fallback when the pointer cannot be
// fetched. raw.githubusercontent.com is NOT the host: its edge caches
// the file for 5 minutes and ignores query strings. Cached 30s in
// memory (warm invocations share it); a cold fetch that fails just
// uses the fallback.
var CLIP_TUNNEL_POINTER = "https://cdn.jsdelivr.net/gh/Squ1zM0/Mews2@main/ui/app/clip-tunnel.json";
var pointerCache = { url: "", at: 0 };
async function pointerClipUrl() {
  var now = Date.now();
  if (pointerCache.url && now - pointerCache.at < 30000) return pointerCache.url;
  if (!pointerCache.url && now - pointerCache.at < 10000) return pointerCache.url;
  pointerCache.at = now;
  try {
    var ctrl = new AbortController();
    var timer = setTimeout(function () {
      ctrl.abort();
    }, 5000);
    var r = await fetch(CLIP_TUNNEL_POINTER + "?cb=" + Math.floor(now / 60000), {
      signal: ctrl.signal,
    });
    clearTimeout(timer);
    if (!r.ok) return pointerCache.url;
    var data = await r.json();
    if (data && typeof data.clip === "string" && data.clip.indexOf("https://") === 0) {
      pointerCache.url = data.clip;
    }
  } catch (e) {}
  return pointerCache.url;
}
async function effectiveUpstream() {
  return (await pointerClipUrl()) || CLIP_SERVICE_URL;
}

// Voice allow-list (Dec 10, 2026: the brain fused voice names onto id
// suffixes — "aria_v2:MAI_01", "myrtle_v2:MAI_01" — and an invalid id
// forwarded here fails the render, so this proxy never forwards one).
// The twelve pool voices, exactly as the clip service lists them, plus
// "default" (the service's own default voice, used when no voice can be
// recognized). Mirrors voiceInfo() in api/coach-reply.ts.
var CLIP_VOICES = [
  { id: "avocado_v2:MAI_01", name: "Aria", agent: "nemo" },
  { id: "avocado_v2:myrtle", name: "Myrtle", agent: "nemo" },
  { id: "avocado_v2:Lily", name: "Lily", agent: "nemo" },
  { id: "avocado_v2:melody", name: "Melody", agent: "nemo" },
  { id: "avocado_v2:marisol", name: "Marisol", agent: "nemo" },
  { id: "avocado_v2:MAI_03", name: "Helio", agent: "unix" },
  { id: "avocado_v2:ronan", name: "Ronan", agent: "unix" },
  { id: "avocado_v2:miles", name: "Miles", agent: "unix" },
  { id: "avocado_v2:chip", name: "Chip", agent: "unix" },
  { id: "avocado_v2:briggs", name: "Briggs", agent: "unix" },
  { id: "avocado_v2:vincent", name: "Vincent", agent: "unix" },
  { id: "avocado_v2:casper", name: "Casper", agent: "unix" },
];
// Normalize a requested voice to an exact allow-list id, or "default"
// when it cannot be recognized. Steps, in order: exact id or name;
// a leading known voice name in a fused id ("myrtle_v2:MAI_01" is
// Myrtle — the name carries the intent, the reused MAI_01 suffix does
// not); a real suffix with an unknown prefix ("x:MAI_03", bare "MAI_03").
// Returns null only for a non-string; callers map null to "default".
function normalizeClipVoice(raw) {
  if (typeof raw !== "string") return null;
  var t = raw.replace(/^\s+|\s+$/g, "").toLowerCase();
  if (!t) return null;
  if (t === "default") return "default";
  var i, v;
  for (i = 0; i < CLIP_VOICES.length; i++) {
    v = CLIP_VOICES[i];
    if (t === v.id.toLowerCase() || t === v.name.toLowerCase()) return v.id;
  }
  var head = t.split(/[:\/]/)[0].replace(/_v\d+.*$/, "").split(/[^a-z]/)[0];
  if (head) {
    for (i = 0; i < CLIP_VOICES.length; i++) {
      v = CLIP_VOICES[i];
      if (head === v.name.toLowerCase()) return v.id;
    }
  }
  var suf = t.indexOf(":") >= 0 ? t.slice(t.lastIndexOf(":") + 1) : t;
  if (suf) {
    for (i = 0; i < CLIP_VOICES.length; i++) {
      v = CLIP_VOICES[i];
      if (suf === v.id.slice(v.id.lastIndexOf(":") + 1).toLowerCase()) return v.id;
    }
  }
  return null;
}
var FETCH_TIMEOUT_MS = 9000; // under the 10s default serverless limit

export default async function handler(req, res) {
  // Health probe: the page does not call this, but a GET says plainly
  // whether the proxy is up and where it forwards to. No secret is ever
  // returned. `upstream` is the effective target (pointer when the
  // pointer was read, else the hardcoded fallback); `pointer` says
  // which one it is.
  if (req.method === "GET") {
    var up = await effectiveUpstream();
    return json(res, 200, {
      ok: true,
      service: "clip-proxy",
      upstream: up,
      pointer: up !== CLIP_SERVICE_URL,
      fallback: CLIP_SERVICE_URL,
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
  // Never forward an invalid voice id to the clip service: normalize
  // (exact, fused-name, suffix) and fall back to the service default
  // when the request names no recognizable voice.
  var voice = normalizeClipVoice(body.voice) || "default";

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
    r = await fetch(await effectiveUpstream(), {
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

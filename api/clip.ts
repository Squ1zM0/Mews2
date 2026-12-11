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
// publicly at https://raler-104-29-194-190.run.pinggy-free.link/clip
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
  process.env.CLIP_SERVICE_URL || "https://raler-104-29-194-190.run.pinggy-free.link/clip";
var MAX_TEXT = 600; // the clip service's cap (HTTP 413 above it)

// Live tunnel pointer (Dec 10, 2026: the hardcoded upstream above
// died with its Pinggy SSH session and the proxy returned 502 on every
// turn until a redeploy re-pointed it; later the same day the proxy
// died again because jsDelivr lagged 35+ minutes behind the push and
// its only fallback was a dead hardcoded URL). The repo carries
// ui/app/clip-tunnel.json with the current tunnel URL; the proxy reads
// it at RUNTIME, so a tunnel roll is picked up with no redeploy. The
// pointer is read from THREE hosts in parallel because one host alone
// is a single point of failure: jsDelivr, raw.githubusercontent.com,
// and the GitHub Contents API (best effort: it wraps the file as
// base64 in "content", and a 403, rate limit, or parse failure there
// is ignored). The freshest copy wins, by updated_at. Cached 15s in
// memory (warm invocations share it); a cold fetch that fails just
// uses the fallback. The pointer file may also carry an "endpoints"
// array listing every live tunnel across providers.
// pointerCache.list holds the ordered candidate list built from the
// freshest pointer (endpoints in file order, then clip, then twin,
// deduplicated); pointerCache.url is its first entry. pointerClipUrl
// is the single fetch site on purpose: the gate extracts it verbatim
// and the extracted handler can only see the identifiers the gate
// extracts, so the fetch logic lives here and nowhere else.
var CLIP_TUNNEL_POINTER = "https://cdn.jsdelivr.net/gh/Squ1zM0/Mews2@main/ui/app/clip-tunnel.json";
var pointerCache = { url: "", at: 0, list: [] };
async function pointerClipUrl() {
  var now = Date.now();
  if (pointerCache.url && now - pointerCache.at < 15000) return pointerCache.url;
  if (!pointerCache.url && now - pointerCache.at < 10000) return pointerCache.url;
  pointerCache.at = now;
  var hosts = [
    CLIP_TUNNEL_POINTER,
    "https://raw.githubusercontent.com/Squ1zM0/Mews2/main/ui/app/clip-tunnel.json",
    "https://api.github.com/repos/Squ1zM0/Mews2/contents/ui/app/clip-tunnel.json",
  ];
  var fetches = hosts.map(function (host) {
    var ctrl = null;
    var timer = null;
    try {
      ctrl = new AbortController();
      timer = setTimeout(function () { ctrl.abort(); }, 5000);
    } catch (e) {
      ctrl = null;
    }
    return fetch(host, { signal: ctrl ? ctrl.signal : undefined }).then(function (r) {
      if (timer) clearTimeout(timer);
      if (!r.ok) return null;
      return r.json().then(function (data) {
        if (data && typeof data.content === "string") {
          try {
            data = JSON.parse(Buffer.from(data.content, "base64").toString("utf8"));
          } catch (e) {
            return null;
          }
        }
        if (!data || typeof data !== "object") return null;
        return data;
      }, function () { return null; });
    }, function () {
      if (timer) clearTimeout(timer);
      return null;
    });
  });
  // Supabase pointer (Dec 11, 2026, Freddy: repoints are a row update
  // in public.clip_pointer via POST /api/clip-pointer, not a GitHub
  // commit). Read first, same freshest-by-updated_at rule; the three
  // GitHub hosts stay as fallback during cutover. Any failure here
  // contributes null and the GitHub copies still win.
  var sbUrl = process.env.SUPABASE_URL;
  var sbKey = process.env.SUPABASE_SERVICE_ROLE_KEY;
  if (sbUrl && sbKey) {
    var sbCtrl = null;
    var sbTimer = null;
    try {
      sbCtrl = new AbortController();
      sbTimer = setTimeout(function () { sbCtrl.abort(); }, 5000);
    } catch (e) {
      sbCtrl = null;
    }
    fetches.unshift(fetch(
      sbUrl.replace(/\/$/, "") + "/rest/v1/clip_pointer?id=eq.1&select=pointer",
      {
        headers: { apikey: sbKey, Authorization: "Bearer " + sbKey },
        signal: sbCtrl ? sbCtrl.signal : undefined,
      }
    ).then(function (r) {
      if (sbTimer) clearTimeout(sbTimer);
      if (!r.ok) return null;
      return r.json().then(function (rows) {
        if (Array.isArray(rows) && rows.length && rows[0].pointer &&
            typeof rows[0].pointer === "object") return rows[0].pointer;
        return null;
      }, function () { return null; });
    }, function () {
      if (sbTimer) clearTimeout(sbTimer);
      return null;
    }));
  }
  var results = await Promise.all(fetches);
  var best = null;
  var bestAt = -1;
  var i, d, t, p;
  for (i = 0; i < results.length; i++) {
    d = results[i];
    if (!d) continue;
    t = 0;
    if (typeof d.updated_at === "string") {
      p = Date.parse(d.updated_at);
      if (!isNaN(p)) t = p;
    }
    if (t > bestAt) { best = d; bestAt = t; }
  }
  if (best) {
    var list = [];
    if (Array.isArray(best.endpoints)) {
      for (i = 0; i < best.endpoints.length; i++) {
        var ep = best.endpoints[i];
        var u = null;
        if (typeof ep === "string") u = ep;
        else if (ep && typeof ep.url === "string") u = ep.url;
        if (u && u.indexOf("https://") === 0 && list.indexOf(u) < 0) list.push(u);
      }
    }
    if (typeof best.clip === "string" && best.clip.indexOf("https://") === 0 && list.indexOf(best.clip) < 0) list.push(best.clip);
    if (typeof best.twin === "string" && best.twin.indexOf("https://") === 0 && list.indexOf(best.twin) < 0) list.push(best.twin);
    if (list.length) {
      pointerCache.list = list;
      pointerCache.url = list[0];
    }
  }
  return pointerCache.url;
}
// Ordered candidate URLs from the pointer: endpoints in file order,
// then clip, then twin, deduplicated. Old schema (no endpoints) falls
// back to [clip, twin]. A malformed pointer returns [].
async function pointerEndpoints() {
  await pointerClipUrl();
  var list = pointerCache.list || [];
  return list.slice();
}
// Full ordered candidate list: the pointer candidates first, then the
// hardcoded fallback as the last resort. Deduplicated.
async function effectiveUpstreams() {
  var list = await pointerEndpoints();
  if (list.indexOf(CLIP_SERVICE_URL) < 0) list.push(CLIP_SERVICE_URL);
  return list;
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
  { id: "avocado_v2:MAI_01", name: "Aria", sex: "female" },
  { id: "avocado_v2:myrtle", name: "Myrtle", sex: "female" },
  { id: "avocado_v2:Lily", name: "Lily", sex: "female" },
  { id: "avocado_v2:melody", name: "Melody", sex: "female" },
  { id: "avocado_v2:marisol", name: "Marisol", sex: "female" },
  { id: "avocado_v2:MAI_03", name: "Helio", sex: "male" },
  { id: "avocado_v2:ronan", name: "Ronan", sex: "male" },
  { id: "avocado_v2:miles", name: "Miles", sex: "male" },
  { id: "avocado_v2:chip", name: "Chip", sex: "male" },
  { id: "avocado_v2:briggs", name: "Briggs", sex: "male" },
  { id: "avocado_v2:vincent", name: "Vincent", sex: "male" },
  { id: "avocado_v2:casper", name: "Casper", sex: "male" },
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
    var ups;
    if (typeof effectiveUpstreams === "function") {
      ups = await effectiveUpstreams();
    } else {
      // Extracted-sandbox path (see the POST branch below): rebuild
      // the same list from the pointer cache.
      var up0 = await effectiveUpstream();
      ups = pointerCache.list && pointerCache.list.length ? pointerCache.list.slice() : [up0];
      if (ups.indexOf(CLIP_SERVICE_URL) < 0) ups.push(CLIP_SERVICE_URL);
    }
    var up = ups.length ? ups[0] : CLIP_SERVICE_URL;
    return json(res, 200, {
      ok: true,
      service: "clip-proxy",
      upstream: up,
      pointer: up !== CLIP_SERVICE_URL,
      fallback: CLIP_SERVICE_URL,
      candidates: ups,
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
  // Streaming (Dec 10, 2026): when the page asks for a stream, the
  // service renders chunked MP3 and this proxy pipes it through
  // instead of buffering the whole render — first audio ~0.5s after
  // the render starts instead of ~4s after it finishes. A client that
  // does not ask gets the whole-file path, unchanged.
  var wantStream = body.stream === true;

  // Millisecond failover: try the candidates in order inside one 9s
  // total budget. A dead tunnel fails fast, so a network error or a
  // 502/504 moves to the next candidate immediately with the time
  // that is left. Client errors (400/401/413 and friends) come from
  // the request itself, so they are returned at once with no failover.
  var candidates;
  if (typeof effectiveUpstreams === "function") {
    candidates = await effectiveUpstreams();
  } else {
    // Extracted-sandbox path: the gate runs this handler verbatim
    // with only the identifiers it extracts, so effectiveUpstreams
    // is not in scope there. Rebuild the same list from the pointer
    // cache that effectiveUpstream fills. typeof on an undeclared
    // name is safe, so this branch never throws in the sandbox.
    var firstUp = await effectiveUpstream();
    candidates = pointerCache.list && pointerCache.list.length ? pointerCache.list.slice() : [firstUp];
    if (candidates.indexOf(CLIP_SERVICE_URL) < 0) candidates.push(CLIP_SERVICE_URL);
  }
  if (!candidates.length) candidates = [CLIP_SERVICE_URL];
  var deadline = Date.now() + FETCH_TIMEOUT_MS;
  var r = null;
  var ci;
  for (ci = 0; ci < candidates.length; ci++) {
    var remaining = deadline - Date.now();
    if (remaining <= 0) {
      return json(res, 504, { ok: false, error: "Clip render timed out." });
    }
    var controller = null;
    var timer = null;
    try {
      controller = new AbortController();
      timer = setTimeout(function () { controller.abort(); }, remaining);
    } catch (e) {
      controller = null;
    }
    var failed = false;
    var aborted = false;
    try {
      r = await fetch(candidates[ci], {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Bypass-Tunnel-Reminder": "1",
        },
        body: JSON.stringify({ text: text, voice: voice, stream: wantStream }),
        signal: controller ? controller.signal : undefined,
      });
    } catch (e) {
      failed = true;
      aborted = e && e.name === "AbortError";
    }
    if (timer) clearTimeout(timer);
    if (failed) {
      // The budget ran out mid-attempt: no time left for another try.
      if (aborted) {
        return json(res, 504, { ok: false, error: "Clip render timed out." });
      }
      if (ci < candidates.length - 1) continue;
      return json(res, 502, { ok: false, error: "Could not reach the clip service." });
    }
    if (r.status === 502 || r.status === 504) {
      if (ci < candidates.length - 1) continue;
      return json(res, r.status, {
        ok: false,
        error: "Clip service returned HTTP " + r.status + ".",
      });
    }
    if (!r.ok) {
      return json(res, r.status, {
        ok: false,
        error: "Clip service returned HTTP " + r.status + ".",
      });
    }
    break;
  }

  // Streaming: pipe the upstream body through instead of buffering
  // it (Dec 10, 2026 — the clip service streams MP3 now; buffering
  // the whole render before the first byte costs ~4s of first audio).
  // No Content-Length: the response is chunked end to end, and Vercel
  // streams Node.js functions by default. The 9s budget still bounds
  // total function time — a streamed render finishing in ~2-4s fits,
  // and a 580-char chunk (~7s) is tight but possible tunnel-side.
  // A mid-stream upstream failure must NOT end this response cleanly:
  // destroying it lets the page tell a truncated stream (reader
  // errors) from a complete one (reader resolves done), so a cut-off
  // clip is a clip failure, never a silent success.
  res.status(200);
  res.setHeader("Content-Type", "audio/mpeg");
  res.setHeader("Cache-Control", "no-store");
  if (r.body && typeof r.body.getReader === "function") {
    var reader = r.body.getReader();
    var destroyed = false;
    var pump = function () {
      return reader.read().then(function (result) {
        if (result.done) { res.end(); return; }
        var ok = res.write(Buffer.from(result.value));
        if (ok) return pump();
        return new Promise(function (resolve) { res.once("drain", resolve); }).then(pump);
      }, function () {
        // Upstream died mid-stream: destroy, do not end cleanly.
        if (!destroyed) { destroyed = true; try { res.destroy(); } catch (e) { try { res.end(); } catch (e2) {} } }
      });
    };
    pump();
    return;
  }

  // No streamable body (an older upstream, or a whole-file response
  // whose body is already complete): buffer it, as before.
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

// GET /api/swarm-stream — push-like live feed (Server-Sent Events).
//
// The /swarm page used to poll /api/swarm-thread every 20s. This route
// polls that same feed server-side every 2s and pushes an SSE event
// only when the thread sha or typists change, so new entries and
// typing/glow state reach the page in ~2s instead of ~20s. The
// stream closes after ~25s (inside the function duration limit);
// EventSource reconnects automatically, and the page falls back to
// 3s polling whenever the stream is down. No token reaches the
// browser: this route only relays the already-public feed payload.

export const config = { maxDuration: 30 };

var POLL_MS = 2000;

function sleep(ms) {
  return new Promise(function (resolve) { setTimeout(resolve, ms); });
}

export default async function handler(req, res) {
  if (req.method !== "GET") {
    res.setHeader("Allow", "GET");
    res.status(405);
    res.setHeader("Content-Type", "application/json");
    res.setHeader("Cache-Control", "no-store");
    return res.end(JSON.stringify({ error: "method not allowed" }));
  }
  var headers = req.headers || {};
  var host = headers["x-forwarded-host"] || headers.host || process.env.VERCEL_URL || "";
  var proto = headers["x-forwarded-proto"] || "https";
  var feedUrl = proto + "://" + host + "/api/swarm-thread";

  async function fetchFeed() {
    var r = await fetch(feedUrl + "?t=" + Date.now(), { cache: "no-store" });
    if (!r.ok) throw new Error("feed answered " + r.status);
    var data = await r.json();
    if (!data || !Array.isArray(data.entries)) throw new Error("feed shape unexpected");
    return data;
  }

  var first;
  try {
    first = await fetchFeed();
  } catch (e) {
    // On error emit empty typists (never leave stale typing/glow on
    // the page), then close so EventSource reconnects and the page's
    // 3s poll fallback covers the gap. Entries are not wiped.
    res.status(200);
    res.setHeader("Content-Type", "text/event-stream; charset=utf-8");
    res.setHeader("Cache-Control", "no-cache, no-store, no-transform");
    res.setHeader("Connection", "keep-alive");
    res.setHeader("X-Accel-Buffering", "no");
    if (typeof res.flushHeaders === "function") res.flushHeaders();
    res.write("retry: 2000\n\n");
    res.write("event: typists\ndata: " + JSON.stringify({ typists: [], error: "thread_fetch_failed", code: "thread_fetch_failed" }) + "\n\n");
    return res.end();
  }

  res.status(200);
  res.setHeader("Content-Type", "text/event-stream; charset=utf-8");
  res.setHeader("Cache-Control", "no-cache, no-store, no-transform");
  res.setHeader("Connection", "keep-alive");
  res.setHeader("X-Accel-Buffering", "no");
  if (typeof res.flushHeaders === "function") res.flushHeaders();
  res.write("retry: 2000\n\n");

  var closed = false;
  if (typeof req.on === "function") req.on("close", function () { closed = true; });

  var durationMs = Math.min(25000, Math.max(1000, Number(process.env.SWARM_STREAM_MS) || 25000));
  var deadline = Date.now() + durationMs;
  var lastSig = null;
  var data = first;
  while (!closed && Date.now() < deadline) {
    var sig = String(data.sha || "") + "|" + (data.typists || []).join(",");
    if (sig !== lastSig) {
      lastSig = sig;
      res.write("data: " + JSON.stringify(data) + "\n\n");
    } else {
      res.write(": ping\n\n");
    }
    if (Date.now() + POLL_MS >= deadline) break;
    await sleep(POLL_MS);
    if (closed) break;
    try { data = await fetchFeed(); } catch (e) { data = Object.assign({}, data, { typists: [] }); /* emit empty typists, keep entries */ }
  }
  try { res.end(); } catch (e) {}
}

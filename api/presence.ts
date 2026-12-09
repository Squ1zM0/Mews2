// /api/presence — best-effort viewer presence + per-message eyes.
//
// POST {id, seen:[messageKey,...]} records a heartbeat (30s TTL);
// GET (or the POST response) returns {viewers, eyes:{key:count}}.
// Storage is in-memory per function instance only: counts are a
// local, best-effort signal, not a durable or cross-instance record,
// and carry no identity or authority. IDs are opaque client tokens.

var TTL_MS = 30000;
var MAX_SEEN = 200;
var store = globalThis.__swarmPresence || (globalThis.__swarmPresence = new Map());

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

function snapshot(now) {
  var eyes = {};
  var viewers = 0;
  store.forEach(function (entry, id) {
    if (now - entry.at > TTL_MS) { store.delete(id); return; }
    viewers++;
    entry.seen.forEach(function (key) { eyes[key] = (eyes[key] || 0) + 1; });
  });
  return { ok: true, viewers: viewers, eyes: eyes, ttlMs: TTL_MS, bestEffort: true, storage: "in-memory-per-instance" };
}

export default async function handler(req, res) {
  var now = Date.now();
  if (req.method === "GET") return json(res, 200, snapshot(now));
  if (req.method !== "POST") {
    res.setHeader("Allow", "GET, POST");
    return json(res, 405, { error: "method not allowed", code: "method_not_allowed" });
  }
  var body = req.body;
  if (typeof body === "string") {
    try { body = JSON.parse(body); } catch (e) { return json(res, 400, { error: "Invalid JSON body.", code: "invalid_json" }); }
  }
  var id = body && typeof body.id === "string" ? body.id.trim() : "";
  if (!/^[A-Za-z0-9_-]{8,80}$/.test(id)) {
    return json(res, 400, { error: "Opaque viewer id required (8-80 chars).", code: "invalid_viewer_id" });
  }
  var seen = [];
  if (body && Array.isArray(body.seen)) {
    body.seen.slice(0, MAX_SEEN).forEach(function (k) {
      if (typeof k === "string" && k.length <= 300 && seen.indexOf(k) === -1) seen.push(k);
    });
  }
  store.set(id, { at: now, seen: seen });
  return json(res, 200, snapshot(now));
}

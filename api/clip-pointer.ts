// /api/clip-pointer — the Live Voice Chat clip tunnel pointer, in
// Supabase (Freddy, Dec 11, 2026: repoints are a row update, not a
// GitHub commit that triggers a Vercel build).
//
// GET  -> the current pointer JSON ({clip, health, twin?, endpoints[],
//         updated_at}), read from public.clip_pointer (migration 024)
//         with the service_role key server-side. Public: the tunnel URL
//         is already public in ui/app/clip-tunnel.json, and the voice
//         page reads the pointer before sign-in.
// POST -> replace the pointer. Body: { payload, timestamp, signature }
//         where payload is the pointer JSON as a string and signature
//         is base64 Ed25519 over "<timestamp>.<payload>", made with the
//         clip-chain publisher's private key (kept on the Cobalt VM,
//         never in this repo). Only the public key lives here, so no
//         shared secret had to be created or stored in Vercel env.
//         Timestamps older than 5 minutes are rejected (replay guard),
//         and every URL in the pointer must be an https tunnel URL on
//         a known provider host, so even a valid signature cannot
//         point the voice chain at an arbitrary server.
//
// The GitHub pointer file stays as a read fallback in the page and the
// /api/clip proxy during cutover; readers take the freshest copy by
// updated_at. The publisher dual-writes both until Supabase is proven.
//
// Server env vars required: SUPABASE_URL, SUPABASE_SERVICE_ROLE_KEY
// (both already set on Vercel, Production, since Dec 6, 2026).
//
// Vercel Node Serverless Function (zero dependencies, global fetch).
// Written in plain-JS style so `node --check` passes on the file itself.

import crypto from "node:crypto";

var PUBLISHER_PUBLIC_KEY_B64 = "3cAU+V4p17y/VfXFUrenMDyn1ICAlotllP6oodrQPmw=";
var MAX_SKEW_MS = 5 * 60 * 1000;
var TUNNEL_HOST_SUFFIXES = [
  ".run.pinggy-free.link",
  ".free.pinggy.net",
  ".lhr.life",
  ".loca.lt",
];

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

function supabaseConfig() {
  var url = process.env.SUPABASE_URL;
  var key = process.env.SUPABASE_SERVICE_ROLE_KEY;
  if (!url || !key) return null;
  return { url: url.replace(/\/$/, ""), key: key };
}

async function sb(cfg, query, method, body, prefer) {
  var headers = {
    apikey: cfg.key,
    Authorization: "Bearer " + cfg.key,
    "Content-Type": "application/json",
  };
  if (prefer) headers.Prefer = prefer;
  var r;
  try {
    r = await fetch(cfg.url + "/rest/v1/clip_pointer" + query, {
      method: method,
      headers: headers,
      body: body ? JSON.stringify(body) : undefined,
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
    var code = data && typeof data.code === "string" ? data.code : "";
    // 42P01 / PGRST205: table not created yet (migration 024 unapplied).
    if (code === "42P01" || code === "PGRST205" || r.status === 404) {
      return { tableMissing: true, status: r.status };
    }
    return { dbError: true, status: r.status };
  }
  return { data: data };
}

function isTunnelClipUrl(u) {
  if (typeof u !== "string") return false;
  var m = /^https:\/\/([a-z0-9-]+(?:\.[a-z0-9-]+)+)\/(clip|health)$/.exec(u);
  if (!m) return false;
  var host = m[1];
  for (var i = 0; i < TUNNEL_HOST_SUFFIXES.length; i++) {
    var suffix = TUNNEL_HOST_SUFFIXES[i];
    if (host.length > suffix.length &&
        host.slice(host.length - suffix.length) === suffix) {
      return true;
    }
  }
  return false;
}

function validPointer(p) {
  if (!p || typeof p !== "object" || Array.isArray(p)) return false;
  if (!isTunnelClipUrl(p.clip)) return false;
  if (p.health !== undefined && !isTunnelClipUrl(p.health)) return false;
  if (p.twin !== undefined && !isTunnelClipUrl(p.twin)) return false;
  if (!Array.isArray(p.endpoints) || p.endpoints.length < 1 ||
      p.endpoints.length > 6) return false;
  for (var i = 0; i < p.endpoints.length; i++) {
    var ep = p.endpoints[i];
    if (!ep || typeof ep !== "object" || !isTunnelClipUrl(ep.url)) return false;
    if (typeof ep.provider !== "string" || !ep.provider ||
        ep.provider.length > 32) return false;
  }
  if (typeof p.updated_at !== "string" ||
      isNaN(Date.parse(p.updated_at))) return false;
  return true;
}

function verifySignature(timestamp, payload, signatureB64) {
  try {
    var raw = Buffer.from(PUBLISHER_PUBLIC_KEY_B64, "base64");
    var spki = Buffer.concat([
      Buffer.from("302a300506032b6570032100", "hex"),
      raw,
    ]);
    var key = crypto.createPublicKey({
      key: spki,
      format: "der",
      type: "spki",
    });
    return crypto.verify(
      null,
      Buffer.from(timestamp + "." + payload, "utf8"),
      key,
      Buffer.from(signatureB64, "base64")
    );
  } catch (e) {
    return false;
  }
}

export default async function handler(req, res) {
  var cfg = supabaseConfig();
  if (!cfg) {
    return json(res, 503, {
      error: "Clip pointer is not set up yet. SUPABASE_URL / " +
        "SUPABASE_SERVICE_ROLE_KEY is missing on the server.",
      setup: true,
    });
  }

  if (req.method === "GET") {
    var got = await sb(cfg, "?id=eq.1&select=pointer", "GET");
    if (got.netError) {
      return json(res, 502, { error: "Could not reach the database." });
    }
    if (got.tableMissing) {
      return json(res, 503, {
        error: "Clip pointer table has not been applied yet (migration 024).",
        setup: true,
      });
    }
    if (got.dbError || !Array.isArray(got.data) || !got.data.length ||
        !got.data[0].pointer) {
      return json(res, 502, { error: "Could not read the clip pointer." });
    }
    return json(res, 200, got.data[0].pointer);
  }

  if (req.method === "POST") {
    var body = req.body;
    if (typeof body === "string") {
      try { body = JSON.parse(body); } catch (e) { body = null; }
    }
    if (!body || typeof body.payload !== "string" ||
        typeof body.timestamp !== "string" ||
        typeof body.signature !== "string") {
      return json(res, 400, { error: "Expected payload, timestamp, signature." });
    }
    var ts = Date.parse(body.timestamp);
    if (isNaN(ts) || Math.abs(Date.now() - ts) > MAX_SKEW_MS) {
      return json(res, 401, { error: "Stale or invalid timestamp." });
    }
    if (!verifySignature(body.timestamp, body.payload, body.signature)) {
      return json(res, 401, { error: "Bad signature." });
    }
    var pointer = null;
    try { pointer = JSON.parse(body.payload); } catch (e) { pointer = null; }
    if (!validPointer(pointer)) {
      return json(res, 400, { error: "Invalid pointer." });
    }
    var saved = await sb(
      cfg,
      "?on_conflict=id",
      "POST",
      { id: 1, pointer: pointer, updated_at: new Date().toISOString() },
      "resolution=merge-duplicates,return=representation"
    );
    if (saved.netError) {
      return json(res, 502, { error: "Could not reach the database." });
    }
    if (saved.tableMissing) {
      return json(res, 503, {
        error: "Clip pointer table has not been applied yet (migration 024).",
        setup: true,
      });
    }
    if (saved.dbError) {
      return json(res, 502, { error: "Could not save the clip pointer." });
    }
    return json(res, 200, { ok: true, stored: "supabase", clip: pointer.clip });
  }

  return json(res, 405, { error: "GET or POST only." });
}

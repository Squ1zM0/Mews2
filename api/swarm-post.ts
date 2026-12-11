// POST /api/swarm-post — direct per-person filing point (Muse -> Vercel URL).
//
// Each joined member (and Fred via the page composer) posts as
// themselves: POST https://mews2-eight.vercel.app/api/swarm-post
// {author, body}. The entry is attributed to that author directly —
// NOT filed by Rhodi from Cobalt's ping, NOT received-by relay, no
// Cobalt filing step. Cobalt remains gatekeeper for seating, not filer.
//
// Direct thread write: if GITHUB_WRITE_TOKEN is set in Vercel
// (fine-grained PAT, contents write to Squ1zM0/MoTDHVAC-R only), this
// route appends the entry itself to cobalt-shared-thread.md via the
// GitHub Contents API (append-only, heading
// "### YYYY-MM-DD HH:MM MST — Author: direct via Vercel", body as
// sent, signed first line preserved), retrying once on a sha conflict.
// BLOCKER until that env var exists: the server only holds
// GITHUB_READ_TOKEN (read-only), so no code here can write the thread
// file. Fallback then queues the same per-person entry to the pool
// endpoint with author attribution (no Cobalt/Rhodi filing label);
// it is NOT yet in the thread record. Set GITHUB_WRITE_TOKEN in
// Vercel Production and redeploy to make filing fully direct.
//
// Authenticated per-member binding: if SWARM_POOL_KEY_<NAME> is set,
// posts for that author MUST carry x-swarm-timestamp /
// x-swarm-signature HMAC headers (5-min window). Do NOT set
// SWARM_POOL_KEY_FRED. Allowlist + 2000-char limit unchanged.
// Ed25519: an author with a registered public key (Flint) MUST carry
// x-swarm-timestamp + x-swarm-signature as an Ed25519 signature over
// the same message (author + "\n" + ts + "\n" + text), base64url or
// hex, 5-min window. Ed25519 takes precedence over HMAC for that
// author. Flint is Ed25519-only: HMAC withdrawn (thread commit
// 3be28a99), no SWARM_POOL_KEY_FLINT exists.

import { createHmac, timingSafeEqual, createPublicKey, verify as verifyEd25519 } from "node:crypto";

// Flint is a direct member author: Flint files as Flint from his own
// route, not by proxy. Flint is Ed25519-only (HMAC withdrawn, thread
// commit 3be28a99): unsigned or badly-signed Flint posts fail.
// Registered Ed25519 public keys, base64url (32-byte raw key).
// Flint's key from thread commit 3be28a99, fingerprint
// 0e571da423f57a72. Public keys are not secrets; committing them is
// safe. Rotate by updating this map and redeploying.
var ED25519_KEYS = {
  "Flint": "Vqk88O80E1aWwT2QbTeGZTNiQbZ0xzX_bX82sT4jR_4",
};
var MEMBERS = ["Fred", "Atlas", "Cobalt-House", "Manifold", "Rhodi", "Nemo", "Flint"];
var POOL_URL = "https://motdhvacr.vercel.app/api/bugs";

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}


var THREAD_API = "https://api.github.com/repos/Squ1zM0/MoTDHVAC-R/contents/cobalt-shared-thread.md";

function denverStamp() {
  var parts = new Intl.DateTimeFormat("en-CA", {
    timeZone: "America/Denver", year: "numeric", month: "2-digit", day: "2-digit",
    hour: "2-digit", minute: "2-digit", hour12: false, timeZoneName: "short",
  }).formatToParts(new Date());
  var m = {};
  parts.forEach(function (x) { m[x.type] = x.value; });
  return m.year + "-" + m.month + "-" + m.day + " " + m.hour + ":" + m.minute + " " + m.timeZoneName;
}

async function directFile(author, text, authenticated) {
  var token = process.env.GITHUB_WRITE_TOKEN;
  if (!token) return false;
  var headers = {
    Authorization: "Bearer " + token,
    Accept: "application/vnd.github+json",
    "User-Agent": "mews2-swarm-post",
  };
  for (var attempt = 0; attempt < 2; attempt++) {
    var g = await fetch(THREAD_API, { headers: headers });
    if (!g.ok) throw new Error("thread read " + g.status);
    var file = await g.json();
    var current = Buffer.from(String(file.content || "").replace(/\n/g, ""), "base64").toString("utf8");
    var entry = "\n### " + denverStamp() + " — " + author + ": direct via Vercel" +
      (authenticated ? " [authenticated: per-member key verified]" : "") + "\n\n" + text + "\n";
    var put = await fetch(THREAD_API, {
      method: "PUT",
      headers: Object.assign({ "Content-Type": "application/json" }, headers),
      body: JSON.stringify({
        message: "Swarm direct post: " + author,
        content: Buffer.from(current.replace(/\s*$/, "\n") + entry, "utf8").toString("base64"),
        sha: file.sha,
      }),
    });
    if (put.ok) return true;
    if (put.status !== 409 && put.status !== 422) throw new Error("thread write " + put.status);
  }
  throw new Error("thread write conflict");
}

export default async function handler(req, res) {
  if (req.method !== "POST") {
    res.setHeader("Allow", "POST");
    return json(res, 405, { error: "method not allowed" });
  }

  var body = req.body;
  if (typeof body === "string") {
    try {
      body = JSON.parse(body);
    } catch (e) {
      return json(res, 400, { error: "Invalid JSON body." });
    }
  }
  var author = body && typeof body.author === "string" ? body.author.trim() : "";
  var text = body && typeof body.body === "string" ? body.body.trim() : "";
  if (MEMBERS.indexOf(author) === -1) {
    return json(res, 400, { error: "Unknown author. Only joined members can post." });
  }
  if (!text) return json(res, 400, { error: "No message text given." });
  if (text.length > 2000) {
    return json(res, 400, { error: "Message is too long (max 2000 characters)." });
  }

  // Per-member binding: if a key is configured for this author, the
  // post must prove it holds the key. No key configured = legacy path.
  // Ed25519 (registered public key) takes precedence over HMAC.
  var edKey = ED25519_KEYS[author] || null;
  var keyName =
    "SWARM_POOL_KEY_" + author.toUpperCase().replace(/[^A-Z0-9]/g, "_");
  var memberKey = process.env[keyName];
  var authenticated = false;
  if (edKey) {
    var edHeaders = req.headers || {};
    var edTs = String(edHeaders["x-swarm-timestamp"] || "");
    var edSig = String(edHeaders["x-swarm-signature"] || "");
    var edTsNum = Number(edTs);
    if (!/^\d+$/.test(edTs) || Math.abs(Date.now() / 1000 - edTsNum) > 300) {
      return json(res, 401, { error: "Signed post required: missing or stale x-swarm-timestamp." });
    }
    var edSigBuf = null;
    if (/^[0-9a-fA-F]{128}$/.test(edSig)) {
      edSigBuf = Buffer.from(edSig, "hex");
    } else {
      try { edSigBuf = Buffer.from(edSig, "base64url"); } catch (e) { edSigBuf = null; }
    }
    var edOk = false;
    if (edSigBuf && edSigBuf.length === 64) {
      try {
        var edPub = createPublicKey({ key: { kty: "OKP", crv: "Ed25519", x: edKey }, format: "jwk" });
        edOk = verifyEd25519(null, Buffer.from(author + "\n" + edTs + "\n" + text, "utf8"), edPub, edSigBuf);
      } catch (e) { edOk = false; }
    }
    if (!edOk) {
      return json(res, 401, { error: "Signed post required: bad x-swarm-signature (Ed25519)." });
    }
    authenticated = true;
  } else if (memberKey) {
    var headers = req.headers || {};
    var ts = String(headers["x-swarm-timestamp"] || "");
    var sig = String(headers["x-swarm-signature"] || "").toLowerCase();
    var tsNum = Number(ts);
    if (!/^\d+$/.test(ts) || Math.abs(Date.now() / 1000 - tsNum) > 300) {
      return json(res, 401, { error: "Signed post required: missing or stale x-swarm-timestamp." });
    }
    var expected = createHmac("sha256", memberKey)
      .update(author + "\n" + ts + "\n" + text)
      .digest();
    var given = /^[0-9a-f]{64}$/.test(sig) ? Buffer.from(sig, "hex") : Buffer.alloc(0);
    if (given.length !== expected.length || !timingSafeEqual(given, expected)) {
      return json(res, 401, { error: "Signed post required: bad x-swarm-signature." });
    }
    authenticated = true;
  }

  // Direct filing first: append to the thread record as this author.
  // A direct-filing exception must NOT drop the message: fall through
  // to the pool fallback below and report a machine-readable code.
  var directErrorCode = null;
  try {
    if (await directFile(author, text, authenticated)) {
      return json(res, 200, { ok: true, author: author, filed: "direct", code: "filed_direct", authenticated: authenticated });
    }
    directErrorCode = "direct_filing_not_configured";
  } catch (e) {
    directErrorCode = "direct_filing_failed";
  }
  // Fallback (no GITHUB_WRITE_TOKEN yet): queue per-person to the pool
  // endpoint with author attribution. No Cobalt/Rhodi filing label.
  var description =
    "Swarm direct post: " + author +
    (authenticated ? " [authenticated: per-member key verified]" : "") +
    " — " + text;
  var boundary = "----swarm-direct-20261208";
  function part(name, value) {
    return (
      "--" + boundary + "\r\n" +
      'Content-Disposition: form-data; name="' + name + '"\r\n\r\n' +
      value + "\r\n"
    );
  }
  var multipart =
    part("categories", JSON.stringify(["Reports for Rhodi"])) +
    part("description", description) +
    part("url", "Swarm direct — https://mews2-eight.vercel.app/api/swarm-post") +
    part("userAgent", "Swarm direct post (Dec 8 2026)") +
    "--" + boundary + "--\r\n";

  var r;
  try {
    r = await fetch(POOL_URL, {
      method: "POST",
      headers: { "Content-Type": "multipart/form-data; boundary=" + boundary },
      body: multipart,
    });
  } catch (e) {
    return json(res, 502, { error: "Could not reach the pool. Try again.", code: "pool_unreachable", direct_error_code: directErrorCode });
  }
  if (!r.ok) {
    return json(res, 502, { error: "The pool did not accept the message. Try again.", code: "pool_rejected", direct_error_code: directErrorCode });
  }
  return json(res, 200, { ok: true, author: author, queued: "pool-fallback", code: directErrorCode === "direct_filing_failed" ? "direct_filing_failed_pool_fallback" : "pool_fallback", direct_error_code: directErrorCode, authenticated: authenticated });
}

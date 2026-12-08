// POST /api/session — mint a short-lived Gemini Live ephemeral token.
//
// The browser page (ui/app/live-voice-chat.html) calls this, then streams
// mic audio DIRECTLY to Gemini over WebSocket and plays the reply back.
// No audio is proxied through Vercel, and the master API key never leaves
// this function: the browser only ever receives the 30-minute token.
//
// Server env var required: GEMINI_API_KEY (free Gemini API key, no billing).
// If it is not set, this answers 503 with a setup message; the page shows
// that message instead of failing silently.
//
// Vercel Node Serverless Function (zero dependencies, global fetch).
// Docs: https://ai.google.dev/gemini-api/docs/live-api/ephemeral-tokens

const GOOGLE_AUTH_TOKENS_URL =
  "https://generativelanguage.googleapis.com/v1beta/auth_tokens";

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

export default async function handler(req, res) {
  if (req.method !== "POST") {
    res.setHeader("Allow", "POST");
    return json(res, 405, { error: "method not allowed" });
  }

  const apiKey = process.env.GEMINI_API_KEY;
  if (!apiKey) {
    return json(res, 503, {
      error:
        "GEMINI_API_KEY is not set on the server. Set a free Gemini API key as GEMINI_API_KEY in the Vercel project environment variables, redeploy, then tap the mic again.",
      setup: true,
    });
  }

  const now = Date.now();
  const expireTime = new Date(now + 30 * 60 * 1000).toISOString();
  const newSessionExpireTime = new Date(now + 60 * 1000).toISOString();

  let googleRes;
  try {
    googleRes = await fetch(GOOGLE_AUTH_TOKENS_URL, {
      method: "POST",
      headers: {
        "x-goog-api-key": apiKey,
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        uses: 1,
        expireTime,
        newSessionExpireTime,
      }),
    });
  } catch (e) {
    return json(res, 502, {
      error: "Could not reach Google to mint a token. Try again.",
    });
  }

  let data = null;
  try {
    data = await googleRes.json();
  } catch (e) {
    // Non-JSON reply from Google; fall through to the status check below.
  }

  if (!googleRes.ok) {
    const detail =
      data && data.error && typeof data.error.message === "string"
        ? data.error.message.slice(0, 200)
        : "HTTP " + googleRes.status;
    return json(res, 502, { error: "Gemini token mint failed: " + detail });
  }

  // The token value is returned as `token` in the REST response; the SDK
  // also exposes it as `name`. Return both so the page's fallback chain
  // (token || name) works either way. Never return the master API key.
  const tokenValue = data && (data.token || data.name);
  if (!tokenValue || typeof tokenValue !== "string") {
    return json(res, 502, {
      error: "Google did not return a token. Try again.",
    });
  }

  return json(res, 200, {
    token: tokenValue,
    name: data.name || tokenValue,
    expiresAt: (data && data.expireTime) || expireTime,
  });
}

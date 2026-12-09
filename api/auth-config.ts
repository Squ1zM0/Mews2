// GET /api/auth-config — public Supabase config for the Live Voice
// Chat sign-in gate (ui/app/live-voice-chat.html).
//
// Why an endpoint instead of a hardcoded key: the page is a static
// HTML file with no build step, so it cannot read Vercel env vars.
// This endpoint serves the two public values the browser client
// needs — the Supabase project URL and the anon (publishable) key —
// from the server-side env vars already set on Vercel
// (SUPABASE_URL, SUPABASE_ANON_KEY).
//
// The anon key is public by design: every Supabase browser client
// carries it, it ships in page source in the standard pattern, and
// row-level security still applies — it grants nothing by itself.
// What this endpoint NEVER returns: the service_role key (server-side
// only, never in the browser bundle).
//
// If either var is missing, this answers 503 with configured:false
// and the page shows "sign-in isn't set up yet" instead of the
// sign-in screen. The page caches nothing secret: the anon key is
// public, the access token lives in the Supabase client's own
// storage (localStorage, auto-refresh).
//
// Vercel Node Serverless Function (zero dependencies, global fetch).

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

export default async function handler(req, res) {
  if (req.method !== "GET") {
    res.setHeader("Allow", "GET");
    return json(res, 405, { error: "method not allowed" });
  }
  var url = process.env.SUPABASE_URL || "";
  var anonKey = process.env.SUPABASE_ANON_KEY || "";
  if (!url || !anonKey) {
    return json(res, 503, {
      ok: false,
      configured: false,
      error: "Sign-in is not set up yet: SUPABASE_URL / SUPABASE_ANON_KEY is missing on the server.",
    });
  }
  return json(res, 200, {
    ok: true,
    configured: true,
    url: url,
    anonKey: anonKey,
  });
}

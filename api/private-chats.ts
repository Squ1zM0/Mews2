// GET /api/private-chats — private-chat list shell (announce-first).
//
// Returns the announced private-chat list metadata only. There is no
// private-chat content, membership, or authentication backend yet:
// a pre-existing authenticator app/flow must gate any private chat
// before content exists, and this route deliberately does not fake
// auth. Until that backend lands the list is empty; moves to a
// private chat are announced in the live chat first, naming the
// exact private chat (Rule 18).

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

export default async function handler(req, res) {
  if (req.method !== "GET") {
    res.setHeader("Allow", "GET");
    return json(res, 405, {
      error: "method not allowed",
      code: "private_chat_backend_not_configured",
      detail: "No private-chat backend yet; announce the move in the live chat first.",
    });
  }
  return json(res, 200, {
    ok: true,
    chats: [],
    announceFirst: true,
    authenticator: "A pre-existing authenticator app/flow must gate private chats before any private content; no auth is faked here.",
    backend: "blocked: private-chat auth/content backend not configured",
    code: "private_chat_backend_not_configured",
  });
}

# Mews2 Phase 2 stubs — voice TTS and outbound calls

Two routes, both stubs that return `501 Not Implemented`. Nothing here
speaks, dials, or contacts any provider.

## Routes

- `POST /api/voice/tts` (`src/bin/voice_tts.rs`)
  Text to speech. Nemotron 3.5 is text only, so the real implementation
  needs a separate STT/TTS provider chosen in Phase 2, budgeted against the
  shared 40 RPM limiter.
- `POST /api/calls/place` (`src/bin/calls_place.rs`)
  Outbound business call. The real implementation needs a telephony
  provider plus explicit confirmation, one call per approval, US only,
  user's own tasks only. Those rules are documented in the comment block
  at the top of the handler.

## Rules these stubs enforce

- Every route requires a Supabase Auth session: a missing
  `Authorization: Bearer <supabase JWT>` header returns `401`. Full JWT
  verification against the Supabase JWKS belongs in the real Phase 2
  implementation and the Phase 1 auth work, not in a stub.
- Only `POST` is accepted; anything else returns `405`.
- A stubbed feature returns `501`, never `404` (the route exists) and
  never `200` (the work did not happen).

## Verify

```sh
cargo check
```

Capture the output to a file and check the exit code; a build that does
not compile is not done.

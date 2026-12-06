//! POST /api/voice/tts — Phase 2 STUB, not implemented.
//!
//! MASTER.xml, api_surface: "Phase 2. Text to speech, separate provider,
//! budgeted against 40 RPM. Not Phase 1."
//!
//! MASTER.xml, architecture: "Voice and calls: NOT Phase 1. Nemotron is
//! text only. Voice needs a separate STT/TTS provider, calls need a
//! telephony provider, both budgeted against 40 RPM and both Phase 2 at the
//! earliest."
//!
//! What the real implementation will need, and what this stub deliberately
//! does NOT do:
//!   - A separate STT/TTS provider chosen in Phase 2 (Nemotron 3.5 is text
//!     only and cannot speak). Provider key in Vercel env vars, server-side
//!     only, never from the browser.
//!   - Every LLM turn behind a voice turn still costs its requests against
//!     the shared 40 RPM limiter, plus the provider's own TTS call.
//!   - The stop token must be checked before each dispatch, as for every
//!     other route. A voice turn already dispatched is not recalled.
//!   - No audio is generated, stored, or streamed by this stub.

use mews2_phase2_stubs::{not_implemented, require_auth, require_post};
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if let Err(res) = require_post(&req) {
        return Ok(res);
    }
    if let Err(res) = require_auth(&req) {
        return Ok(res);
    }
    Ok(not_implemented(
        "voice_tts",
        "Text to speech is Phase 2. Nemotron 3.5 is text only; voice needs a separate STT/TTS provider, which has not been chosen yet.",
    ))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

//! POST /api/calls/place — Phase 2 STUB, not implemented.
//!
//! MASTER.xml, api_surface: "Phase 2. Outbound business call, explicit
//! confirmation, one call per approval, US only, user's own tasks only.
//! Not Phase 1."
//!
//! What the real implementation will need, and what this stub deliberately
//! does NOT do:
//!   - Explicit confirmation: a call is placed only after the user has
//!     explicitly confirmed that specific call. No call is ever placed on
//!     an implied or standing confirmation.
//!   - One call per approval: each approval covers exactly one call, to one
//!     number, for one task. An approval never covers a batch, a redial, or
//!     a different number.
//!   - US only: outbound calls go to US numbers only. No international
//!     dialing, no exceptions in Phase 2.
//!   - User's own tasks only: calls are for the user's own business, never
//!     cold outreach, never bulk calling, never calls on behalf of someone
//!     else. The agent never claims it spoke to someone when it did not,
//!     and it never implies the agent spoke.
//!   - A telephony provider chosen in Phase 2, key in Vercel env vars,
//!     server-side only, never from the browser. Voice needs a separate
//!     STT/TTS provider behind the call; Nemotron 3.5 is text only.
//!   - Calls are budgeted against the shared 40 RPM limiter, and the stop
//!     token is checked before each dispatch. A call already dispatched
//!     cannot be recalled by stop; stop only prevents the next step.
//!   - No call is placed, no number is dialed, and no telephony provider is
//!     contacted by this stub.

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
        "calls_place",
        "Outbound business calls are Phase 2. They need a telephony provider and explicit confirmation, one call per approval, US only, user's own tasks only.",
    ))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

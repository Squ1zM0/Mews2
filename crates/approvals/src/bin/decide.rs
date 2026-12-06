//! POST /api/approvals/{id}/decide
//! Decides a pending approval. Body: { "decision": "approve" | "deny" |
//! "allow_once" | "allow_always" }.
//!
//! Semantics, from MASTER.xml:
//! - approve: this action is allowed.
//! - deny: this action is refused.
//! - allow_once: this action is allowed exactly once, same as approve but
//!   the scope is recorded so the client can show it.
//! - allow_always: this action is allowed and the scope is recorded as
//!   always, so the same action does not ask again.
//! - Only a pending approval can be decided. An already decided approval
//!   returns 409. An approval that does not exist or is not owned by the
//!   caller returns 404.
//! - A pending approval whose expires_at has passed is transitioned to
//!   `timed_out` and cannot be decided: timeout is a real terminal state,
//!   not a denial, and the gated action does not run.
//!
//! The approval id arrives as query param `?id=...` on Vercel (the route
//! file is api/approvals/decide.rs); the JSON body may also carry `id`.

use http_body_util::BodyExt;
use hyper::{Response, StatusCode};
use mews2_approvals::auth::require_session;
use mews2_approvals::store::{is_expired, Store};
use mews2_approvals::types::{ApprovalStatus, Decision};
use mews2_approvals::{error, ok};
use time::OffsetDateTime;
use serde::Deserialize;
use serde_json::json;
use vercel_runtime::{run, service_fn, Error, Request};

fn query_param(req: &Request, name: &str) -> Option<String> {
    req.uri().query().and_then(|q| {
        q.split('&').find_map(|pair| {
            let mut it = pair.splitn(2, '=');
            match (it.next(), it.next()) {
                (Some(k), Some(v)) if k == name => Some(v.to_string()),
                _ => None,
            }
        })
    })
}

#[derive(Debug, Deserialize)]
struct DecideBody {
    decision: Decision,
    #[serde(default)]
    id: Option<String>,
}

pub async fn handler(req: Request) -> Result<Response<serde_json::Value>, Error> {
    if req.method().as_str() != "POST" {
        return error(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    }

    let session = match require_session(&req).await {
        Ok(s) => s,
        Err(e) => return error(StatusCode::UNAUTHORIZED, &e),
    };
    let store = match Store::from_env() {
        Ok(s) => s,
        Err(e) => return error(StatusCode::INTERNAL_SERVER_ERROR, &e),
    };

    let id_from_query = query_param(&req, "id");

    // The request body is a hyper Incoming stream; collect it whole.
    let body_bytes = req
        .into_body()
        .collect()
        .await
        .map_err(|e| Box::new(e) as Error)?
        .to_bytes();
    let body_text = String::from_utf8_lossy(&body_bytes).into_owned();

    let parsed: DecideBody = match serde_json::from_str(&body_text) {
        Ok(p) => p,
        Err(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "body must be JSON: {\"decision\": \"approve\"|\"deny\"|\"allow_once\"|\"allow_always\"}",
            )
        }
    };
    let id = id_from_query.or(parsed.id).filter(|v| !v.is_empty());
    let id = match id {
        Some(v) => v,
        None => {
            return error(
                StatusCode::BAD_REQUEST,
                "approval id is required, as ?id=... or in the JSON body",
            )
        }
    };

    let approval = match store.get_approval(&session.user_id, &id).await {
        Ok(Some(a)) => a,
        Ok(None) => return error(StatusCode::NOT_FOUND, "approval not found"),
        Err(e) => return error(StatusCode::INTERNAL_SERVER_ERROR, &e),
    };

    // Expired while pending: it becomes timed_out, and it cannot be decided.
    if is_expired(&approval, OffsetDateTime::now_utc()) {
        let timed_out = match store.mark_timed_out(&approval.id).await {
            Ok(a) => a,
            Err(e) => return error(StatusCode::INTERNAL_SERVER_ERROR, &e),
        };
        return ok(json!({
            "approval": {
                "id": timed_out.id,
                "action": timed_out.action,
                "target": timed_out.target,
                "status": timed_out.status,
            },
            "note": "approval expired before it was decided; timeout is a terminal state, not a denial, and the gated action did not run",
        }));
    }

    if approval.status != ApprovalStatus::Pending {
        return error(StatusCode::CONFLICT, "approval was already decided");
    }

    let (status, scope) = match parsed.decision {
        Decision::Approve => (ApprovalStatus::Approved, "once"),
        Decision::Deny => (ApprovalStatus::Denied, "once"),
        Decision::AllowOnce => (ApprovalStatus::Approved, "once"),
        Decision::AllowAlways => (ApprovalStatus::Approved, "always"),
    };

    let updated = match store
        .decide_approval(&approval.id, status, Some(scope), &session.user_id)
        .await
    {
        Ok(a) => a,
        Err(e) => return error(StatusCode::INTERNAL_SERVER_ERROR, &e),
    };

    ok(json!({
        "approval": {
            "id": updated.id,
            "action": updated.action,
            "target": updated.target,
            "status": updated.status,
            "scope": updated.scope,
            "decided_at": updated.decided_at,
            "decided_by": updated.decided_by,
        },
    }))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

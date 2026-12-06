//! GET /api/approvals
//! Lists pending and recent approvals with outcome and age, newest first.
//! Pending approvals whose expires_at has passed are transitioned to
//! `timed_out` (a real terminal state, not a denial) before the list is
//! returned, so the client never shows a stale pending approval.
//!
//! Query params: `status` (pending|approved|denied|timed_out, optional),
//! `limit` (default 20, max 100).

use hyper::{Response, StatusCode};
use mews2_approvals::auth::require_session;
use mews2_approvals::store::{is_expired, Store};
use mews2_approvals::types::ApprovalStatus;
use mews2_approvals::{error, ok};
use time::OffsetDateTime;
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

pub async fn handler(req: Request) -> Result<Response<serde_json::Value>, Error> {
    if req.method().as_str() != "GET" {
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

    let limit = query_param(&req, "limit")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let status_filter = query_param(&req, "status");

    let mut approvals = match store.list_approvals(&session.user_id, limit * 2).await {
        Ok(a) => a,
        Err(e) => return error(StatusCode::INTERNAL_SERVER_ERROR, &e),
    };

    // Lazy timeout: pending approvals past expires_at become timed_out.
    let now = OffsetDateTime::now_utc();
    for a in &mut approvals {
        if is_expired(a, now) {
            if let Ok(updated) = store.mark_timed_out(&a.id).await {
                *a = updated;
            }
        }
    }

    // Pending first, then decided, newest first within each group.
    approvals.sort_by(|a, b| {
        let rank = |s: ApprovalStatus| match s {
            ApprovalStatus::Pending => 0,
            _ => 1,
        };
        rank(a.status)
            .cmp(&rank(b.status))
            .then(b.created_at.cmp(&a.created_at))
    });

    if let Some(want) = status_filter {
        let want = want.to_lowercase();
        approvals.retain(|a| {
            serde_json::to_string(&a.status)
                .map(|s| s.trim_matches('"').to_string() == want)
                .unwrap_or(false)
        });
    }
    approvals.truncate(limit);

    let items: Vec<_> = approvals
        .iter()
        .map(|a| {
            let age_seconds = a
                .created_at
                .map(|c| (now - c).whole_seconds())
                .unwrap_or(0);
            json!({
                "id": a.id,
                "action": a.action,
                "target": a.target,
                "status": a.status,
                "scope": a.scope,
                "decided_at": a.decided_at,
                "decided_by": a.decided_by,
                "expires_at": a.expires_at,
                "created_at": a.created_at,
                "age_seconds": age_seconds,
            })
        })
        .collect();

    ok(json!({ "approvals": items }))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

//! GET /api/activity
//! Activity log: recent actions across chats, schedules, and approvals,
//! newest first. Combines recent schedule runs (with their schedule title),
//! recent approval decisions, and recent assistant replies, then sorts the
//! combined list by time.
//!
//! Query params: `limit` (default 20, max 100).

use hyper::{Response, StatusCode};
use mews2_approvals::auth::require_session;
use mews2_approvals::store::Store;
use mews2_approvals::types::{ActivityEntry, ApprovalStatus};
use mews2_approvals::{error, ok};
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
    let per_source = limit.max(5);

    let mut entries: Vec<ActivityEntry> = Vec::new();

    // Schedule runs: title comes from the schedule, status is the run status.
    // A cancelled run reads as cancelled, never as completed.
    if let Ok(runs) = store
        .recent_schedule_runs(&session.user_id, per_source)
        .await
    {
        for run in runs {
            if let Some(at) = run.started_at {
                entries.push(ActivityEntry {
                    kind: "schedule_run".to_string(),
                    title: if run.schedule_title.is_empty() {
                        run.schedule_id.clone()
                    } else {
                        run.schedule_title.clone()
                    },
                    detail: run.result_summary.clone().unwrap_or_default(),
                    status: run.status,
                    at,
                });
            }
        }
    }

    // Approval decisions, recent first.
    if let Ok(approvals) = store.list_approvals(&session.user_id, per_source).await {
        for a in approvals {
            if a.status == ApprovalStatus::Pending {
                continue;
            }
            if let Some(at) = a.decided_at {
                entries.push(ActivityEntry {
                    kind: "approval".to_string(),
                    title: a.action.clone(),
                    detail: format!("{}: {}", a.target, a.action),
                    status: match a.status {
                        ApprovalStatus::Approved => "approved".to_string(),
                        ApprovalStatus::Denied => "denied".to_string(),
                        ApprovalStatus::TimedOut => "timed_out".to_string(),
                        ApprovalStatus::Pending => "pending".to_string(),
                    },
                    at,
                });
            }
        }
    }

    // Recent assistant replies, as chat activity.
    if let Ok(messages) = store.recent_messages(&session.user_id, per_source).await {
        for (chat_title, at, body) in messages {
            let snippet: String = body.chars().take(120).collect();
            entries.push(ActivityEntry {
                kind: "chat".to_string(),
                title: if chat_title.is_empty() {
                    "Chat reply".to_string()
                } else {
                    chat_title
                },
                detail: snippet,
                status: "completed".to_string(),
                at,
            });
        }
    }

    entries.sort_by(|a, b| b.at.cmp(&a.at));
    entries.truncate(limit);

    let items: Vec<_> = entries
        .iter()
        .map(|e| {
            json!({
                "kind": e.kind,
                "title": e.title,
                "detail": e.detail,
                "status": e.status,
                "at": e.at,
            })
        })
        .collect();

    ok(json!({ "activity": items }))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

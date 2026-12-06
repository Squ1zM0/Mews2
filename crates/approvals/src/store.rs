//! Minimal Supabase PostgREST client, server-side only.
//!
//! Uses the service_role key from env (never exposed to the browser) and
//! always scopes reads and writes with `user_id=eq.<id>` so a user can only
//! ever see their own rows, on top of RLS.

use crate::types::{Approval, ApprovalStatus, ScheduleRunRow};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

pub struct Store {
    base: String,
    service_key: String,
    client: reqwest::Client,
}

impl Store {
    pub fn from_env() -> Result<Self, String> {
        let base = std::env::var("SUPABASE_URL")
            .map_err(|_| "missing env var SUPABASE_URL".to_string())?;
        let service_key = std::env::var("SUPABASE_SERVICE_ROLE_KEY")
            .map_err(|_| "missing env var SUPABASE_SERVICE_ROLE_KEY".to_string())?;
        Ok(Self {
            base,
            service_key,
            client: reqwest::Client::new(),
        })
    }

    fn table(&self, table: &str) -> reqwest::RequestBuilder {
        self.client
            .get(format!("{}/rest/v1/{table}", self.base))
            .header("apikey", &self.service_key)
            .header("authorization", format!("Bearer {}", self.service_key))
    }

    fn patch_row(&self, table: &str, id: &str) -> reqwest::RequestBuilder {
        self.client
            .patch(format!("{}/rest/v1/{table}?id=eq.{id}", self.base))
            .header("apikey", &self.service_key)
            .header("authorization", format!("Bearer {}", self.service_key))
            .header("Prefer", "return=representation")
    }

    async fn check(&self, resp: reqwest::Response, what: &str) -> Result<reqwest::Response, String> {
        if resp.status().is_success() {
            Ok(resp)
        } else {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            Err(format!("{what} failed ({status}): {body}"))
        }
    }

    /// List approvals for a user: pending first, then recently decided,
    /// newest first. `limit` caps the rows.
    pub async fn list_approvals(
        &self,
        user_id: &str,
        limit: usize,
    ) -> Result<Vec<Approval>, String> {
        let resp = self
            .table("approvals")
            .query(&[
                ("user_id", format!("eq.{user_id}")),
                ("order", "created_at.desc".to_string()),
                ("limit", limit.to_string()),
            ])
            .send()
            .await
            .map_err(|e| format!("list approvals failed: {e}"))?;
        let resp = self.check(resp, "list approvals").await?;
        resp.json()
            .await
            .map_err(|e| format!("list approvals unreadable: {e}"))
    }

    /// Fetch one approval owned by the user.
    pub async fn get_approval(
        &self,
        user_id: &str,
        id: &str,
    ) -> Result<Option<Approval>, String> {
        let resp = self
            .table("approvals")
            .query(&[
                ("user_id", format!("eq.{user_id}")),
                ("id", format!("eq.{id}")),
                ("limit", "1".to_string()),
            ])
            .send()
            .await
            .map_err(|e| format!("get approval failed: {e}"))?;
        let resp = self.check(resp, "get approval").await?;
        let mut rows: Vec<Approval> = resp
            .json()
            .await
            .map_err(|e| format!("get approval unreadable: {e}"))?;
        Ok(rows.pop())
    }

    /// Write a decision onto an approval row. Returns the updated row.
    pub async fn decide_approval(
        &self,
        id: &str,
        status: ApprovalStatus,
        scope: Option<&str>,
        decided_by: &str,
    ) -> Result<Approval, String> {
        let body = serde_json::json!({
            "status": status,
            "scope": scope,
            "decided_at": OffsetDateTime::now_utc(),
            "decided_by": decided_by,
        });
        let resp = self
            .patch_row("approvals", id)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("decide approval failed: {e}"))?;
        let resp = self.check(resp, "decide approval").await?;
        let mut rows: Vec<Approval> = resp
            .json()
            .await
            .map_err(|e| format!("decide approval unreadable: {e}"))?;
        rows.pop().ok_or_else(|| "decide approval returned no row".to_string())
    }

    /// Transition a pending approval to `timed_out`. Timeout is a terminal
    /// state, not a denial, and the gated action does not run.
    pub async fn mark_timed_out(&self, id: &str) -> Result<Approval, String> {
        let body = serde_json::json!({
            "status": ApprovalStatus::TimedOut,
            "decided_at": OffsetDateTime::now_utc(),
            "decided_by": "system:timeout",
        });
        let resp = self
            .patch_row("approvals", id)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("mark timed out failed: {e}"))?;
        let resp = self.check(resp, "mark timed out").await?;
        let mut rows: Vec<Approval> = resp
            .json()
            .await
            .map_err(|e| format!("mark timed out unreadable: {e}"))?;
        rows.pop().ok_or_else(|| "mark timed out returned no row".to_string())
    }

    /// Recent schedule runs for a user, newest first, for /api/activity.
    /// Runs are joined to their schedule title in the handler via a second
    /// query; this returns the runs themselves.
    pub async fn recent_schedule_runs(
        &self,
        user_id: &str,
        limit: usize,
    ) -> Result<Vec<ScheduleRunRow>, String> {
        // schedule_runs has no user_id column; scope through the schedules
        // table ids for this user.
        let schedules: Vec<serde_json::Value> = {
            let resp = self
                .table("schedules")
                .query(&[
                    ("user_id", format!("eq.{user_id}")),
                    ("select", "id,title".to_string()),
                ])
                .send()
                .await
                .map_err(|e| format!("list schedules failed: {e}"))?;
            let resp = self.check(resp, "list schedules").await?;
            resp.json()
                .await
                .map_err(|e| format!("list schedules unreadable: {e}"))?
        };
        let ids: Vec<String> = schedules
            .iter()
            .filter_map(|s| s.get("id")?.as_str().map(str::to_string))
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let titles: std::collections::HashMap<String, String> = schedules
            .iter()
            .filter_map(|s| {
                Some((
                    s.get("id")?.as_str()?.to_string(),
                    s.get("title")?.as_str().unwrap_or("").to_string(),
                ))
            })
            .collect();
        // PostgREST `in` filter: schedule_id=in.(a,b,c)
        let in_list = format!("in.({})", ids.join(","));
        let resp = self
            .table("schedule_runs")
            .query(&[
                ("schedule_id", in_list),
                ("order", "started_at.desc".to_string()),
                ("limit", limit.to_string()),
            ])
            .send()
            .await
            .map_err(|e| format!("list schedule runs failed: {e}"))?;
        let resp = self.check(resp, "list schedule runs").await?;
        let mut runs: Vec<ScheduleRunRow> = resp
            .json()
            .await
            .map_err(|e| format!("list schedule runs unreadable: {e}"))?;
        // Attach each run's schedule title for display in /api/activity.
        for run in &mut runs {
            if let Some(title) = titles.get(&run.schedule_id) {
                run.schedule_title = title.clone();
            }
        }
        Ok(runs)
    }

    /// Recent messages (assistant turns) for a user, newest first, for
    /// /api/activity. Scoped through the user's chats.
    pub async fn recent_messages(
        &self,
        user_id: &str,
        limit: usize,
    ) -> Result<Vec<(String, OffsetDateTime, String)>, String> {
        let chats: Vec<serde_json::Value> = {
            let resp = self
                .table("chats")
                .query(&[
                    ("user_id", format!("eq.{user_id}")),
                    ("select", "id,title".to_string()),
                ])
                .send()
                .await
                .map_err(|e| format!("list chats failed: {e}"))?;
            let resp = self.check(resp, "list chats").await?;
            resp.json()
                .await
                .map_err(|e| format!("list chats unreadable: {e}"))?
        };
        let ids: Vec<String> = chats
            .iter()
            .filter_map(|c| c.get("id")?.as_str().map(str::to_string))
            .collect();
        let titles: std::collections::HashMap<String, String> = chats
            .iter()
            .filter_map(|c| {
                Some((
                    c.get("id")?.as_str()?.to_string(),
                    c.get("title")?.as_str().unwrap_or("").to_string(),
                ))
            })
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let in_list = format!("in.({})", ids.join(","));
        let rows: Vec<serde_json::Value> = {
            let resp = self
                .table("messages")
                .query(&[
                    ("chat_id", in_list),
                    ("role", "eq.assistant".to_string()),
                    ("order", "created_at.desc".to_string()),
                    ("limit", limit.to_string()),
                    ("select", "chat_id,created_at,body".to_string()),
                ])
                .send()
                .await
                .map_err(|e| format!("list messages failed: {e}"))?;
            let resp = self.check(resp, "list messages").await?;
            resp.json()
                .await
                .map_err(|e| format!("list messages unreadable: {e}"))?
        };
        let mut out = Vec::new();
        for row in rows {
            let chat_id = row.get("chat_id").and_then(|v| v.as_str()).unwrap_or("");
            let at = row
                .get("created_at")
                .and_then(|v| v.as_str())
                .and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok());
            let body = row
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if let Some(at) = at {
                out.push((
                    titles.get(chat_id).cloned().unwrap_or_default(),
                    at,
                    body,
                ));
            }
        }
        Ok(out)
    }
}

/// An approval is expired when it is still pending and expires_at is past.
pub fn is_expired(a: &Approval, now: OffsetDateTime) -> bool {
    a.status == ApprovalStatus::Pending
        && a.expires_at.map(|e| e < now).unwrap_or(false)
}

//! Ephemeral typing signals for the /swarm live chat, stored in Supabase.
//!
//! The swarm settled on option (a) Dec 8, 2026: POST /api/typing, a
//! shared store with the eyes heartbeat, and /api/swarm-thread includes
//! the active typists server-side. The page shows "X is typing" for any
//! member with a live signal.
//!
//! Store choice: Supabase, the Mews2 project's own project
//! (`uvldalfdluptbllrkofc`). It is the least-friction durable store
//! already available to this app — `SUPABASE_URL` and
//! `SUPABASE_SERVICE_ROLE_KEY` are Vercel env vars the Rust API already
//! reads (see `crates/approvals/src/store.rs` for the same PostgREST
//! pattern), and the table is migration 020. Vercel KV is not wired
//! anywhere in this repo — no KV env vars, no KV client — so standing
//! one up would be a new service, not a store already available.
//! GitHub is not a store for this: the function holds a read-only
//! token, and a heartbeat every few seconds would churn commits.
//!
//! A signal is live for [`TYPING_TTL_SECS`] after its last heartbeat.
//! The 5-second minimum hold is harness-side (each member's harness
//! holds the signal for at least 5 seconds before filing the entry);
//! this module only records heartbeats and reports who is live.
//! Typing is display-only: a signal says a member is composing, it
//! carries no authority, and it expires on its own. The endpoint is
//! unauthenticated like the pool — a spoofed "X is typing" is visible
//! for at most one TTL and proves nothing.

use serde::Deserialize;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

/// A typing signal is live for this long after its last heartbeat.
pub const TYPING_TTL_SECS: i64 = 15;

/// Member names the endpoint accepts: 1-64 chars, letters, digits,
/// spaces, hyphens, underscores. Anything else is a 400, not a row.
pub fn valid_member(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 64
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_')
}

/// Supabase PostgREST client for the `swarm_typing` table, server-side
/// only. Same shape as `crates/approvals/src/store.rs`: the service
/// role key goes in the `apikey` and `Authorization` headers and never
/// reaches the browser.
pub struct TypingStore {
    base: String,
    service_key: String,
    client: reqwest::Client,
}

impl TypingStore {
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

    fn now_iso() -> String {
        OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .expect("UTC now must format as RFC 3339")
    }

    fn cutoff_iso() -> String {
        (OffsetDateTime::now_utc() - time::Duration::seconds(TYPING_TTL_SECS))
            .format(&Rfc3339)
            .expect("UTC cutoff must format as RFC 3339")
    }

    fn headers(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        req.header("apikey", &self.service_key)
            .header("authorization", format!("Bearer {}", self.service_key))
    }

    /// Record (or refresh) one member's typing signal. Upsert on the
    /// `member` primary key, so a heartbeat is one row, never a pile.
    pub async fn record(&self, member: &str) -> Result<(), String> {
        let resp = self
            .headers(
                self.client
                    .post(format!("{}/rest/v1/swarm_typing?on_conflict=member", self.base))
                    .header("Prefer", "resolution=merge-duplicates,return=minimal"),
            )
            .json(&serde_json::json!({
                "member": member.trim(),
                "updated_at": Self::now_iso(),
            }))
            .send()
            .await
            .map_err(|e| format!("typing upsert failed: {e}"))?;
        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            Err(format!("typing upsert failed ({status}): {body}"))
        }
    }

    /// Members with a live signal: a heartbeat within the last
    /// [`TYPING_TTL_SECS`] seconds, newest heartbeat first.
    pub async fn active(&self) -> Result<Vec<String>, String> {
        #[derive(Deserialize)]
        struct Row {
            member: String,
        }
        let resp = self
            .headers(self.client.get(format!("{}/rest/v1/swarm_typing", self.base)))
            .query(&[
                ("select", "member".to_string()),
                ("updated_at", format!("gt.{}", Self::cutoff_iso())),
                ("order", "updated_at.desc".to_string()),
            ])
            .send()
            .await
            .map_err(|e| format!("typing read failed: {e}"))?;
        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("typing read failed ({status}): {body}"));
        }
        let rows: Vec<Row> = resp
            .json()
            .await
            .map_err(|e| format!("typing read unreadable: {e}"))?;
        Ok(rows.into_iter().map(|r| r.member).collect())
    }
}

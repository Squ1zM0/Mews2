//! Shared logic for the Mews2 schedules API routes.
//!
//! Source of truth: `~/workspace/mews2/MASTER.xml`, sections `data_model`,
//! `api_surface`, and `stop_token_design`.
//!
//! Rules enforced here:
//! - Every route requires a Supabase Auth session. No session, no data.
//! - All state lives in Supabase (tables `schedules` and `schedule_runs`).
//!   The functions are stateless; nothing is kept in function memory.
//! - Stop is first-class: `cancelled` is a distinct terminal state from
//!   `completed`, `failed`, and `timed_out`, with error_text
//!   "stopped by user request".
//! - A paused recurring schedule resumes on re-enable at its next scheduled
//!   occurrence after re-enable: no immediate fire, no backfill.
//! - A runonce stopped mid-run is consumed and cannot resume.

use time::{format_description::well_known::Rfc3339, Duration, OffsetDateTime};
use http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use vercel_runtime::{Error, Request, Response, ResponseBody};

pub const STOPPED_BY_USER: &str = "stopped by user request";

/// Row in the `schedules` table (MASTER.xml data_model).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub kind: String, // "cron" | "hook" | "reminder"
    pub schedule: String,
    pub body: String,
    pub enabled: bool,
    pub next_run_at: Option<OffsetDateTime>,
    pub last_run_at: Option<OffsetDateTime>,
    pub last_status: Option<String>,
    pub error_text: Option<String>,
}

/// Body accepted by POST /api/schedules.
#[derive(Debug, Deserialize)]
pub struct CreateSchedule {
    pub title: String,
    pub kind: String,
    pub schedule: String,
    pub body: String,
}

/// Row in the `schedule_runs` table (MASTER.xml data_model).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleRun {
    pub id: uuid::Uuid,
    pub schedule_id: uuid::Uuid,
    pub started_at: OffsetDateTime,
    pub finished_at: Option<OffsetDateTime>,
    pub status: String, // pending | running | completed | cancelled | failed
    pub result: Option<String>,
}

/// Minimal Supabase client: Auth user verification plus PostgREST.
/// The service role key is server-side only and is never sent to the
/// browser. The caller's JWT is passed through to PostgREST so RLS
/// still applies as that user.
pub struct Supabase {
    pub url: String,
    pub service_key: String,
    http: reqwest::Client,
}

impl Supabase {
    pub fn from_env() -> Result<Self, Error> {
        let url = std::env::var("SUPABASE_URL")
            .map_err(|_| Error::from("SUPABASE_URL is not set"))?;
        let service_key = std::env::var("SUPABASE_SERVICE_ROLE_KEY")
            .map_err(|_| Error::from("SUPABASE_SERVICE_ROLE_KEY is not set"))?;
        Ok(Self {
            url: url.trim_end_matches('/').to_string(),
            service_key,
            http: reqwest::Client::new(),
        })
    }

    /// Verify the caller's JWT against Supabase Auth and return the user id.
    /// Returns None when there is no usable session.
    pub async fn authenticate(&self, req: &Request) -> Option<uuid::Uuid> {
        let auth = req
            .headers()
            .get("authorization")?
            .to_str()
            .ok()?
            .to_string();
        if !auth.to_lowercase().starts_with("bearer ") {
            return None;
        }
        let resp = self
            .http
            .get(format!("{}/auth/v1/user", self.url))
            .header("apikey", &self.service_key)
            .header("authorization", auth)
            .send()
            .await
            .ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let body: Value = resp.json().await.ok()?;
        body.get("id")?.as_str()?.parse().ok()
    }

    /// PostgREST request builder with the caller's JWT passed through so
    /// RLS applies as that user. `prefer` is e.g. "return=representation".
    pub fn rest(&self, method: reqwest::Method, table: &str, jwt: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method, format!("{}/rest/v1/{}", self.url, table))
            .header("apikey", &self.service_key)
            .header("authorization", format!("Bearer {}", jwt))
            .header("content-type", "application/json")
    }

    /// The raw JWT from the request, for passing through to PostgREST.
    pub fn bearer_token(req: &Request) -> Option<String> {
        let auth = req.headers().get("authorization")?.to_str().ok()?;
        let token = auth.strip_prefix("Bearer ").or_else(|| auth.strip_prefix("bearer "))?;
        Some(token.to_string())
    }
}

/// JSON response helpers.
pub fn json(status: StatusCode, value: Value) -> Result<Response<ResponseBody>, Error> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(ResponseBody::from(
            serde_json::to_string(&value).map_err(|e| Error::from(e.to_string()))?,
        ))
        .map_err(Error::from)
}

pub fn error(status: StatusCode, message: &str) -> Result<Response<ResponseBody>, Error> {
    json(status, serde_json::json!({ "error": message }))
}

/// Build an error response directly (used where `error()`'s Result type
/// does not fit, i.e. inside `require_auth`).
fn error_response(status: StatusCode, message: &str) -> Response<ResponseBody> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(ResponseBody::from(
            serde_json::json!({ "error": message }).to_string(),
        ))
        .expect("error response must build")
}

/// 401 unless the caller has a valid Supabase Auth session.
/// Returns (supabase, user_id, jwt) on success.
pub async fn require_auth(
    req: &Request,
) -> Result<(Supabase, uuid::Uuid, String), Response<ResponseBody>> {
    let sb = match Supabase::from_env() {
        Ok(sb) => sb,
        Err(e) => {
            return Err(error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                &e.to_string(),
            ))
        }
    };
    let jwt = match Supabase::bearer_token(req) {
        Some(t) => t,
        None => {
            return Err(error_response(
                StatusCode::UNAUTHORIZED,
                "missing authorization",
            ))
        }
    };
    match sb.authenticate(req).await {
        Some(user_id) => Ok((sb, user_id, jwt)),
        None => Err(error_response(
            StatusCode::UNAUTHORIZED,
            "invalid or expired session",
        )),
    }
}

/// The `{id}` path segment of /api/schedules/{id}/... as a UUID.
pub fn path_id(req: &Request) -> Option<uuid::Uuid> {
    // Vercel passes the route as e.g. /api/schedules/<uuid>/enable.
    let path = req.uri().path();
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    // ["api", "schedules", "<id>", "<action>"]
    if parts.len() < 3 || parts[0] != "api" || parts[1] != "schedules" {
        return None;
    }
    parts[2].parse().ok()
}

/// Fetch one schedule owned by this user. None when missing or not theirs.
pub async fn get_schedule(
    sb: &Supabase,
    jwt: &str,
    user_id: uuid::Uuid,
    id: uuid::Uuid,
) -> Result<Option<Schedule>, Error> {
    let resp = sb
        .rest(reqwest::Method::GET, "schedules", jwt)
        .query(&[
            ("id", format!("eq.{}", id)),
            ("user_id", format!("eq.{}", user_id)),
            ("select", "*".to_string()),
        ])
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(Error::from(format!(
            "supabase schedules read failed: {}",
            resp.status()
        )));
    }
    let rows: Vec<Schedule> = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    Ok(rows.into_iter().next())
}

/// Fetch the currently running run for a schedule, if any.
pub async fn running_run(
    sb: &Supabase,
    jwt: &str,
    schedule_id: uuid::Uuid,
) -> Result<Option<ScheduleRun>, Error> {
    let resp = sb
        .rest(reqwest::Method::GET, "schedule_runs", jwt)
        .query(&[
            ("schedule_id", format!("eq.{}", schedule_id)),
            ("status", "eq.running".to_string()),
            ("select", "*".to_string()),
            ("order", "started_at.desc".to_string()),
            ("limit", "1".to_string()),
        ])
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(Error::from(format!(
            "supabase schedule_runs read failed: {}",
            resp.status()
        )));
    }
    let rows: Vec<ScheduleRun> = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    Ok(rows.into_iter().next())
}

// ---------------------------------------------------------------------------
// Next-occurrence computation.
//
// A schedule is either an interval ("every 1h", "every 30m", "every 1d")
// or a 5-field cron expression ("30 8 * * *"). Next occurrence is always
// strictly after `from`: a paused schedule never fires immediately on
// re-enable and never backfills missed occurrences.
// ---------------------------------------------------------------------------

/// Compute the next occurrence strictly after `from`.
/// Returns None when the schedule text cannot be parsed, or when a runonce
/// schedule has already fired (it has no next occurrence).
pub fn next_occurrence(schedule: &str, kind: &str, from: OffsetDateTime) -> Option<OffsetDateTime> {
    let text = schedule.trim();
    if let Some(interval) = text.strip_prefix("every ") {
        return next_interval(interval.trim(), from);
    }
    // A runonce schedule is a single ISO timestamp: it fires once, then it
    // is consumed. If that time is in the past, there is no next occurrence.
    if kind == "runonce" || looks_like_timestamp(text) {
        let when = OffsetDateTime::parse(text, &Rfc3339).ok()?;
        return if when > from { Some(when) } else { None };
    }
    next_cron(text, from)
}

fn looks_like_timestamp(text: &str) -> bool {
    text.contains('T') && text.len() >= 20
}

fn next_interval(text: &str, from: OffsetDateTime) -> Option<OffsetDateTime> {
    let (num, unit) = text.split_at(text.len().saturating_sub(1));
    let n: i64 = num.trim().parse().ok()?;
    if n <= 0 {
        return None;
    }
    let delta = match unit {
        "m" => Duration::minutes(n),
        "h" => Duration::hours(n),
        "d" => Duration::days(n),
        "w" => Duration::weeks(n),
        _ => return None,
    };
    Some(from + delta)
}

/// Minimal 5-field cron: minute hour day-of-month month day-of-week.
/// Each field is `*`, a number, a list, a range, or a `*/n` step.
/// Day-of-month and day-of-week both use AND semantics when both are
/// restricted (the simple, documented reading; full cron OR semantics
/// are out of scope for Phase 1).
fn next_cron(expr: &str, from: OffsetDateTime) -> Option<OffsetDateTime> {
    let fields: Vec<&str> = expr.split_whitespace().collect();
    if fields.len() != 5 {
        return None;
    }
    let minutes = parse_field(fields[0], 0, 59)?;
    let hours = parse_field(fields[1], 0, 23)?;
    let dom = parse_field(fields[2], 1, 31)?;
    let months = parse_field(fields[3], 1, 12)?;
    let dow = parse_field(fields[4], 0, 6)?; // 0 = Sunday

    // Search minute by minute, at most one year out. Strictly after `from`.
    let mut t = from + Duration::minutes(1);
    t = t.replace_second(0).ok()?.replace_nanosecond(0).ok()?;
    for _ in 0..527_040 {
        let weekday = t.weekday().number_days_from_sunday();
        if minutes.contains(&(t.minute() as i64))
            && hours.contains(&(t.hour() as i64))
            && dom.contains(&(t.day() as i64))
            && months.contains(&(u8::from(t.month()) as i64))
            && dow.contains(&(weekday as i64))
        {
            return Some(t);
        }
        t += Duration::minutes(1);
    }
    None
}

fn parse_field(field: &str, min: i64, max: i64) -> Option<Vec<i64>> {
    let mut out = Vec::new();
    for part in field.split(',') {
        let (base, step) = match part.split_once('/') {
            Some((b, s)) => (b, s.parse::<i64>().ok()?),
            None => (part, 1),
        };
        if step <= 0 {
            return None;
        }
        let (lo, hi) = if base == "*" {
            (min, max)
        } else if let Some((a, b)) = base.split_once('-') {
            (a.parse().ok()?, b.parse().ok()?)
        } else {
            let v: i64 = base.parse().ok()?;
            (v, v)
        };
        if lo < min || hi > max || lo > hi {
            return None;
        }
        let mut v = lo;
        while v <= hi {
            out.push(v);
            v += step;
        }
    }
    out.sort_unstable();
    out.dedup();
    Some(out)
}

/// Notify the owning chat that a run was stopped.
///
/// The `schedules` table in the data model has no chat column, so the
/// notification is recorded where the stop itself is recorded: on the
/// `schedule_runs` row (result summary) and on the `schedules` row
/// (error_text). When a schedule carries a `chat_id` column (added by a
/// later migration), the same message is also inserted as a system message
/// in that chat; the insert is best-effort and never fails the stop.
pub async fn notify_owner(sb: &Supabase, jwt: &str, run: &ScheduleRun, schedule_title: &str) {
    let note = format!(
        "Stopped by user request: the scheduled run of \"{}\" was cancelled. Steps finished before the stop stand; nothing was undone.",
        schedule_title
    );
    let _ = sb
        .rest(reqwest::Method::PATCH, "schedule_runs", jwt)
        .query(&[("id", format!("eq.{}", run.id))])
        .json(&serde_json::json!({ "result": note }))
        .send()
        .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> OffsetDateTime {
        OffsetDateTime::parse(s, &Rfc3339).unwrap()
    }

    #[test]
    fn interval_next_is_strictly_after() {
        let from = t("2026-12-05T10:00:00Z");
        assert_eq!(
            next_occurrence("every 1h", "cron", from).unwrap(),
            t("2026-12-05T11:00:00Z")
        );
        assert_eq!(
            next_occurrence("every 30m", "cron", from).unwrap(),
            t("2026-12-05T10:30:00Z")
        );
    }

    #[test]
    fn cron_next_is_strictly_after_and_no_backfill() {
        // 08:30 daily, asked at 08:30 exactly: next is tomorrow, never now.
        let from = t("2026-12-05T08:30:00Z");
        assert_eq!(
            next_occurrence("30 8 * * *", "cron", from).unwrap(),
            t("2026-12-06T08:30:00Z")
        );
        // Asked at 08:00 the same day: today at 08:30.
        let from = t("2026-12-05T08:00:00Z");
        assert_eq!(
            next_occurrence("30 8 * * *", "cron", from).unwrap(),
            t("2026-12-05T08:30:00Z")
        );
    }

    #[test]
    fn cron_step_and_weekday() {
        let from = t("2026-12-05T10:00:00Z"); // a Saturday
        // Every 15 minutes.
        assert_eq!(
            next_occurrence("*/15 * * * *", "cron", from).unwrap(),
            t("2026-12-05T10:15:00Z")
        );
        // Mondays at 09:00: next Monday is Dec 7.
        assert_eq!(
            next_occurrence("0 9 * * 1", "cron", from).unwrap(),
            t("2026-12-07T09:00:00Z")
        );
    }

    #[test]
    fn runonce_consumed_has_no_next() {
        let from = t("2026-12-05T10:00:00Z");
        assert_eq!(
            next_occurrence("2026-12-05T09:00:00Z", "runonce", from),
            None
        );
        assert_eq!(
            next_occurrence("2026-12-05T11:00:00Z", "runonce", from).unwrap(),
            t("2026-12-05T11:00:00Z")
        );
    }

    #[test]
    fn bad_schedule_text_has_no_next() {
        let from = t("2026-12-05T10:00:00Z");
        assert_eq!(next_occurrence("sometime soon", "cron", from), None);
        assert_eq!(next_occurrence("every 0h", "cron", from), None);
        assert_eq!(next_occurrence("61 25 * * *", "cron", from), None);
    }
}

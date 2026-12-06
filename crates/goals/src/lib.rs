//! Shared helpers for the Mews2 goals API routes.
//!
//! Source of truth: `MASTER.xml` sections `api_surface` and `data_model`.
//!
//! Rules enforced here:
//! - Every route requires a Supabase Auth session (Bearer JWT, verified
//!   against Supabase Auth). No session, no data.
//! - All Supabase access goes through PostgREST with the *user's* JWT and
//!   the anon key, so Row Level Security applies. The service role key is
//!   never used here and never leaves the server.
//! - Goals have exactly one level of subgoals: a goal whose parent is set
//!   may not itself become a parent.
//! - Complete keeps history and is reversible: completing sets
//!   `completed_at`, reopening clears it. Nothing is deleted by completing.

use bytes::Bytes;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use http_body_util::BodyExt;
use serde::{Deserialize, Serialize};
use vercel_runtime::{Request, Response, ResponseBody};

pub const MAX_TITLE_LEN: usize = 200;

/// A goal row from the `goals` table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: GoalStatus,
    pub parent_goal_id: Option<String>,
    pub created_at: OffsetDateTime,
    pub completed_at: Option<OffsetDateTime>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<GoalEntry>,
}

/// A dated progress entry from the `goal_entries` table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalEntry {
    pub id: String,
    pub goal_id: String,
    pub entry: String,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GoalStatus {
    Tracking,
    Completed,
}

impl GoalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            GoalStatus::Tracking => "tracking",
            GoalStatus::Completed => "completed",
        }
    }
}

/// Body for POST /api/goals.
#[derive(Debug, Deserialize)]
pub struct CreateGoalRequest {
    pub title: String,
    pub description: Option<String>,
    pub parent_goal_id: Option<String>,
}

/// Body for POST /api/goals/{id}/entries.
#[derive(Debug, Deserialize)]
pub struct AddEntryRequest {
    pub entry: String,
}

/// Body for POST /api/goals/{id}/complete.
/// `reopen: true` reverses a completion; omitted or false completes.
#[derive(Debug, Default, Deserialize)]
pub struct CompleteGoalRequest {
    #[serde(default)]
    pub reopen: bool,
}

/// Errors that map to an HTTP status and a JSON `{ "error": ... }` body.
#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    Unauthorized(String),
    NotFound(String),
    Upstream(String),
}

impl ApiError {
    /// HTTP status code for this error, as a plain u16.
    pub fn status(&self) -> u16 {
        match self {
            ApiError::BadRequest(_) => 400,
            ApiError::Unauthorized(_) => 401,
            ApiError::NotFound(_) => 404,
            ApiError::Upstream(_) => 502,
        }
    }

    pub fn message(&self) -> String {
        match self {
            ApiError::BadRequest(m)
            | ApiError::Unauthorized(m)
            | ApiError::NotFound(m)
            | ApiError::Upstream(m) => m.clone(),
        }
    }

    pub fn into_response(self) -> Response<ResponseBody> {
        let body = serde_json::json!({ "error": self.message() }).to_string();
        Response::builder()
            .status(self.status())
            .header("content-type", "application/json")
            .body(ResponseBody::from(body))
            .expect("building an error response never fails")
    }
}

pub fn json_response<T: Serialize>(status: u16, value: &T) -> Response<ResponseBody> {
    let body = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string());
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(ResponseBody::from(body))
        .expect("building a JSON response never fails")
}

/// A verified Supabase Auth session: the user id (`sub`) from the JWT.
pub struct Session {
    pub user_id: String,
    pub jwt: String,
}

/// Minimal Supabase client: PostgREST + Auth, called with the user's JWT
/// so RLS restricts every row to that user. Stateless; built per request.
pub struct Supabase {
    url: String,
    anon_key: String,
    http: reqwest::Client,
}

impl Supabase {
    pub fn from_env() -> Result<Self, ApiError> {
        let url = std::env::var("SUPABASE_URL")
            .map_err(|_| ApiError::Upstream("SUPABASE_URL is not set".to_string()))?;
        let anon_key = std::env::var("SUPABASE_ANON_KEY")
            .map_err(|_| ApiError::Upstream("SUPABASE_ANON_KEY is not set".to_string()))?;
        Ok(Self {
            url: url.trim_end_matches('/').to_string(),
            anon_key,
            http: reqwest::Client::new(),
        })
    }

    /// Verify the Bearer JWT against Supabase Auth. Returns the session
    /// (user id) on success, 401 otherwise.
    pub async fn verify_session(&self, auth_header: Option<&str>) -> Result<Session, ApiError> {
        let header = auth_header
            .ok_or_else(|| ApiError::Unauthorized("missing Authorization header".to_string()))?;
        let jwt = header
            .strip_prefix("Bearer ")
            .ok_or_else(|| ApiError::Unauthorized("Authorization must be a Bearer token".into()))?
            .trim();
        if jwt.is_empty() {
            return Err(ApiError::Unauthorized("empty Bearer token".into()));
        }
        let resp = self
            .http
            .get(format!("{}/auth/v1/user", self.url))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {jwt}"))
            .send()
            .await
            .map_err(|e| ApiError::Upstream(format!("auth verification failed: {e}")))?;
        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(ApiError::Unauthorized("invalid or expired session".into()));
        }
        if !resp.status().is_success() {
            return Err(ApiError::Upstream(format!(
                "auth verification returned {}",
                resp.status()
            )));
        }
        #[derive(Deserialize)]
        struct AuthUser {
            id: String,
        }
        let user: AuthUser = resp
            .json()
            .await
            .map_err(|e| ApiError::Upstream(format!("auth response unreadable: {e}")))?;
        Ok(Session {
            user_id: user.id,
            jwt: jwt.to_string(),
        })
    }

    fn rest(&self, session: &Session, path: &str) -> reqwest::RequestBuilder {
        self.http
            .request(
                reqwest::Method::GET,
                format!("{}/rest/v1/{}", self.url, path),
            )
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", session.jwt))
            .header("Accept", "application/json")
    }

    /// Fetch one goal by id. RLS means a goal belonging to another user
    /// simply is not returned, which surfaces here as NotFound.
    pub async fn get_goal(&self, session: &Session, goal_id: &str) -> Result<Goal, ApiError> {
        let resp = self
            .rest(session, "goals")
            .query(&[
                ("id", format!("eq.{goal_id}")),
                ("select", "*".to_string()),
            ])
            .send()
            .await
            .map_err(|e| ApiError::Upstream(format!("failed to read goal: {e}")))?;
        if !resp.status().is_success() {
            return Err(ApiError::Upstream(format!(
                "failed to read goal: upstream {}",
                resp.status()
            )));
        }
        let mut goals: Vec<Goal> = resp
            .json()
            .await
            .map_err(|e| ApiError::Upstream(format!("goal response unreadable: {e}")))?;
        goals
            .pop()
            .ok_or_else(|| ApiError::NotFound(format!("goal {goal_id} not found")))
    }

    /// List the user's goals. `status` filters to tracking, completed, or
    /// all. Results are tracking first, then newest first within a status.
    pub async fn list_goals(
        &self,
        session: &Session,
        status: Option<&str>,
        include_entries: bool,
    ) -> Result<Vec<Goal>, ApiError> {
        let mut query: Vec<(String, String)> = vec![
            ("select".to_string(), "*".to_string()),
            ("order".to_string(), "created_at.desc".to_string()),
        ];
        if let Some(s) = status {
            if s != "all" {
                query.push(("status".to_string(), format!("eq.{s}")));
            }
        }
        let resp = self
            .rest(session, "goals")
            .query(&query)
            .send()
            .await
            .map_err(|e| ApiError::Upstream(format!("failed to list goals: {e}")))?;
        if !resp.status().is_success() {
            return Err(ApiError::Upstream(format!(
                "failed to list goals: upstream {}",
                resp.status()
            )));
        }
        let mut goals: Vec<Goal> = resp
            .json()
            .await
            .map_err(|e| ApiError::Upstream(format!("goals response unreadable: {e}")))?;
        // Tracking first, then newest first inside each status.
        goals.sort_by(|a, b| {
            let rank = |g: &Goal| match g.status {
                GoalStatus::Tracking => 0,
                GoalStatus::Completed => 1,
            };
            rank(a)
                .cmp(&rank(b))
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        if include_entries {
            for goal in &mut goals {
                goal.entries = self.list_entries(session, &goal.id.clone()).await?;
            }
        }
        Ok(goals)
    }

    /// Create a goal. Enforces one level of subgoals: when a parent is
    /// given, the parent must exist, belong to this user, and must not
    /// itself have a parent.
    pub async fn create_goal(
        &self,
        session: &Session,
        req: CreateGoalRequest,
    ) -> Result<Goal, ApiError> {
        let title = req.title.trim().to_string();
        if title.is_empty() {
            return Err(ApiError::BadRequest("title must not be empty".into()));
        }
        if title.chars().count() > MAX_TITLE_LEN {
            return Err(ApiError::BadRequest(format!(
                "title must be at most {MAX_TITLE_LEN} characters"
            )));
        }
        if let Some(parent_id) = &req.parent_goal_id {
            let parent = self.get_goal(session, parent_id).await?;
            if parent.parent_goal_id.is_some() {
                return Err(ApiError::BadRequest(
                    "a subgoal cannot have a subgoal: only one level of subgoals is allowed"
                        .into(),
                ));
            }
        }
        let body = serde_json::json!({
            "user_id": session.user_id,
            "title": title,
            "description": req.description.map(|d| d.trim().to_string()),
            "status": "tracking",
            "parent_goal_id": req.parent_goal_id,
        });
        let resp = self
            .http
            .post(format!("{}/rest/v1/goals", self.url))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", session.jwt))
            .header("Prefer", "return=representation")
            .json(&body)
            .send()
            .await
            .map_err(|e| ApiError::Upstream(format!("failed to create goal: {e}")))?;
        if !resp.status().is_success() {
            return Err(ApiError::Upstream(format!(
                "failed to create goal: upstream {}",
                resp.status()
            )));
        }
        let mut goals: Vec<Goal> = resp
            .json()
            .await
            .map_err(|e| ApiError::Upstream(format!("goal response unreadable: {e}")))?;
        goals
            .pop()
            .ok_or_else(|| ApiError::Upstream("goal created but no row returned".into()))
    }

    /// List dated progress entries for one goal, newest first.
    pub async fn list_entries(
        &self,
        session: &Session,
        goal_id: &str,
    ) -> Result<Vec<GoalEntry>, ApiError> {
        let resp = self
            .rest(session, "goal_entries")
            .query(&[
                ("goal_id", format!("eq.{goal_id}")),
                ("select", "*".to_string()),
                ("order", "created_at.desc".to_string()),
            ])
            .send()
            .await
            .map_err(|e| ApiError::Upstream(format!("failed to list entries: {e}")))?;
        if !resp.status().is_success() {
            return Err(ApiError::Upstream(format!(
                "failed to list entries: upstream {}",
                resp.status()
            )));
        }
        resp.json()
            .await
            .map_err(|e| ApiError::Upstream(format!("entries response unreadable: {e}")))
    }

    /// Add a dated progress entry to a goal the user owns.
    pub async fn add_entry(
        &self,
        session: &Session,
        goal_id: &str,
        req: AddEntryRequest,
    ) -> Result<GoalEntry, ApiError> {
        // Ownership check first: RLS hides other users' goals, so a
        // foreign goal surfaces as NotFound here.
        self.get_goal(session, goal_id).await?;
        let entry = req.entry.trim().to_string();
        if entry.is_empty() {
            return Err(ApiError::BadRequest("entry must not be empty".into()));
        }
        let body = serde_json::json!({ "goal_id": goal_id, "entry": entry });
        let resp = self
            .http
            .post(format!("{}/rest/v1/goal_entries", self.url))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", session.jwt))
            .header("Prefer", "return=representation")
            .json(&body)
            .send()
            .await
            .map_err(|e| ApiError::Upstream(format!("failed to add entry: {e}")))?;
        if !resp.status().is_success() {
            return Err(ApiError::Upstream(format!(
                "failed to add entry: upstream {}",
                resp.status()
            )));
        }
        let mut entries: Vec<GoalEntry> = resp
            .json()
            .await
            .map_err(|e| ApiError::Upstream(format!("entry response unreadable: {e}")))?;
        entries
            .pop()
            .ok_or_else(|| ApiError::Upstream("entry created but no row returned".into()))
    }

    /// Complete a goal, or reopen it when `reopen` is true. History is
    /// kept in both directions: completing stamps `completed_at`,
    /// reopening clears it. Nothing is deleted.
    pub async fn set_completed(
        &self,
        session: &Session,
        goal_id: &str,
        reopen: bool,
    ) -> Result<Goal, ApiError> {
        let goal = self.get_goal(session, goal_id).await?;
        let (status, completed_at) = if reopen {
            ("tracking", serde_json::Value::Null)
        } else {
            ("completed", serde_json::json!(OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_default()))
        };
        if goal.status.as_str() == status {
            // Already in the requested state: idempotent, return as-is.
            return Ok(goal);
        }
        let body = serde_json::json!({ "status": status, "completed_at": completed_at });
        let resp = self
            .http
            .patch(format!("{}/rest/v1/goals", self.url))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", session.jwt))
            .header("Prefer", "return=representation")
            .query(&[("id", format!("eq.{goal_id}"))])
            .json(&body)
            .send()
            .await
            .map_err(|e| ApiError::Upstream(format!("failed to update goal: {e}")))?;
        if !resp.status().is_success() {
            return Err(ApiError::Upstream(format!(
                "failed to update goal: upstream {}",
                resp.status()
            )));
        }
        let mut goals: Vec<Goal> = resp
            .json()
            .await
            .map_err(|e| ApiError::Upstream(format!("goal response unreadable: {e}")))?;
        goals
            .pop()
            .ok_or_else(|| ApiError::Upstream("goal updated but no row returned".into()))
    }
}

/// Split a request into its head (method, uri, headers) and its body
/// bytes. The vercel_runtime `Request` carries a streaming
/// `hyper::body::Incoming` body, so it must be collected before it
/// can be read. Handlers use the head for routing and auth, and the
/// bytes for JSON decoding.
pub async fn split_request(
    req: Request,
) -> Result<(http::request::Parts, Bytes), ApiError> {
    let (parts, body) = req.into_parts();
    let bytes = body
        .collect()
        .await
        .map(|collected| collected.to_bytes())
        .map_err(|e| ApiError::BadRequest(format!("could not read request body: {e}")))?;
    Ok((parts, bytes))
}

/// Decode JSON bytes into `T`.
pub fn parse_json_body<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(bytes)
        .map_err(|e| ApiError::BadRequest(format!("invalid JSON body: {e}")))
}

/// Extract the goal id from a path like `/api/goals/<id>/entries` or
/// `/api/goals/<id>/complete`. The id is the segment after `goals`.
pub fn goal_id_from_path(path: &str) -> Option<String> {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    // ["api", "goals", "<id>", ...]
    if segments.len() >= 3 && segments[0] == "api" && segments[1] == "goals" {
        Some(segments[2].to_string())
    } else {
        None
    }
}

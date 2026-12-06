//! Model router for Mews2.
//!
//! One specialist model per capability (MASTER.xml `model_roster`, decision
//! d12, locked Dec 5, 2026 by Freddy). This crate is the single place that
//! decides which client handles a job:
//!
//! | Task | Client | Model |
//! | ---- | ------ | ----- |
//! | `Chat` | `mews2_client` | Nemotron 3.5 Lightning |
//! | `Code` | `mews2_coding` | Poolside Laguna XS 2.1 |
//! | `Vision` | `mews2_vision` | Nemotron 3.5 Super VL |
//! | `Embed` | `mews2_embed` | Nemotron 3.5 Embed 8B |
//!
//! Two slots are deliberately NOT wired: `Video` generation happens frame
//! by frame (generate image frames and stitch them together, Freddy's
//! word Dec 5, 2026), not as one text-to-video call, and `HeavyReasoning`
//! (Nemotron 3 Ultra) is a Phase 2 opt-in only. Both return a clear
//! [`RouterError::NotImplemented`] instead of silently falling back to
//! another model.
//!
//! Every dispatch goes through [`Router::prepare`] first, in this order:
//!
//! 1. Stop token — a cancelled turn never wastes limiter budget.
//! 2. Route — unimplemented work never wastes limiter budget either.
//! 3. Limiter — claim the turn's budget from the shared 40 RPM limiter.
//!
//! Only then is the request sent. A dispatch already sent is not recalled;
//! the stop token prevents the *next* dispatch, per MASTER.xml
//! `stop_token_design`. The router itself never holds a key value in a
//! file: the key comes from the `NVIDIA_API_KEY` environment variable only.

use std::pin::Pin;
use std::sync::Arc;

use mews2_limiter::{AcquireOutcome, BudgetKind, RateLimiter};
use mews2_stop::{StopToken, Stopped};

/// Environment variable the API key is read from. Never hardcode a key.
pub const API_KEY_ENV: &str = "NVIDIA_API_KEY";

/// A unit of streaming text from a chat client.
pub type TextStream = Pin<
    Box<dyn futures_util::Stream<Item = Result<mews2_client::StreamEvent, mews2_client::ClientError>> + Send>,
>;

/// A unit of streaming text from the coding client.
pub type CodeStream = Pin<
    Box<dyn futures_util::Stream<Item = Result<mews2_coding::StreamEvent, mews2_coding::ClientError>> + Send>,
>;

/// A unit of streaming text from the vision client.
pub type VisionStream = Pin<
    Box<dyn futures_util::Stream<Item = Result<mews2_vision::StreamEvent, mews2_vision::ClientError>> + Send>,
>;

/// The job to route. The first four variants are wired; the last two are
/// explicit unimplemented variants, not silent fallbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    /// Chat, reasoning, general agent work.
    Chat,
    /// Code: writing, editing, reviewing, explaining code.
    Code,
    /// Image and video understanding: read media into text.
    Vision,
    /// Memory search: turn text into searchable vectors.
    Embed,
    /// Video generation. Frame by frame: generate image frames and stitch
    /// them together. No single text-to-video call.
    Video,
    /// Heavy reasoning (Nemotron 3 Ultra). Phase 2 opt-in only.
    HeavyReasoning,
}

/// Which specialist client handles a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `mews2_client`, Nemotron 3.5 Lightning.
    Text,
    /// `mews2_coding`, Poolside Laguna XS 2.1.
    Coding,
    /// `mews2_vision`, Nemotron 3.5 Super VL.
    Vision,
    /// `mews2_embed`, Nemotron 3.5 Embed 8B.
    Embed,
}

impl Route {
    /// The model id the routed client calls.
    pub fn model_id(&self) -> &'static str {
        match self {
            Route::Text => mews2_client::MODEL_LIGHTNING,
            Route::Coding => mews2_coding::MODEL_LAGUNA,
            Route::Vision => mews2_vision::MODEL_SUPER_VL,
            Route::Embed => mews2_embed::MODEL_EMBED,
        }
    }

    /// The crate that implements this route, for logs and diagnostics.
    pub fn client_crate(&self) -> &'static str {
        match self {
            Route::Text => "mews2_client",
            Route::Coding => "mews2_coding",
            Route::Vision => "mews2_vision",
            Route::Embed => "mews2_embed",
        }
    }
}

/// Errors from routing and dispatch.
#[derive(Debug, thiserror::Error)]
pub enum RouterError {
    /// The stop token fired. Nothing was dispatched and no limiter slot
    /// was claimed. The caller must record the work as cancelled, never
    /// as completed.
    #[error("dispatch cancelled: {0}")]
    Cancelled(#[from] Stopped),
    /// The shared 40 RPM limiter did not grant a slot. The request was
    /// queued or the limiter is degraded, never silently dropped. Tell
    /// the user plainly when the next window opens.
    #[error("rate limit hit: {0}")]
    RateLimited(String),
    /// The task has no wired client. This is a clean refusal, never a
    /// silent fallback to a different model.
    #[error("not implemented: {0}")]
    NotImplemented(&'static str),
    /// `NVIDIA_API_KEY` is not set or is empty.
    #[error("NVIDIA_API_KEY is not set or is empty")]
    MissingApiKey,
    /// The text client failed.
    #[error("text client error: {0}")]
    Text(#[from] mews2_client::ClientError),
    /// The coding client failed.
    #[error("coding client error: {0}")]
    Coding(#[from] mews2_coding::ClientError),
    /// The vision client failed.
    #[error("vision client error: {0}")]
    Vision(#[from] mews2_vision::ClientError),
    /// The embedding client failed.
    #[error("embedding client error: {0}")]
    Embed(#[from] mews2_embed::EmbedError),
}

/// Pure routing: which specialist client handles this task.
///
/// No limiter slot is claimed and no stop token is read here; use
/// [`Router::prepare`] for the gated path. Unimplemented tasks return
/// [`RouterError::NotImplemented`].
pub fn route(task: &Task) -> Result<Route, RouterError> {
    match task {
        Task::Chat => Ok(Route::Text),
        Task::Code => Ok(Route::Coding),
        Task::Vision => Ok(Route::Vision),
        Task::Embed => Ok(Route::Embed),
        Task::Video => Err(RouterError::NotImplemented(
            "video generation is frame by frame: generate image frames and \
             stitch them together, not one text-to-video call; the frame \
             client is not built yet",
        )),
        Task::HeavyReasoning => Err(RouterError::NotImplemented(
            "heavy reasoning (Nemotron 3 Ultra) is a Phase 2 opt-in only, never \
             the default",
        )),
    }
}

/// The router: the four wired specialist clients plus the shared limiter.
///
/// Holds the API key in memory only (one copy per client, as the clients
/// do). Build with [`Router::from_env`] in production so the key is never
/// passed through application code.
#[derive(Debug)]
pub struct Router {
    text: mews2_client::NemotronClient,
    code: mews2_coding::LagunaClient,
    vision: mews2_vision::VisionClient,
    embed: mews2_embed::EmbedClient,
    limiter: Arc<RateLimiter>,
}

impl Router {
    /// Build a router from an explicit key. Prefer [`Router::from_env`].
    pub fn new(key: impl Into<String>, limiter: Arc<RateLimiter>) -> Result<Self, RouterError> {
        let key = key.into();
        if key.trim().is_empty() {
            return Err(RouterError::MissingApiKey);
        }
        Ok(Self {
            text: mews2_client::NemotronClient::new(key.clone())?,
            code: mews2_coding::LagunaClient::new(key.clone())?,
            vision: mews2_vision::VisionClient::new(key.clone())?,
            embed: mews2_embed::EmbedClient::new(key)?,
            limiter,
        })
    }

    /// Build a router from the `NVIDIA_API_KEY` environment variable.
    pub fn from_env(limiter: Arc<RateLimiter>) -> Result<Self, RouterError> {
        match std::env::var(API_KEY_ENV) {
            Ok(key) => Self::new(key, limiter),
            Err(_) => Err(RouterError::MissingApiKey),
        }
    }

    /// The shared 40 RPM limiter this router claims slots from.
    pub fn limiter(&self) -> &Arc<RateLimiter> {
        &self.limiter
    }

    /// Pre-dispatch gate, in order:
    ///
    /// 1. Stop token — a cancelled turn returns [`RouterError::Cancelled`]
    ///    and claims no limiter slot.
    /// 2. Route — an unimplemented task returns
    ///    [`RouterError::NotImplemented`] and claims no limiter slot.
    /// 3. Limiter — claim the turn's budget; a queued or degraded
    ///    outcome returns [`RouterError::RateLimited`].
    ///
    /// Only after all three pass may the caller dispatch.
    pub fn prepare(
        &self,
        task: &Task,
        budget: BudgetKind,
        token: &StopToken,
    ) -> Result<Route, RouterError> {
        token.check()?;
        let routed = route(task)?;
        let outcome = self.limiter.acquire_budget(budget);
        if !outcome.is_granted() {
            let detail = match outcome {
                AcquireOutcome::Granted => unreachable!("is_granted was false"),
                AcquireOutcome::Queued { position, wait } => {
                    format!("queued at position {position} (next window in {wait:?})")
                }
                AcquireOutcome::Degraded { reason, retry_after } => {
                    format!("degraded: {reason} (retry after {retry_after:?})")
                }
            };
            return Err(RouterError::RateLimited(detail));
        }
        Ok(routed)
    }

    /// Dispatch a chat/reasoning turn to Nemotron 3.5 Lightning.
    ///
    /// Gated by [`Router::prepare`]: cancelled returns
    /// [`RouterError::Cancelled`] without dispatching and without
    /// claiming a limiter slot.
    pub async fn dispatch_chat(
        &self,
        request: mews2_client::ChatRequest,
        budget: BudgetKind,
        token: &StopToken,
    ) -> Result<TextStream, RouterError> {
        self.prepare(&Task::Chat, budget, token)?;
        Ok(self.text.chat_completion_stream(request).await?)
    }

    /// Dispatch a coding turn to Poolside Laguna XS 2.1.
    pub async fn dispatch_code(
        &self,
        request: mews2_coding::ChatRequest,
        budget: BudgetKind,
        token: &StopToken,
    ) -> Result<CodeStream, RouterError> {
        self.prepare(&Task::Code, budget, token)?;
        Ok(self.code.chat_completion_stream(request).await?)
    }

    /// Dispatch an image/video understanding turn to Nemotron 3.5 Super VL.
    pub async fn dispatch_vision(
        &self,
        request: mews2_vision::ChatRequest,
        budget: BudgetKind,
        token: &StopToken,
    ) -> Result<VisionStream, RouterError> {
        self.prepare(&Task::Vision, budget, token)?;
        Ok(self.vision.chat_completion_stream(request).await?)
    }

    /// Dispatch a memory-search embedding to Nemotron 3.5 Embed 8B.
    pub async fn dispatch_embed(
        &self,
        texts: Vec<String>,
        budget: BudgetKind,
        token: &StopToken,
    ) -> Result<Vec<Vec<f32>>, RouterError> {
        self.prepare(&Task::Embed, budget, token)?;
        Ok(self.embed.embed(texts).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mews2_stop::WorkKind;

    fn test_router() -> Router {
        Router::new("test-key-never-sent", Arc::new(RateLimiter::new(40)))
            .expect("test key is non-empty")
    }

    fn fresh_token() -> StopToken {
        StopToken::new("test-turn-1", WorkKind::ChatTurn)
    }

    fn cancelled_token() -> StopToken {
        let token = fresh_token();
        token.cancel("test");
        token
    }

    fn saturate(limiter: &RateLimiter) {
        let outcome = limiter.acquire_many(40);
        assert!(outcome.is_granted(), "saturating acquire must grant");
        assert_eq!(limiter.used(), 40);
    }

    /// `RouterError` is not `PartialEq`, so routing is asserted by
    /// matching instead of `assert_eq!` on the whole `Result`.
    fn expect_route(task: Task, expected: Route) {
        match route(&task) {
            Ok(routed) => assert_eq!(routed, expected),
            Err(e) => panic!("route({task:?}) failed: {e}"),
        }
    }

    /// `unwrap_err` needs `Debug` on the `Ok` type, which the boxed
    /// streams do not implement, so dispatch errors are extracted by
    /// matching instead.
    fn expect_err<T>(result: Result<T, RouterError>) -> RouterError {
        match result {
            Ok(_) => panic!("expected an error, dispatch succeeded"),
            Err(e) => e,
        }
    }

    #[test]
    fn routing_table_is_correct() {
        expect_route(Task::Chat, Route::Text);
        expect_route(Task::Code, Route::Coding);
        expect_route(Task::Vision, Route::Vision);
        expect_route(Task::Embed, Route::Embed);
    }

    #[test]
    fn routes_carry_the_right_model_ids() {
        assert_eq!(Route::Text.model_id(), "nvidia/nemotron-3.5-lightning-30b-a3b");
        assert_eq!(Route::Coding.model_id(), "poolside/laguna-xs-2.1");
        assert_eq!(
            Route::Vision.model_id(),
            "nvidia/nemotron-3.5-super-vl-120b-a12b"
        );
        assert_eq!(Route::Embed.model_id(), "nvidia/nemotron-3.5-embed-8b");
        assert_eq!(Route::Text.client_crate(), "mews2_client");
        assert_eq!(Route::Coding.client_crate(), "mews2_coding");
        assert_eq!(Route::Vision.client_crate(), "mews2_vision");
        assert_eq!(Route::Embed.client_crate(), "mews2_embed");
    }

    #[test]
    fn unimplemented_variants_error_cleanly() {
        let video = route(&Task::Video).unwrap_err();
        assert!(matches!(video, RouterError::NotImplemented(_)));
        assert!(video.to_string().contains("frame by frame"));
        let ultra = route(&Task::HeavyReasoning).unwrap_err();
        assert!(matches!(ultra, RouterError::NotImplemented(_)));
        assert!(ultra.to_string().contains("Ultra"));
    }

    #[test]
    fn prepare_grants_and_claims_the_turn_budget() {
        let router = test_router();
        let token = fresh_token();
        let routed = router
            .prepare(&Task::Chat, BudgetKind::ChatAnswer, &token)
            .expect("fresh token and empty limiter must grant");
        assert_eq!(routed, Route::Text);
        // ChatAnswer reserves 3 requests.
        assert_eq!(router.limiter().used(), 3);
    }

    #[tokio::test]
    async fn cancelled_token_returns_without_dispatch_and_without_claiming_a_slot() {
        let router = test_router();
        let token = cancelled_token();
        let request = mews2_client::ChatRequest::new(vec![mews2_client::Message::user("hi")]);
        let err = expect_err(
            router
                .dispatch_chat(request, BudgetKind::ChatAnswer, &token)
                .await,
        );
        assert!(matches!(err, RouterError::Cancelled(_)));
        assert!(err.to_string().contains("cancelled"));
        // The stop is checked first: no limiter slot was claimed.
        assert_eq!(router.limiter().used(), 0);
    }

    #[tokio::test]
    async fn cancelled_beats_a_saturated_limiter() {
        let router = test_router();
        saturate(router.limiter());
        let token = cancelled_token();
        let request = mews2_client::ChatRequest::new(vec![mews2_client::Message::user("hi")]);
        let err = expect_err(
            router
                .dispatch_chat(request, BudgetKind::ChatAnswer, &token)
                .await,
        );
        // Stop is checked before the limiter: cancelled, not rate limited.
        assert!(matches!(err, RouterError::Cancelled(_)));
    }

    #[tokio::test]
    async fn saturated_limiter_returns_rate_limited_without_dispatch() {
        let router = test_router();
        saturate(router.limiter());
        let token = fresh_token();
        let request = mews2_client::ChatRequest::new(vec![mews2_client::Message::user("hi")]);
        let err = expect_err(
            router
                .dispatch_chat(request, BudgetKind::ChatAnswer, &token)
                .await,
        );
        assert!(matches!(err, RouterError::RateLimited(_)));
    }

    #[tokio::test]
    async fn cancelled_code_vision_and_embed_dispatches_also_refuse() {
        let router = test_router();
        let token = cancelled_token();

        let code_req =
            mews2_coding::ChatRequest::new(vec![mews2_coding::Message::user("fn main() {}")]);
        assert!(matches!(
            expect_err(
                router
                    .dispatch_code(code_req, BudgetKind::ChatAnswer, &token)
                    .await
            ),
            RouterError::Cancelled(_)
        ));

        let vision_req = mews2_vision::ChatRequest::new(vec![mews2_vision::Message::user(
            "describe this",
        )]);
        assert!(matches!(
            expect_err(
                router
                    .dispatch_vision(vision_req, BudgetKind::ChatAnswer, &token)
                    .await
            ),
            RouterError::Cancelled(_)
        ));

        assert!(matches!(
            expect_err(
                router
                    .dispatch_embed(vec!["hello".to_string()], BudgetKind::ChatAnswer, &token)
                    .await
            ),
            RouterError::Cancelled(_)
        ));

        // None of the refused dispatches claimed a slot.
        assert_eq!(router.limiter().used(), 0);
    }

    #[test]
    fn unimplemented_prepare_claims_no_limiter_slot() {
        let router = test_router();
        let token = fresh_token();
        let video = router
            .prepare(&Task::Video, BudgetKind::ChatAnswer, &token)
            .unwrap_err();
        assert!(matches!(video, RouterError::NotImplemented(_)));
        let ultra = router
            .prepare(&Task::HeavyReasoning, BudgetKind::ChatAnswer, &token)
            .unwrap_err();
        assert!(matches!(ultra, RouterError::NotImplemented(_)));
        assert_eq!(router.limiter().used(), 0);
    }

    #[test]
    fn router_rejects_an_empty_key() {
        let limiter = Arc::new(RateLimiter::new(40));
        assert!(matches!(
            Router::new("   ", limiter),
            Err(RouterError::MissingApiKey)
        ));
    }

    #[test]
    fn from_env_without_a_key_reports_missing() {
        // No other test in this crate reads the env var, so removing it
        // here is safe.
        std::env::remove_var(API_KEY_ENV);
        let limiter = Arc::new(RateLimiter::new(40));
        assert!(matches!(
            Router::from_env(limiter),
            Err(RouterError::MissingApiKey)
        ));
    }
}

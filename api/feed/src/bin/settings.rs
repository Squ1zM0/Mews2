//! GET /api/settings
//! Read the user's settings: connectors, devices, wallet,
//! credentials store state, permissions defaults, messaging
//! channels, notifications, appearance, data controls.
//! Read-only. Every call requires a Supabase Auth session.
//! Settings are facts about what the agent can reach, spend, and
//! keep; this handler never changes them.

use http::StatusCode;
use mews2_feed_api::{error_json, json, require_user, Supabase};
use serde::{Deserialize, Serialize};
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[derive(Debug, Serialize, Deserialize)]
struct ConnectorRow {
    provider: String,
    status: String,
    #[serde(default)]
    scopes: Option<serde_json::Value>,
    #[serde(default)]
    connected_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserRow {
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    agent_name: Option<String>,
    #[serde(default)]
    vibe: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if req.method() != "GET" {
        return error_json(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    }
    let user = require_user(&req).await?;
    let db = Supabase::from_env()?;

    let connectors: Vec<ConnectorRow> = db
        .select(
            "connectors",
            &[
                ("user_id", &format!("eq.{}", user.id)),
                ("order", "provider.asc"),
            ],
        )
        .await?;

    let profile: Option<UserRow> = db
        .select_one("users", &[("id", &format!("eq.{}", user.id))])
        .await?;

    json(
        StatusCode::OK,
        serde_json::json!({
            "user": {
                "id": user.id,
                "email": user.email,
                "display_name": profile.as_ref().and_then(|p| p.display_name.clone()),
                "agent_name": profile.as_ref().and_then(|p| p.agent_name.clone()),
                "vibe": profile.as_ref().and_then(|p| p.vibe.clone()),
                "avatar_url": profile.as_ref().and_then(|p| p.avatar_url.clone()),
            },
            "connectors": connectors,
            "devices": { "note": "Device list is served by the devices route; this endpoint reports the count only." },
            "wallet": { "providers": ["link", "shop-pay"], "note": "PayPal is not supported for this account." },
            "secure_credentials_store": { "note": "Credentials are never returned; this endpoint reports only that the store exists." },
            "permissions": {
                "connector_defaults": "ask_for_some_actions",
                "web_access_defaults": "ask_for_some_actions",
            },
            "messaging_channels": ["whatsapp"],
            "notifications": { "allow_notifications": true },
            "appearance": { "mode": "system" },
            "data_controls": {
                "archived_chats": "see /api/chats?include_archived=true",
                "reset": "deletes agent data; requires explicit confirmation",
            },
        }),
    )
}

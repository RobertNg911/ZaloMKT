use tauri::State;
use sqlx::SqlitePool;
use crate::auth::SessionManager;
use crate::webhook;

/// Start the webhook server (called on app launch, exposed for manual restart)
#[tauri::command]
pub async fn start_webhook_server(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
) -> Result<(), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    // Start in background thread
    webhook::server::start_webhook_server(pool.inner().clone());
    Ok(())
}

/// Get paginated webhook events for audit
#[tauri::command]
pub async fn get_webhook_events(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    limit: Option<i64>,
) -> Result<Vec<webhook::models::WebhookEventRow>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    let limit = limit.unwrap_or(50);

    let events: Vec<webhook::models::WebhookEventRow> = sqlx::query_as(
        "SELECT id, event_name, msg_id, received_at, processed
         FROM webhook_events
         ORDER BY id DESC
         LIMIT ?"
    )
    .bind(limit)
    .fetch_all(pool.inner())
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    Ok(events)
}

/// Get per-message delivery status for a campaign
#[tauri::command]
pub async fn get_campaign_messages(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    campaign_id: i64,
) -> Result<Vec<webhook::models::MessageInfo>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    crate::campaigns::handler::get_campaign_messages(pool.inner(), campaign_id).await
}

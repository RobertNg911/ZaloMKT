use serde::Deserialize;

/// Represents a received Zalo webhook event payload
/// Zalo sends various event types; we parse only fields we need
#[derive(Debug, Deserialize)]
pub struct WebhookPayload {
    pub event_name: String,
    pub msg_id: Option<String>,
    pub sender_id: Option<String>,
    pub recipient_id: Option<String>,
    pub timestamp: Option<i64>,
    pub app_id: Option<i64>,
    #[serde(default)]
    pub message: Option<serde_json::Value>,
    #[serde(flatten)]
    pub extra: serde_json::Value, // capture any unknown fields
}

/// Result of processing a webhook event
#[derive(Debug)]
pub struct EventProcessResult {
    pub event_id: i64,
    pub processed: bool,
    pub delivery_updated: bool,
}

/// Return type for get_webhook_events command (for audit/debug)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct WebhookEventRow {
    pub id: i64,
    pub event_name: String,
    pub msg_id: Option<String>,
    pub received_at: String,
    pub processed: i64,
}

/// Per-message detail returned by get_campaign_messages
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct MessageInfo {
    pub id: String,
    pub phone: String,
    pub status: String,
    pub error_message: Option<String>,
    pub sent_at: Option<String>,
    pub delivered_at: Option<String>,
}

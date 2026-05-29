use sqlx::SqlitePool;
use crate::webhook::models::{WebhookPayload, EventProcessResult};

/// Process a received webhook event with idempotency.
/// 1. Parse the JSON body
/// 2. INSERT OR IGNORE into webhook_events (unique on event_name + msg_id)
/// 3. If new event AND delivery-related: update messages + campaigns tables
/// 4. Return EventProcessResult
pub async fn process_webhook_event(
    pool: &SqlitePool,
    body: &str,
) -> Result<EventProcessResult, String> {
    // Parse event payload
    let payload: WebhookPayload = serde_json::from_str(body)
        .map_err(|e| format!("Failed to parse webhook payload: {}", e))?;

    let event_name = &payload.event_name;
    let msg_id = payload.msg_id.as_deref();

    // Insert with idempotency (unique constraint on event_name + msg_id)
    let insert_result = sqlx::query(
        "INSERT OR IGNORE INTO webhook_events (event_name, payload, msg_id, received_at, processed)
         VALUES (?, ?, ?, datetime('now'), 0)"
    )
    .bind(event_name)
    .bind(body)
    .bind(msg_id)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to insert webhook event: {}", e))?;

    let event_id = insert_result.last_insert_rowid();
    let rows_affected = insert_result.rows_affected();

    // If rows_affected == 0, this was a duplicate — skip processing
    if rows_affected == 0 {
        log::info!("Duplicate webhook event skipped: {} msg_id={:?}", event_name, msg_id);
        return Ok(EventProcessResult {
            event_id: 0,
            processed: false,
            delivery_updated: false,
        });
    }

    let mut delivery_updated = false;

    // Process delivery-related events
    // Zalo delivery events: user_received_message, user_seen_message
    if event_name == "user_received_message" || event_name == "user_seen_message" {
        if let Some(msg_id_val) = msg_id {
            // Update messages table status to 'delivered'
            let update_result = sqlx::query(
                "UPDATE messages SET status = 'delivered', delivered_at = datetime('now'), updated_at = datetime('now')
                 WHERE msg_id = ? AND status != 'delivered'"
            )
            .bind(msg_id_val)
            .execute(pool)
            .await
            .map_err(|e| format!("Failed to update message status: {}", e))?;

            if update_result.rows_affected() > 0 {
                // Find the campaign_id for this message to update delivered_count
                let campaign_row: Option<(i64,)> = sqlx::query_as(
                    "SELECT campaign_id FROM messages WHERE msg_id = ?"
                )
                .bind(msg_id_val)
                .fetch_optional(pool)
                .await
                .map_err(|e| format!("Failed to find campaign for message: {}", e))?;

                if let Some((campaign_id,)) = campaign_row {
                    // Increment campaign delivered_count atomically
                    sqlx::query(
                        "UPDATE campaigns SET delivered_count = delivered_count + 1, updated_at = datetime('now')
                         WHERE id = ?"
                    )
                    .bind(campaign_id)
                    .execute(pool)
                    .await
                    .map_err(|e| format!("Failed to update campaign delivered_count: {}", e))?;

                    log::info!("Delivery confirmed: msg_id={}, campaign_id={}", msg_id_val, campaign_id);
                    delivery_updated = true;
                }
            }
        }
    }

    // Mark event as processed
    sqlx::query(
        "UPDATE webhook_events SET processed = 1 WHERE id = ?"
    )
    .bind(event_id)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to mark event processed: {}", e))?;

    Ok(EventProcessResult {
        event_id,
        processed: true,
        delivery_updated,
    })
}

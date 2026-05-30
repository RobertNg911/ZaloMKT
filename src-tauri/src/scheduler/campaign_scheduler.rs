use std::sync::Arc;
use tokio::time::{interval, Duration};
use log::{info, error, warn};
use sqlx::SqlitePool;
use crate::zalo::oauth::OAuthManager;

/// Start the campaign scheduling background task.
/// Runs on the tokio runtime. Checks every 60 seconds for due scheduled campaigns.
pub fn start_campaign_scheduler(pool: SqlitePool, oauth_manager: Arc<OAuthManager>) {
    tokio::spawn(async move {
        let mut timer = interval(Duration::from_secs(60));
        // Also run immediately on startup
        check_due_campaigns(&pool, &oauth_manager).await;

        loop {
            timer.tick().await;
            check_due_campaigns(&pool, &oauth_manager).await;
        }
    });
}

/// Query for campaigns where scheduled_at is in the past and status is 'draft',
/// then trigger the send for each one.
async fn check_due_campaigns(pool: &SqlitePool, oauth_manager: &Arc<OAuthManager>) {
    let due: Vec<(i64, String)> = match sqlx::query_as(
        "SELECT id, name FROM campaigns WHERE scheduled_at IS NOT NULL AND scheduled_at <= datetime('now') AND status = 'draft' ORDER BY scheduled_at"
    )
    .fetch_all(pool)
    .await
    {
        Ok(rows) => rows,
        Err(e) => {
            error!("Campaign scheduler query failed: {}", e);
            return;
        }
    };

    for (campaign_id, name) in &due {
        info!("Campaign scheduler triggering send for campaign {}: '{}'", campaign_id, name);

        // Log to scheduler_log
        if let Err(e) = crate::db::log_scheduler_event_with_pool(
            pool,
            "campaign_scheduled_trigger",
            &format!("Triggering send for campaign {}: {}", campaign_id, name)
        ).await {
            warn!("Failed to log scheduler event: {}", e);
        }

        // Use the internal start function
        match crate::campaigns::handler::start_campaign_send_internal(
            pool,
            oauth_manager.clone(),
            *campaign_id,
        ).await {
            Ok(_) => info!("Campaign scheduler successfully triggered campaign {}", campaign_id),
            Err(e) => {
                error!("Campaign scheduler failed to trigger campaign {}: {}", campaign_id, e);
                let _ = crate::db::log_scheduler_event_with_pool(
                    pool,
                    "campaign_scheduled_failed",
                    &format!("Trigger failed for campaign {}: {}", campaign_id, e)
                ).await;
            }
        }
    }

    if due.is_empty() {
        log::debug!("Campaign scheduler: no due campaigns found");
    } else {
        info!("Campaign scheduler: triggered {} campaign(s)", due.len());
    }
}

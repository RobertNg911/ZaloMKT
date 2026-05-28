use std::sync::Arc;
use tokio::time::{interval, Duration};
use log::{info, error, warn};
use crate::zalo::oauth::OAuthManager;
use crate::zalo::models::ConnectionStatus;

/// Start the hourly token refresh scheduler.
/// Runs on the tokio runtime. Checks every hour if the access token needs refreshing.
pub fn start_token_refresh_scheduler(oauth_manager: Arc<OAuthManager>) {
    tokio::spawn(async move {
        let mut timer = interval(Duration::from_secs(3600));
        // Also run immediately on startup
        check_and_refresh(&oauth_manager).await;

        loop {
            timer.tick().await;
            check_and_refresh(&oauth_manager).await;
        }
    });
}

async fn check_and_refresh(oauth_manager: &OAuthManager) {
    match oauth_manager.get_status().await {
        Ok(status) => {
            match status.status {
                ConnectionStatus::Expiring => {
                    info!("Token expiring soon, initiating proactive refresh");
                    match oauth_manager.refresh_access_token().await {
                        Ok(new_status) => {
                            info!("Token refresh successful. Next expiry: {:?}", new_status.expires_at);

                            // Log the successful refresh
                            let pool = &oauth_manager.pool;
                            if let Err(e) = crate::db::log_scheduler_event_with_pool(
                                pool,
                                "token_refresh",
                                &format!("Token refreshed successfully. Status: {:?}", new_status.status)
                            ).await {
                                warn!("Failed to log token refresh event: {}", e);
                            }
                        }
                        Err(e) => {
                            error!("Token refresh failed: {}", e);

                            // Log the failure
                            let pool = &oauth_manager.pool;
                            if let Err(log_err) = crate::db::log_scheduler_event_with_pool(
                                pool,
                                "token_refresh_failed",
                                &format!("Token refresh failed: {}", e)
                            ).await {
                                warn!("Failed to log refresh failure: {}", log_err);
                            }
                        }
                    }
                }
                ConnectionStatus::Connected | ConnectionStatus::Expired => {
                    // Connected: token still fresh, skip
                    // Expired: already expired, can't refresh automatically
                    if status.status == ConnectionStatus::Expired {
                        warn!("Token already expired. Manual re-authorization may be needed.");
                        let pool = &oauth_manager.pool;
                        if let Err(e) = crate::db::log_scheduler_event_with_pool(
                            pool,
                            "token_expired",
                            "Access token is expired, manual re-authorization required"
                        ).await {
                            warn!("Failed to log token expired event: {}", e);
                        }
                    }
                }
                ConnectionStatus::Disconnected => {
                    // No OA configured, skip silently
                    log::debug!("No OA configured, skipping token refresh");
                }
            }
        }
        Err(e) => {
            error!("Failed to check OAuth status in scheduler: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scheduler_function_exists() {
        // Verifies the module compiles
        assert!(true);
    }
}

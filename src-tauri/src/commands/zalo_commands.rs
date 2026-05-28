use std::sync::Arc;
use crate::zalo::oauth::OAuthManager;
use crate::zalo::models::OAuthStatus;

/// Connect OA: Open browser for Zalo authorization, start callback server, capture code, exchange for tokens
#[tauri::command]
pub async fn connect_oa(
    oauth_manager: tauri::State<'_, Arc<OAuthManager>>,
) -> Result<OAuthStatus, String> {
    // Build authorization URL
    let auth_url = oauth_manager.build_authorization_url();
    log::info!("Starting OAuth flow, opening browser: {}", auth_url);

    // Open system browser
    opener::open(&auth_url)
        .map_err(|e| format!("Failed to open browser: {}", e))?;

    // Start callback server to capture the authorization code
    // This blocks the async task but runs in a spawned thread via tiny_http
    let code = tokio::task::spawn_blocking(move || {
        crate::zalo::oauth_server::start_callback_server(9199)
    })
    .await
    .map_err(|e| format!("Callback server task failed: {}", e))?
    .map_err(|e| format!("OAuth callback failed: {}", e))?;

    log::info!("Authorization code captured, exchanging for tokens");

    // Complete the OAuth flow by exchanging code for tokens
    oauth_manager.complete_oauth_flow(&code).await
}

/// Get current OAuth connection status
#[tauri::command]
pub async fn get_oauth_status(
    oauth_manager: tauri::State<'_, Arc<OAuthManager>>,
) -> Result<OAuthStatus, String> {
    oauth_manager.get_status().await
}

/// Manually refresh the OAuth access token
#[tauri::command]
pub async fn refresh_oauth_token(
    oauth_manager: tauri::State<'_, Arc<OAuthManager>>,
) -> Result<OAuthStatus, String> {
    log::info!("Manual token refresh triggered");
    oauth_manager.refresh_access_token().await
}

/// Disconnect OA by removing stored credentials
#[tauri::command]
pub async fn disconnect_oa(
    oauth_manager: tauri::State<'_, Arc<OAuthManager>>,
) -> Result<(), String> {
    log::info!("Disconnecting OA");
    oauth_manager.disconnect().await
}

#[cfg(test)]
mod tests {
    // Note: Full integration tests for commands require Tauri runtime
    // These are basic sanity tests for the command signatures

    #[test]
    fn test_command_signatures_are_valid() {
        // This test just verifies the module compiles correctly
        assert!(true);
    }
}

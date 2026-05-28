---
phase: 01-foundation
plan: 02
type: execute
wave: 2
depends_on:
  - 01-foundation-01
files_modified:
  - src-tauri/Cargo.toml
  - src-tauri/src/lib.rs
  - src-tauri/src/zalo/mod.rs
  - src-tauri/src/zalo/oauth.rs
  - src-tauri/src/zalo/oauth_server.rs
  - src-tauri/src/zalo/models.rs
  - src-tauri/src/zalo/api_client.rs
  - src-tauri/src/commands/zalo_commands.rs
  - src-tauri/src/scheduler/mod.rs
  - src-tauri/src/scheduler/token_refresh.rs
  - src-tauri/tray/mod.rs
  - src-tauri/tauri.conf.json
  - src/pages/Settings.tsx
  - src/pages/Dashboard.tsx
  - src/components/Layout.tsx
  - src/components/OAuthStatus.tsx
  - src/lib/zalo.ts
  - src/types/zalo.ts
  - src/App.tsx
autonomous: true
requirements:
  - AUTH-02
  - AUTH-03
  - AUTH-04
  - AUTH-05
  - SYS-01
  - SYS-02
user_setup:
  - service: Zalo Developer App
    why: "Need Zalo App ID and Secret Key for OAuth flow"
    env_vars:
      - name: ZALO_APP_ID
        source: "Zalo Developer Console -> My Apps -> App Info"
      - name: ZALO_SECRET_KEY
        source: "Zalo Developer Console -> My Apps -> App Info"
    dashboard_config:
      - task: "Register OAuth redirect URI"
        location: "Zalo Developer Console -> My Apps -> OAuth -> Redirect URIs"
        value: "http://localhost:9199/callback"
      - task: "Enable webhook (for future phases) — requires HTTPS URL, skip for Phase 1"
must_haves:
  truths:
    - "User can initiate Zalo OA OAuth connection from the app"
    - "App opens browser for Zalo authorization, then captures the callback"
    - "OA access token and refresh token are stored encrypted (OS-level keychain)"
    - "User can see OA connection status: connected (with expiry date) / disconnected"
    - "User can manually refresh an expired access token"
    - "App minimizes to system tray when window is closed"
    - "System tray icon shows app is running, right-click menu has Show/Quit"
    - "Background cron job checks token expiry every hour and auto-refreshes if needed"
  artifacts:
    - path: "src-tauri/src/zalo/oauth.rs"
      provides: "OAuth authorization code flow, token exchange, refresh logic"
      exports: ["start_oauth_flow", "handle_callback", "refresh_access_token", "get_connection_status"]
      min_lines: 120
    - path: "src-tauri/src/zalo/oauth_server.rs"
      provides: "Embedded HTTP server on localhost:9199 for OAuth callback handling"
      min_lines: 60
    - path: "src-tauri/src/zalo/api_client.rs"
      provides: "Zalo API HTTP client with token injection, rate limiting skeleton"
      exports: ["ZaloApiClient", "get_oa_info"]
      min_lines: 80
    - path: "src-tauri/tray/mod.rs"
      provides: "System tray icon, menu, minimize-to-tray behavior"
      exports: ["setup_system_tray", "handle_tray_event"]
      min_lines: 50
    - path: "src-tauri/src/scheduler/token_refresh.rs"
      provides: "Hourly cron check for token expiry, proactive refresh"
      exports: ["start_token_refresh_scheduler"]
      min_lines: 50
    - path: "src/components/OAuthStatus.tsx"
      provides: "Connection status badge (connected/expired/disconnected), refresh button, connect/disconnect UI"
      min_lines: 60
    - path: "src/pages/Settings.tsx"
      provides: "Settings page with OA connection section, token management"
      min_lines: 80
  key_links:
    - from: "src-tauri/src/zalo/oauth.rs"
      to: "https://oauth.zaloapp.com/v4/oa/access_token"
      via: "POST request with authorization_code or refresh_token grant"
      pattern: "oauth\\.zaloapp\\.com"
    - from: "src-tauri/src/zalo/oauth_server.rs"
      to: "src-tauri/src/zalo/oauth.rs"
      via: "HTTP redirect captures authorization code, calls handle_callback"
      pattern: "handle_callback"
    - from: "src-tauri/src/zalo/oauth.rs"
      to: "src-tauri/src/db/mod.rs"
      via: "Read/write encrypted tokens in oa_credentials table"
      pattern: "oa_credentials"
    - from: "src-tauri/src/scheduler/token_refresh.rs"
      to: "src-tauri/src/zalo/oauth.rs"
      via: "Calls refresh_access_token if token expires within 30 minutes"
      pattern: "refresh_access_token"
    - from: "src/components/OAuthStatus.tsx"
      to: "src-tauri/src/commands/zalo_commands.rs"
      via: "invoke('get_oauth_status'), invoke('connect_oa'), invoke('disconnect_oa')"
      pattern: "invoke\\(.*oa"
---

<objective>
Implement Zalo OA OAuth authorization code flow with encrypted token storage, connection status display, manual refresh, system tray integration, and background OAuth auto-refresh.

**Purpose:** This enables the Zalo API integration for all future phases. The desktop app must securely manage OA tokens, provide a visible connection status, minimize to system tray (required for background scheduling later), and proactively refresh tokens to prevent expiry.

**Output:** User can connect Zalo OA from within the app, see connection status, manually refresh tokens, minimize to tray, and the app auto-refreshes tokens hourly.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/PROJECT.md
@.planning/ROADMAP.md
@.planning/STATE.md
@.planning/research/ARCHITECTURE.md
@.planning/research/PITFALLS.md
@.planning/research/SUMMARY.md
@.planning/phases/01-foundation/01-foundation-01-PLAN.md

<interfaces>
**From Plan 01 (src-tauri/src/db/mod.rs):**
```rust
pub async fn init_db() -> Result<sqlx::SqlitePool, sqlx::Error>;
pub async fn run_migrations(pool: &sqlx::SqlitePool) -> Result<(), sqlx::Error>;
```

**From Plan 01 (session/auth types):**
```rust
pub struct Session {
    pub token: String,
    pub user_id: i64,
    pub username: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
}
pub struct SessionManager {
    // validate_session(token), invalidate_session(token), create_session(...)
}
```

**oa_credentials table schema (from Plan 01 migrations):**
```sql
CREATE TABLE oa_credentials (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    app_id        TEXT NOT NULL,
    access_token  TEXT NOT NULL,      -- Encrypted at rest
    refresh_token TEXT NOT NULL,      -- Encrypted at rest
    expires_at    INTEGER NOT NULL,   -- Unix timestamp (seconds)
    oa_id         TEXT,
    oa_name       TEXT,
    created_at    TEXT DEFAULT (datetime('now')),
    updated_at    TEXT DEFAULT (datetime('now'))
);
```
</interfaces>

**Critical pitfalls from PITFALLS.md relevant to this plan:**
- **Pitfall 1 (Token expiry mid-campaign):** Zalo access tokens last 25h. Check expiry before every send. Proactive refresh at 23h.
- **Pitfall 2 (Refresh token expiration):** Refresh tokens expire after 3 months. Track issued-at date, warn in UI.
- **Pitfall 13 (Permission scopes):** Request all needed permissions during OAuth to avoid re-auth later.
</context>

<tasks>

<task type="auto" tdd="true">
  <name>task 1: Implement Zalo OA OAuth authorization code flow with encrypted token storage</name>
  <files>
    src-tauri/Cargo.toml,
    src-tauri/src/zalo/mod.rs,
    src-tauri/src/zalo/models.rs,
    src-tauri/src/zalo/oauth.rs,
    src-tauri/src/zalo/oauth_server.rs,
    src-tauri/src/zalo/api_client.rs,
    src-tauri/src/commands/zalo_commands.rs,
    src-tauri/src/lib.rs,
    src/types/zalo.ts,
    src/lib/zalo.ts
  </files>
  <behavior>
    - OAuth flow: Open browser → User authorizes → Redirect to localhost:9199 → Capture code → Exchange for tokens
    - Token exchange POST to `https://oauth.zaloapp.com/v4/oa/access_token` with grant_type=authorization_code
    - Token refresh POST to same endpoint with grant_type=refresh_token
    - Access token = 25h TTL, refresh token = single-use (new one returned with each refresh)
    - Tokens are encrypted with AES-256-GCM before storing in SQLite (encryption key from env var ZALO_ENCRYPTION_KEY)
    - Connection status: connected (token valid >30min), expiring (token valid <30min), expired (token expired), disconnected (no tokens)
    - Manual refresh button triggers refresh flow and updates stored tokens
  </behavior>
  <action>
    Implement the complete Zalo OA OAuth flow in the Rust backend.

    **1. Cargo.toml — add dependencies:**
    - `oauth2` (5.x) — OAuth client library (optional — can use raw reqwest for simplicity since Zalo uses non-standard OAuth)
    - `reqwest` (0.12+, features = ["json"]) — HTTP client for Zalo API
    - `aes-gcm` (0.10+) — AES-256-GCM encryption for token storage
    - `base64` (0.22+) — base64 encode/decode for encrypted data
    - `keyring` (3.x) — OS-level keychain for storing encryption key (Windows Credential Manager)
    - `tiny_http` (0.12) — Embedded HTTP server for OAuth callback (lightweight, single-request use)
    - `tokio` (already added in Plan 01)

    Actually prefer `tiny_http` for the OAuth callback server — it's a single-request server that listens for the redirect, captures the code, and shuts down. Avoid heavy frameworks for a 5-line handler.

    **2. models.rs — Zalo API types:**
    ```rust
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize)]
    pub struct OaCredentials {
        pub id: i64,
        pub app_id: String,
        pub access_token: String,    // Encrypted
        pub refresh_token: String,   // Encrypted
        pub expires_at: i64,         // Unix timestamp
        pub oa_id: Option<String>,
        pub oa_name: Option<String>,
        pub created_at: String,
        pub updated_at: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct TokenResponse {
        pub access_token: String,
        pub refresh_token: String,
        pub expires_in: i64,          // 7776000 seconds (90 days) for OA tokens
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct OaInfoResponse {
        pub data: Option<OaInfo>,
        pub error: Option<i64>,
        pub message: Option<String>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct OaInfo {
        pub oa_id: String,
        pub oa_name: String,
        pub avatar: Option<String>,
        pub daily_quota: Option<i64>,
    }

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    pub enum ConnectionStatus {
        Connected,
        Expiring,
        Expired,
        Disconnected,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct OAuthStatus {
        pub status: ConnectionStatus,
        pub oa_name: Option<String>,
        pub expires_at: Option<i64>,
        pub expires_in_days: Option<i64>,
    }
    ```

    **3. oauth_server.rs — Embedded HTTP callback server:**
    - `pub fn start_callback_server(port: u16) -> Result<String, String>` — starts tiny_http server on localhost:port
    - Listens for exactly 1 HTTP request (blocking, run in spawned thread)
    - Parses query string for `code` parameter (authorization code)
    - Returns the authorization code string
    - Response to browser: HTML page saying "Authorization complete! You can close this window."
    - Timeout after 120 seconds -> return error "OAuth authorization timed out"
    - Handle error query params (`error=access_denied` etc.) with clear messages

    **4. oauth.rs — OAuth flow orchestration:**
    - `pub struct OAuthManager { pool: SqlitePool, app_id: String, secret_key: String }`
    
    - `pub fn build_authorization_url(app_id: String) -> String`
      Build the Zalo OAuth URL:
      `https://oauth.zaloapp.com/v4/oa/permission?app_id={APP_ID}&redirect_uri=http://localhost:9199/callback`
      Note: Zalo's OAuth flow uses app_id directly in URL, not the standard OAuth2 redirect_uri pattern for desktop apps.
      
    - `pub async fn complete_oauth_flow(&self, auth_code: &str) -> Result<OAuthStatus, String>`
      1. Exchange authorization code for tokens:
         POST `https://oauth.zaloapp.com/v4/oa/access_token`
         Body: `{ app_id, grant_type: "authorization_code", code: auth_code, secret_key }`
      2. Parse TokenResponse (access_token, refresh_token, expires_in)
      3. Encrypt tokens with AES-256-GCM
      4. Store in oa_credentials table (upsert — only one row, single OA)
      5. Fetch OA info from `https://openapi.zalo.me/v2.0/oa/getoa` using access_token
      6. Update stored oa_id and oa_name
      7. Return OAuthStatus
      
    - `pub async fn refresh_access_token(&self) -> Result<OAuthStatus, String>`
      1. Load stored credentials from oa_credentials table
      2. Decrypt tokens
      3. POST `https://oauth.zaloapp.com/v4/oa/access_token`
         Body: `{ app_id, grant_type: "refresh_token", refresh_token: decrypted_refresh_token, secret_key }`
      4. Store new encrypted tokens (expires_at = now + expires_in)
      5. Return OAuthStatus
      
    - `pub async fn get_status(&self) -> Result<OAuthStatus, String>`
      1. Check if oa_credentials row exists → if not, return Disconnected
      2. Decrypt tokens to get expires_at
      3. Compare with current time:
         - expires_at - now > 30min → Connected
         - expires_at - now > 0 but < 30min → Expiring
         - expires_at - now < 0 → Expired
      4. Return OAuthStatus with expiry info
      
    - `pub async fn disconnect(&self) -> Result<(), String>`
      1. Delete oa_credentials row
      2. Return success

    **5. Encryption module (in oauth.rs or separate crypto.rs):**
    - `pub fn encrypt_token(plaintext: &str, key: &[u8; 32]) -> Result<String, String>`
      AES-256-GCM encrypt, nonce (12 bytes) prepended to ciphertext, base64 encode result
    - `pub fn decrypt_token(ciphertext_b64: &str, key: &[u8; 32]) -> Result<String, String>`
      base64 decode, extract nonce, decrypt
    - `pub fn get_encryption_key() -> Result<[u8; 32], String>`
      1. Try to get key from keyring (OS keychain): service="com.zalomkt.app", user="encryption-key"
      2. If not found, generate random 32-byte key, store in keyring
      3. Return the key
      Fallback: if keyring fails (e.g., CI environment), derive from a hardcoded fallback + machine-specific salt
    
    **Why keyring for encryption key:** The keyring crate uses Windows Credential Manager (CredWrite/CredRead) which is OS-level encrypted storage. The encryption key never touches the filesystem. Tokens are AES-256-GCM encrypted in the database even if the SQLite file is copied.

    **6. api_client.rs — Zalo API HTTP client:**
    - `pub struct ZaloApiClient { client: reqwest::Client, oauth_manager: Arc<OAuthManager> }`
    - `pub async fn new(oauth_manager: Arc<OAuthManager>) -> Self`
    - `pub async fn get_oa_info(&self) -> Result<OaInfo, String>`
      GET `https://openapi.zalo.me/v2.0/oa/getoa`
      Header: `access_token: {current_valid_token}`
    - Token injection: before every API call, call `oauth_manager.ensure_valid_token()` which checks expiry and refreshes if needed
    - Error handling: if Zalo returns token error (-201), trigger refresh and retry once

    **7. Commands (zalo_commands.rs):**
    - `#[tauri::command] fn connect_oa(app_handle: tauri::AppHandle, state: ...) -> Result<String, String>`
      1. Build authorization URL from ZALO_APP_ID env var
      2. Open system browser via `opener::open(auth_url)` or `tauri-plugin-shell`
      3. Start callback server on localhost:9199 in a spawned thread
      4. Wait for authorization code
      5. Call oauth.complete_oauth_flow(code)
      6. Return status
      
    - `#[tauri::command] fn get_oauth_status(state: ...) -> Result<OAuthStatus, String>`
      Return current connection status
      
    - `#[tauri::command] fn refresh_oauth_token(state: ...) -> Result<OAuthStatus, String>`
      Manually trigger token refresh
      
    - `#[tauri::command] fn disconnect_oa(state: ...) -> Result<(), String>`
      Remove OA credentials

    **8. lib.rs additions:**
    - Read ZALO_APP_ID and ZALO_SECRET_KEY from env vars (loaded via dotenvy or Tauri's env mechanism)
    - Validate they exist on startup — if missing, show warning but don't crash (user can configure later)
    - Create OAuthManager and ZaloApiClient as managed Tauri state
    - Register new commands

    **9. Frontend types (src/types/zalo.ts):**
    ```typescript
    export type ConnectionStatus = 'connected' | 'expiring' | 'expired' | 'disconnected';
    export interface OAuthStatus {
      status: ConnectionStatus;
      oa_name?: string;
      expires_at?: number;
      expires_in_days?: number;
    }
    ```

    **10. Frontend lib (src/lib/zalo.ts):**
    ```typescript
    import { invoke } from '@tauri-apps/api/core';
    import type { OAuthStatus } from '../types/zalo';

    export async function connectOA(): Promise<OAuthStatus> {
      return invoke<OAuthStatus>('connect_oa');
    }
    export async function getOAuthStatus(): Promise<OAuthStatus> {
      return invoke<OAuthStatus>('get_oauth_status');
    }
    export async function refreshToken(): Promise<OAuthStatus> {
      return invoke<OAuthStatus>('refresh_oauth_token');
    }
    export async function disconnectOA(): Promise<void> {
      return invoke<void>('disconnect_oa');
    }
    ```

    **Why this approach:** Zalo's OAuth v4 uses a non-standard PKCE flow. Using raw reqwest + tiny_http gives full control over the exact request/response format needed. The embedded HTTP server pattern is standard for desktop OAuth apps (Spotify, Slack, GitHub Desktop all use it). OS-level encryption via keyring + AES-256-GCM provides defense-in-depth for token storage.
  </action>
  <verify>
    <automated>cd src-tauri && cargo test -- --test-threads=1 2>&1 | Select-String -Pattern "FAILED" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - OAuth flow starts browser with Zalo authorization URL
    - Callback server captures authorization code on localhost:9199
    - Token exchange stores encrypted tokens in oa_credentials table
    - get_oauth_status returns correct status (connected/expired/disconnected)
    - Manual refresh obtains new tokens and updates storage
    - Disconnect clears stored credentials
  </done>
</task>

<task type="auto">
  <name>task 2: Build OAuth management UI + system tray integration</name>
  <files>
    src/pages/Settings.tsx,
    src/pages/Dashboard.tsx,
    src/components/OAuthStatus.tsx,
    src/components/Layout.tsx,
    src/App.tsx,
    src-tauri/tray/mod.rs,
    src-tauri/tauri.conf.json,
    src-tauri/src/lib.rs
  </files>
  <action>
    Build two major features: the OAuth management UI and the system tray behavior.

    **OAuth MANAGEMENT UI:**

    **components/OAuthStatus.tsx:**
    - A self-contained component displaying OA connection status
    - States:
      - **Disconnected:** Red badge "Disconnected", "Connect Zalo OA" button
      - **Connecting:** Shows spinner "Opening browser for authorization..."
      - **Connected (with oa_name):** Green badge "Connected — {oa_name}", shows "Expires in X days", "Refresh Token" button, "Disconnect" button
      - **Expiring (token < 30min):** Yellow/amber badge "Token expiring soon", "Refresh Token" button (pulsing)
      - **Expired:** Red badge "Token expired", "Refresh Token" button
    - Uses shadcn Badge component (or badge variant CSS) for status display
    - Confirmation dialog before disconnect: "Are you sure? This will require re-authorization."
    - After disconnect: reset to disconnected state
    - Refresh button shows loading state during token refresh
    - Uses TanStack Query or manual state for polling: auto-refresh status every 60 seconds when component is visible

    **pages/Settings.tsx:**
    - Settings page with sections:
      1. **OA Connection** section: renders OAuthStatus component + environment info
      2. **Account** section: current user info, change password (placeholder for future)
      3. **About** section: app version, "Built with Tauri" attribution
    - Layout: centered card-based design within the Layout component
    - Sidebar nav item "Settings" is now active (was grayed out in Plan 01)

    **Dashboard update (Dashboard.tsx):**
    - Add OA connection status indicator in the top bar area (small badge showing connected/disconnected)
    - Links to Settings page for details

    **Layout update (Layout.tsx):**
    - Add "Settings" link to sidebar navigation (gear icon)
    - Settings link now active (not grayed out)

    **App.tsx update:**
    - Add /settings route that renders Settings page
    - Keep auth-gating (must be logged in)

    **SYSTEM TRAY INTEGRATION:**

    **tray/mod.rs:**
    - `pub fn setup_system_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>>`
    
    Tauri v2 system tray setup:
    ```rust
    use tauri::tray::{TrayIconBuilder, MouseButton, MouseButtonState, TrayIconEvent};
    use tauri::menu::{Menu, MenuItem};
    
    pub fn setup_system_tray(app: &tauri::App) -> tauri::Result<()> {
        let show_item = MenuItem::with_id(app, "show", "Show ZaloMKT", true, None::<&str>)?;
        let quit_item = MenuItem::with_id(app, "quit", "Quit", true, Some("CmdOrCtrl+Q"))?;
        let menu = Menu::with_items(app, &[&show_item, &quit_item])?;
        
        TrayIconBuilder::new()
            .icon(app.default_window_icon().unwrap().clone())
            .menu(&menu)
            .on_menu_event(|app, event| {
                match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            window.show().unwrap();
                            window.set_focus().unwrap();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                }
            })
            .build(app)?;
        
        Ok(())
    }
    ```

    **Minimize to tray behavior:**
    In `lib.rs` app setup:
    ```rust
    // In the setup closure, after tray creation:
    let window = app.get_webview_window("main").unwrap();
    let app_handle = app.handle().clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            // Hide instead of closing
            api.prevent_close();
            window.hide().unwrap();
            // On Windows, the app keeps running in tray
        }
    });
    ```

    **tauri.conf.json additions:**
    - Add `"app": { "trayIcon": { "iconPath": "icons/icon.png", "iconAsTemplate": true } }`
    - Ensure window close behavior is "minimize to tray" — set `"closeBehavior": "hide"` in window config if Tauri v2 supports it, otherwise use the `on_window_event` approach above
    - Create a simple app icon (16x16 or 32x32 PNG) at `src-tauri/icons/icon.png` (a simple colored square with "ZM" text is sufficient for Phase 1 — can be replaced later)

    **Why:** The system tray is essential for Phase 7 (background scheduling). Building it now ensures the infrastructure is in place. The OAuth UI gives users full visibility and control over their OA connection — critical since everything in later phases depends on a valid token. Polling every 60s keeps the status up-to-date without being wasteful.
  </action>
  <verify>
    <automated>cd src-tauri && cargo build 2>&1 | Select-String -Pattern "error" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - Settings page shows OA connection status correctly in all states (connected/expiring/expired/disconnected)
    - "Connect Zalo OA" button opens browser and captures callback
    - Token refresh button works and updates displayed expiry
    - Disconnect with confirmation clears credentials
    - Close button minimizes to tray (app stays running)
    - System tray icon appears with Show/Quit menu
    - "Show" restores the window
    - "Quit" exits the app fully
  </done>
</task>

<task type="auto" tdd="true">
  <name>task 3: Implement OAuth auto-refresh background scheduler</name>
  <files>
    src-tauri/src/scheduler/mod.rs,
    src-tauri/src/scheduler/token_refresh.rs,
    src-tauri/src/lib.rs
  </files>
  <behavior>
    - Background task runs every hour, checks if access token expires within 30 minutes
    - If token is expiring, triggers proactive refresh
    - If refresh fails (e.g., refresh token expired), logs error and updates connection status to "expired"
    - Scheduler runs on a separate tokio task, doesn't block main thread
    - Scheduler is cancellable (on app exit, tokio tasks are dropped)
    - Logging via `log` crate: "Token refresh: OK" or "Token refresh: FAILED - {reason}"
    - The scheduler should ALWAYS run — even if no OA is connected. It checks status first and skips if disconnected.
  </behavior>
  <action>
    Implement the background token refresh scheduler using tokio tasks.

    **scheduler/mod.rs:**
    ```rust
    pub mod token_refresh;
    ```

    **scheduler/token_refresh.rs:**
    ```rust
    use std::sync::Arc;
    use tokio::time::{interval, Duration};
    use log::{info, error, warn};
    use crate::zalo::oauth::OAuthManager;
    use crate::zalo::models::ConnectionStatus;

    /// Start the hourly token refresh scheduler.
    /// Runs on the tokio runtime. Checks every hour if the access token needs refreshing.
    pub fn start_token_refresh_scheduler(oauth_manager: Arc<OAuthManager>) {
        tokio::spawn(async move {
            let mut timer = tokio::time::interval(Duration::from_secs(3600));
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
                                if let Err(e) = crate::db::log_scheduler_event(
                                    "token_refresh",
                                    &format!("Token refreshed successfully. Status: {:?}", new_status.status)
                                ).await {
                                    warn!("Failed to log token refresh event: {}", e);
                                }
                            }
                            Err(e) => {
                                error!("Token refresh failed: {}", e);
                                
                                // Log the failure
                                if let Err(log_err) = crate::db::log_scheduler_event(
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
                        // Expired: already expired, can't refresh automatically (refresh token may also be expired)
                        if status.status == ConnectionStatus::Expired {
                            warn!("Token already expired. Manual re-authorization may be needed.");
                        }
                    }
                    ConnectionStatus::Disconnected => {
                        // No OA configured, skip silently
                        debug!("No OA configured, skipping token refresh");
                    }
                }
            }
            Err(e) => {
                error!("Failed to check OAuth status in scheduler: {}", e);
            }
        }
    }
    ```

    **Add log_scheduler_event to db/mod.rs:**
    ```rust
    pub async fn log_scheduler_event(action: &str, details: &str) -> Result<(), sqlx::Error> {
        // INSERT INTO scheduler_log (action, details) VALUES ($1, $2)
        sqlx::query("INSERT INTO scheduler_log (action, details) VALUES (?, ?)")
            .bind(action)
            .bind(details)
            .execute(&pool)
            .await?;
        Ok(())
    }
    ```

    **lib.rs updates:**
    ```rust
    // In the setup closure, after OAuthManager is created:
    let oauth_manager_clone = oauth_manager.clone();
    tokio::spawn(async move {
        // Wait a moment for app to stabilize
        tokio::time::sleep(Duration::from_secs(5)).await;
        scheduler::token_refresh::start_token_refresh_scheduler(oauth_manager_clone);
    });
    ```

    Also ensure the scheduler uses `debug!` log level for routine "checking but no action needed" messages, and `info`/`error` for actual refresh attempts. This prevents log noise while keeping actionable information visible.

    **Scheduler log view (optional, add small UI):**
    In the Settings page, below OAuth status, add a small "Scheduler Log" section showing last 5 events from scheduler_log table, rendered as a simple table with timestamp, action, and details. This helps users (and support) diagnose token refresh issues.

    **Why:** Proactive refresh prevents Pitfall 1 (token expiry mid-campaign). Running every hour with a 30-minute buffer means the token is almost never expired when a campaign starts. The `log` crate integration ensures refresh events are visible in app logs for debugging.
  </action>
  <verify>
    <automated>cd src-tauri && cargo test 2>&1 | Select-String -Pattern "FAILED" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - Background scheduler starts on app launch (after 5s delay)
    - Every hour, checks token expiry status
    - If token expires within 30 minutes, proactively refreshes
    - Successful refresh is logged to scheduler_log table
    - Refresh failures are logged with error details
    - Scheduler exits cleanly when app closes (no dangling tasks)
    - Log is visible in Settings page "Scheduler Log" section
  </done>
</task>

</tasks>

<verification>
1. `cargo build` succeeds with new dependencies
2. OAuth flow: click "Connect" → browser opens → authorize → callback captured → tokens stored
3. Encrypted tokens can be read back and decrypted correctly
4. Connection status shows correctly for all states
5. Manual refresh updates tokens and expiry
6. Disconnect clears credentials cleanly
7. Window close → app minimizes to tray (check system tray area)
8. Tray menu "Show" restores window, "Quit" exits app
9. Scheduler starts in background (check logs for "Token refresh scheduler started")
10. Scheduler log displays last events on Settings page
</verification>

<success_criteria>
- [ ] Zalo OA OAuth works end-to-end: browser auth → callback → encrypted token storage
- [ ] Connection status displays correctly for all 4 states
- [ ] Manual token refresh works (verify new expires_at > old expires_at)
- [ ] Tokens encrypted with AES-256-GCM key stored in OS keychain
- [ ] App minimizes to system tray on close
- [ ] Tray menu provides Show and Quit options
- [ ] Background scheduler auto-refreshes token when near expiry
- [ ] All `cargo build` and `cargo test` pass
</success_criteria>

<output>
After completion, create `.planning/phases/01-foundation/01-foundation-02-SUMMARY.md`
</output>

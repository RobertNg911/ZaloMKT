use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::Rng;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::Mutex;

use super::models::*;

/// Encryption key type: 32 bytes for AES-256
const ENCRYPTION_KEY_SIZE: usize = 32;
/// Nonce size for AES-256-GCM: 12 bytes
const NONCE_SIZE: usize = 12;
/// Service name for OS keychain storage
const KEYRING_SERVICE: &str = "com.zalomkt.app";
/// Keyring username for the encryption key
const KEYRING_USER: &str = "encryption-key";

/// Manages Zalo OA OAuth flow, token encryption, and lifecycle
pub struct OAuthManager {
    pub pool: SqlitePool,
    pub app_id: String,
    pub secret_key: String,
    encryption_key: Arc<Mutex<[u8; ENCRYPTION_KEY_SIZE]>>,
}

impl OAuthManager {
    /// Create a new OAuthManager
    pub async fn new(pool: SqlitePool, app_id: String, secret_key: String) -> Result<Self, String> {
        let key = get_or_create_encryption_key().await?;
        Ok(Self {
            pool,
            app_id,
            secret_key,
            encryption_key: Arc::new(Mutex::new(key)),
        })
    }

    /// Build the Zalo OAuth authorization URL
    pub fn build_authorization_url(&self) -> String {
        format!(
            "https://oauth.zaloapp.com/v4/oa/permission?app_id={}&redirect_uri=http://localhost:9199/callback",
            self.app_id
        )
    }

    /// Complete the OAuth flow by exchanging authorization code for tokens
    pub async fn complete_oauth_flow(&self, auth_code: &str) -> Result<OAuthStatus, String> {
        // Exchange authorization code for tokens
        let token_response = self.exchange_code_for_token(auth_code).await?;

        // Calculate expiry
        let expires_at = chrono::Utc::now().timestamp() + token_response.expires_in;

        // Encrypt tokens
        let key = self.encryption_key.lock().await;
        let encrypted_access = encrypt_token(&token_response.access_token, &*key)?;
        let encrypted_refresh = encrypt_token(&token_response.refresh_token, &*key)?;

        // Delete any existing credentials (single OA)
        sqlx::query("DELETE FROM oa_credentials")
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Failed to clear existing credentials: {}", e))?;

        // Insert new credentials
        sqlx::query(
            "INSERT INTO oa_credentials (app_id, access_token, refresh_token, expires_at) VALUES (?, ?, ?, ?)",
        )
        .bind(&self.app_id)
        .bind(&encrypted_access)
        .bind(&encrypted_refresh)
        .bind(expires_at)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to store credentials: {}", e))?;

        // Try to fetch OA info to get the OA name/ID
        let oa_info = self.fetch_oa_info(&token_response.access_token).await.ok();

        // Update oa_id and oa_name if available
        if let Some(info) = &oa_info {
            if let Some(oa_id) = info.get_oa_id() {
                sqlx::query("UPDATE oa_credentials SET oa_id = ?, oa_name = ? WHERE app_id = ?")
                    .bind(&oa_id)
                    .bind(&info.get_oa_name())
                    .bind(&self.app_id)
                    .execute(&self.pool)
                    .await
                    .map_err(|e| format!("Failed to update OA info: {}", e))?;
            }
        }

        // Return current status
        self.get_status().await
    }

    /// Exchange authorization code for access token and refresh token
    async fn exchange_code_for_token(&self, auth_code: &str) -> Result<TokenResponse, String> {
        let client = reqwest::Client::new();
        let response = client
            .post("https://oauth.zaloapp.com/v4/oa/access_token")
            .json(&serde_json::json!({
                "app_id": self.app_id,
                "grant_type": "authorization_code",
                "code": auth_code,
                "secret_key": self.secret_key,
            }))
            .send()
            .await
            .map_err(|e| format!("Failed to send token request: {}", e))?;

        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|e| format!("Failed to read response body: {}", e))?;

        if !status.is_success() {
            return Err(format!(
                "Token exchange failed ({}): {}",
                status.as_u16(),
                body
            ));
        }

        serde_json::from_str::<TokenResponse>(&body)
            .map_err(|e| format!("Failed to parse token response: {} - body: {}", e, body))
    }

    /// Refresh the access token using the stored refresh token
    pub async fn refresh_access_token(&self) -> Result<OAuthStatus, String> {
        // Load stored credentials
        let creds = self.load_credentials().await?;
        if creds.is_none() {
            return Err("No credentials stored".to_string());
        }
        let creds = creds.unwrap();

        // Decrypt refresh token
        let key = self.encryption_key.lock().await;
        let refresh_token =
            decrypt_token(&creds.refresh_token, &*key)?;

        // Call Zalo token refresh endpoint
        let client = reqwest::Client::new();
        let response = client
            .post("https://oauth.zaloapp.com/v4/oa/access_token")
            .json(&serde_json::json!({
                "app_id": self.app_id,
                "grant_type": "refresh_token",
                "refresh_token": refresh_token,
                "secret_key": self.secret_key,
            }))
            .send()
            .await
            .map_err(|e| format!("Failed to send refresh request: {}", e))?;

        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|e| format!("Failed to read refresh response: {}", e))?;

        if !status.is_success() {
            return Err(format!(
                "Token refresh failed ({}): {}",
                status.as_u16(),
                body
            ));
        }

        let token_response: TokenResponse = serde_json::from_str(&body)
            .map_err(|e| format!("Failed to parse refresh response: {} - body: {}", e, body))?;

        let expires_at = chrono::Utc::now().timestamp() + token_response.expires_in;

        // Encrypt new tokens
        let key = self.encryption_key.lock().await;
        let encrypted_access =
            encrypt_token(&token_response.access_token, &*key)?;
        let encrypted_refresh =
            encrypt_token(&token_response.refresh_token, &*key)?;

        // Update stored credentials
        sqlx::query(
            "UPDATE oa_credentials SET access_token = ?, refresh_token = ?, expires_at = ?, updated_at = datetime('now') WHERE app_id = ?",
        )
        .bind(&encrypted_access)
        .bind(&encrypted_refresh)
        .bind(expires_at)
        .bind(&self.app_id)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to update credentials: {}", e))?;

        self.get_status().await
    }

    /// Check if token is still valid, refresh if needed (returns current valid token)
    pub async fn ensure_valid_token(&self) -> Result<String, String> {
        let status = self.get_status().await?;
        match status.status {
            ConnectionStatus::Connected | ConnectionStatus::Expiring => {
                // Load and decrypt access token
                let creds = self.load_credentials().await?;
                let key = self.encryption_key.lock().await;
                match creds {
                    Some(c) => decrypt_token(&c.access_token, &*key),
                    None => Err("No credentials found".to_string()),
                }
            }
            ConnectionStatus::Expired => {
                // Try to refresh
                self.refresh_access_token().await?;
                let creds = self.load_credentials().await?;
                let key = self.encryption_key.lock().await;
                match creds {
                    Some(c) => decrypt_token(&c.access_token, &*key),
                    None => Err("No credentials found after refresh".to_string()),
                }
            }
            ConnectionStatus::Disconnected => {
                Err("OA is not connected".to_string())
            }
        }
    }

    /// Get the current OAuth connection status
    pub async fn get_status(&self) -> Result<OAuthStatus, String> {
        let creds = self.load_credentials().await?;

        match creds {
            None => Ok(OAuthStatus {
                status: ConnectionStatus::Disconnected,
                oa_name: None,
                oa_id: None,
                expires_at: None,
                expires_in_days: None,
            }),
            Some(c) => {
                let now = chrono::Utc::now().timestamp();
                let diff_seconds = c.expires_at - now;

                if diff_seconds <= 0 {
                    // Already expired
                    Ok(OAuthStatus {
                        status: ConnectionStatus::Expired,
                        oa_name: c.oa_name.clone(),
                        oa_id: c.oa_id.clone(),
                        expires_at: Some(c.expires_at),
                        expires_in_days: Some(0),
                    })
                } else if diff_seconds < 30 * 60 {
                    // Less than 30 minutes
                    Ok(OAuthStatus {
                        status: ConnectionStatus::Expiring,
                        oa_name: c.oa_name.clone(),
                        oa_id: c.oa_id.clone(),
                        expires_at: Some(c.expires_at),
                        expires_in_days: Some(diff_seconds / 86400),
                    })
                } else {
                    // More than 30 minutes
                    Ok(OAuthStatus {
                        status: ConnectionStatus::Connected,
                        oa_name: c.oa_name.clone(),
                        oa_id: c.oa_id.clone(),
                        expires_at: Some(c.expires_at),
                        expires_in_days: Some(diff_seconds / 86400),
                    })
                }
            }
        }
    }

    /// Disconnect OA by removing stored credentials
    pub async fn disconnect(&self) -> Result<(), String> {
        sqlx::query("DELETE FROM oa_credentials")
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Failed to delete credentials: {}", e))?;
        Ok(())
    }

    /// Load credentials from the database
    pub async fn load_credentials(&self) -> Result<Option<OAuthCredentialsRow>, String> {
        let row = sqlx::query_as::<_, OAuthCredentialsRow>(
            "SELECT id, app_id, access_token, refresh_token, expires_at, oa_id, oa_name FROM oa_credentials WHERE app_id = ? LIMIT 1",
        )
        .bind(&self.app_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to load credentials: {}", e))?;

        Ok(row)
    }

    /// Fetch OA info from Zalo API
    async fn fetch_oa_info(&self, access_token: &str) -> Result<OaInfo, String> {
        let client = reqwest::Client::new();
        let response = client
            .get("https://openapi.zalo.me/v2.0/oa/getoa")
            .header("access_token", access_token)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch OA info: {}", e))?;

        let body = response
            .text()
            .await
            .map_err(|e| format!("Failed to read OA info response: {}", e))?;

        let info_response: OaInfoResponse =
            serde_json::from_str(&body).map_err(|e| format!("Failed to parse OA info: {} - body: {}", e, body))?;

        match info_response.data {
            Some(info) => Ok(info),
            None => Err(format!(
                "OA info error: {:?} - {:?}",
                info_response.error, info_response.message
            )),
        }
    }
}

/// Encrypt a plaintext string using AES-256-GCM
/// Returns base64-encoded string: nonce (12 bytes) || ciphertext
pub fn encrypt_token(plaintext: &str, key: &[u8; 32]) -> Result<String, String> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    // Generate random nonce
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    rand::thread_rng().fill(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption failed: {}", e))?;

    // Prepend nonce to ciphertext and base64 encode
    let mut combined = Vec::with_capacity(NONCE_SIZE + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    Ok(BASE64.encode(&combined))
}

/// Decrypt a base64-encoded ciphertext using AES-256-GCM
/// Input format: base64(nonce (12 bytes) || ciphertext)
pub fn decrypt_token(ciphertext_b64: &str, key: &[u8; 32]) -> Result<String, String> {
    let combined = BASE64
        .decode(ciphertext_b64)
        .map_err(|e| format!("Failed to decode base64: {}", e))?;

    if combined.len() < NONCE_SIZE {
        return Err("Ciphertext too short".to_string());
    }

    let (nonce_bytes, ciphertext) = combined.split_at(NONCE_SIZE);
    let nonce = Nonce::from_slice(nonce_bytes);

    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}", e))?;

    String::from_utf8(plaintext).map_err(|e| format!("Invalid UTF-8: {}", e))
}

/// Thread-local static cache for the encryption key (fallback when keychain unavailable)
use std::sync::OnceLock;
static ENCRYPTION_KEY_CACHE: OnceLock<[u8; ENCRYPTION_KEY_SIZE]> = OnceLock::new();

/// Get the encryption key from:
/// 1. ZALO_ENCRYPTION_KEY env var (for development/testing)
/// 2. OS keychain (for production)
/// 3. Auto-generated (cached in memory for process lifetime, fallback)
pub async fn get_or_create_encryption_key() -> Result<[u8; ENCRYPTION_KEY_SIZE], String> {
    // Check in-memory cache first
    if let Some(key) = ENCRYPTION_KEY_CACHE.get() {
        return Ok(*key);
    }

    // First: check env var
    if let Ok(key_str) = std::env::var("ZALO_ENCRYPTION_KEY") {
        let bytes = BASE64
            .decode(&key_str)
            .map_err(|e| format!("Failed to decode ZALO_ENCRYPTION_KEY: {}", e))?;
        if bytes.len() == ENCRYPTION_KEY_SIZE {
            let mut key = [0u8; ENCRYPTION_KEY_SIZE];
            key.copy_from_slice(&bytes);
            let _ = ENCRYPTION_KEY_CACHE.set(key);
            return Ok(key);
        }
    }

    // Second: try OS keychain
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER) {
        // Try to get existing key
        if let Ok(key_str) = entry.get_password() {
            if let Ok(bytes) = BASE64.decode(&key_str) {
                if bytes.len() == ENCRYPTION_KEY_SIZE {
                    let mut key = [0u8; ENCRYPTION_KEY_SIZE];
                    key.copy_from_slice(&bytes);
                    let _ = ENCRYPTION_KEY_CACHE.set(key);
                    return Ok(key);
                }
            }
        }

        // Generate and store in keychain
        let mut key = [0u8; ENCRYPTION_KEY_SIZE];
        rand::thread_rng().fill(&mut key);
        let key_str = BASE64.encode(&key);
        if entry.set_password(&key_str).is_ok() {
            let _ = ENCRYPTION_KEY_CACHE.set(key);
            return Ok(key);
        }
    }

    // Third: generate and cache in memory (process-lifetime fallback)
    let mut key = [0u8; ENCRYPTION_KEY_SIZE];
    rand::thread_rng().fill(&mut key);
    let _ = ENCRYPTION_KEY_CACHE.set(key);

    // Also try keychain one more time (best effort)
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER) {
        let key_str = BASE64.encode(&key);
        let _ = entry.set_password(&key_str);
    }

    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let key = [0x42u8; 32]; // Fixed key for testing
        let plaintext = "test_access_token_value";

        let encrypted = encrypt_token(plaintext, &key).unwrap();
        let decrypted = decrypt_token(&encrypted, &key).unwrap();

        assert_eq!(plaintext, decrypted);
    }

    #[test]
    fn test_encrypt_decrypt_unicode() {
        let key = [0x42u8; 32];
        let plaintext = "ZaloMKT với Tiếng Việt! 123!@#";

        let encrypted = encrypt_token(plaintext, &key).unwrap();
        let decrypted = decrypt_token(&encrypted, &key).unwrap();

        assert_eq!(plaintext, decrypted);
    }

    #[test]
    fn test_encrypt_different_keys_produce_different_outputs() {
        let key1 = [0x42u8; 32];
        let key2 = [0x00u8; 32];
        let plaintext = "test_token";

        let encrypted1 = encrypt_token(plaintext, &key1).unwrap();
        let encrypted2 = encrypt_token(plaintext, &key2).unwrap();

        // Different keys should produce different ciphertexts
        assert_ne!(encrypted1, encrypted2);

        // Both should decrypt correctly with their respective keys
        assert_eq!(decrypt_token(&encrypted1, &key1).unwrap(), plaintext);
        assert_eq!(decrypt_token(&encrypted2, &key2).unwrap(), plaintext);
    }

    #[test]
    fn test_decrypt_wrong_key_fails() {
        let key1 = [0x42u8; 32];
        let key2 = [0x00u8; 32];
        let plaintext = "sensitive_token";

        let encrypted = encrypt_token(plaintext, &key1).unwrap();
        let result = decrypt_token(&encrypted, &key2);

        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_tampered_data_fails() {
        let key = [0x42u8; 32];
        let plaintext = "test_token";

        let encrypted = encrypt_token(plaintext, &key).unwrap();
        let mut bytes = BASE64.decode(&encrypted).unwrap();
        // Tamper with the ciphertext
        if let Some(b) = bytes.last_mut() {
            *b ^= 0xFF;
        }
        let tampered = BASE64.encode(&bytes);

        let result = decrypt_token(&tampered, &key);
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_short_data_fails() {
        let key = [0x42u8; 32];
        let result = decrypt_token("dG9vX3Nob3J0", &key);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_status_disconnected() {
        // Use tokio runtime to test async
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let manager = OAuthManager::new(pool, "test_app".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            let status = manager.get_status().await.unwrap();
            assert_eq!(status.status, ConnectionStatus::Disconnected);
        });
    }

    #[test]
    fn test_get_status_connected() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let key = get_or_create_encryption_key().await.unwrap();
            let encrypted = encrypt_token("test_access", &key).unwrap();
            let encrypted_refresh = encrypt_token("test_refresh", &key).unwrap();

            let future_expiry = chrono::Utc::now().timestamp() + 86400; // 24 hours from now

            sqlx::query(
                "INSERT INTO oa_credentials (app_id, access_token, refresh_token, expires_at) VALUES (?, ?, ?, ?)"
            )
            .bind("test_app")
            .bind(&encrypted)
            .bind(&encrypted_refresh)
            .bind(future_expiry)
            .execute(&pool)
            .await
            .unwrap();

            let manager = OAuthManager::new(pool, "test_app".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            let status = manager.get_status().await.unwrap();
            assert_eq!(status.status, ConnectionStatus::Connected);
            assert!(status.expires_in_days.unwrap() > 0);
        });
    }

    #[test]
    fn test_get_status_expired() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let key = get_or_create_encryption_key().await.unwrap();
            let encrypted = encrypt_token("test_access", &key).unwrap();
            let encrypted_refresh = encrypt_token("test_refresh", &key).unwrap();

            let past_expiry = chrono::Utc::now().timestamp() - 3600; // 1 hour ago

            sqlx::query(
                "INSERT INTO oa_credentials (app_id, access_token, refresh_token, expires_at) VALUES (?, ?, ?, ?)"
            )
            .bind("test_app")
            .bind(&encrypted)
            .bind(&encrypted_refresh)
            .bind(past_expiry)
            .execute(&pool)
            .await
            .unwrap();

            let manager = OAuthManager::new(pool, "test_app".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            let status = manager.get_status().await.unwrap();
            assert_eq!(status.status, ConnectionStatus::Expired);
            assert_eq!(status.expires_in_days.unwrap(), 0);
        });
    }

    #[test]
    fn test_get_status_expiring() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let key = get_or_create_encryption_key().await.unwrap();
            let encrypted = encrypt_token("test_access", &key).unwrap();
            let encrypted_refresh = encrypt_token("test_refresh", &key).unwrap();

            let near_expiry = chrono::Utc::now().timestamp() + 300; // 5 minutes from now

            sqlx::query(
                "INSERT INTO oa_credentials (app_id, access_token, refresh_token, expires_at) VALUES (?, ?, ?, ?)"
            )
            .bind("test_app")
            .bind(&encrypted)
            .bind(&encrypted_refresh)
            .bind(near_expiry)
            .execute(&pool)
            .await
            .unwrap();

            let manager = OAuthManager::new(pool, "test_app".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            let status = manager.get_status().await.unwrap();
            assert_eq!(status.status, ConnectionStatus::Expiring);
        });
    }

    #[test]
    fn test_disconnect_clears_credentials() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let key = get_or_create_encryption_key().await.unwrap();
            let encrypted = encrypt_token("test_access", &key).unwrap();
            let encrypted_refresh = encrypt_token("test_refresh", &key).unwrap();

            sqlx::query(
                "INSERT INTO oa_credentials (app_id, access_token, refresh_token, expires_at) VALUES (?, ?, ?, ?)"
            )
            .bind("test_app")
            .bind(&encrypted)
            .bind(&encrypted_refresh)
            .bind(chrono::Utc::now().timestamp() + 86400)
            .execute(&pool)
            .await
            .unwrap();

            let manager = OAuthManager::new(pool, "test_app".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            // Should be connected
            let status = manager.get_status().await.unwrap();
            assert_eq!(status.status, ConnectionStatus::Connected);

            // Disconnect
            manager.disconnect().await.unwrap();

            // Should be disconnected now
            let status = manager.get_status().await.unwrap();
            assert_eq!(status.status, ConnectionStatus::Disconnected);
        });
    }

    #[test]
    fn test_build_authorization_url() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let manager = OAuthManager::new(pool, "test_app_id".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            let url = manager.build_authorization_url();
            assert!(url.contains("app_id=test_app_id"));
            assert!(url.contains("redirect_uri=http://localhost:9199/callback"));
        });
    }

    #[test]
    fn test_ensure_valid_token_disconnected() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let manager = OAuthManager::new(pool, "test_app".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            let result = manager.ensure_valid_token().await;
            assert!(result.is_err());
            assert!(result.unwrap_err().contains("not connected"));
        });
    }

    #[test]
    fn test_load_credentials_empty() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = crate::db::init_db_in_memory().await.unwrap();
            crate::db::run_migrations(&pool).await.unwrap();

            let manager = OAuthManager::new(pool, "test_app".to_string(), "test_secret".to_string())
                .await
                .unwrap();

            let creds = manager.load_credentials().await.unwrap();
            assert!(creds.is_none());
        });
    }

    #[test]
    fn test_encryption_key_generation() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            // First call should create a key
            let key1 = get_or_create_encryption_key().await.unwrap();
            assert_eq!(key1.len(), 32);

            // Second call should return the same key
            let key2 = get_or_create_encryption_key().await.unwrap();
            assert_eq!(key1, key2);
        });
    }
}

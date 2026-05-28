use sqlx::SqlitePool;
use crate::auth::{SessionManager, models::*};

/// Hash a password with bcrypt (cost factor 12)
pub async fn hash_password(password: &str) -> Result<String, String> {
    bcrypt::hash(password, 12).map_err(|e| format!("Failed to hash password: {}", e))
}

/// Verify a password against a bcrypt hash
pub async fn verify_password(password: &str, hash: &str) -> Result<bool, String> {
    bcrypt::verify(password, hash).map_err(|e| format!("Failed to verify password: {}", e))
}

/// Login handler: find user, verify password, create session
pub async fn login(
    req: LoginRequest,
    pool: &SqlitePool,
    sessions: &SessionManager,
) -> Result<LoginResponse, String> {
    // Query user by username
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, role, created_at FROM users WHERE username = ?"
    )
    .bind(&req.username)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Database error: {}", e))?;

    let user = match user {
        Some(u) => u,
        None => return Err("Invalid username or password".to_string()),
    };

    // Verify password
    let valid = verify_password(&req.password, &user.password_hash).await?;
    if !valid {
        return Err("Invalid username or password".to_string());
    }

    // Create session
    let token = sessions.create_session(user.id, user.username.clone(), user.role.clone());

    Ok(LoginResponse {
        token,
        user: UserInfo {
            id: user.id,
            username: user.username,
            role: user.role,
        },
    })
}

/// Logout handler: invalidate session
pub async fn logout(token: &str, sessions: &SessionManager) {
    sessions.invalidate_session(token);
}

/// Get current user info from session
pub async fn get_current_user(
    token: &str,
    sessions: &SessionManager,
) -> Result<UserInfo, String> {
    match sessions.validate_session(token) {
        Some(session) => Ok(UserInfo {
            id: session.user_id,
            username: session.username,
            role: session.role,
        }),
        None => Err("Invalid or expired session".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_hash_and_verify_password() {
        let password = "test_password_123";
        let hash = hash_password(password).await.unwrap();

        // Hash should be non-empty and start with $2b$12$
        assert!(!hash.is_empty());
        assert!(hash.starts_with("$2b$12$"));

        // Verify correct password
        assert!(verify_password(password, &hash).await.unwrap());

        // Verify wrong password
        assert!(!verify_password("wrong_password", &hash).await.unwrap());
    }

    #[tokio::test]
    async fn test_login_invalid_username() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        let sessions = SessionManager::new();

        let req = LoginRequest {
            username: "nonexistent".to_string(),
            password: "password".to_string(),
        };

        let result = login(req, &pool, &sessions).await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Invalid username or password");
    }

    #[tokio::test]
    async fn test_login_and_get_current_user() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        let sessions = SessionManager::new();

        // Seed a user
        let hash = hash_password("admin123").await.unwrap();
        sqlx::query("INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?)")
            .bind("admin")
            .bind(&hash)
            .bind("admin")
            .execute(&pool)
            .await
            .unwrap();

        // Login with correct credentials
        let req = LoginRequest {
            username: "admin".to_string(),
            password: "admin123".to_string(),
        };

        let response = login(req, &pool, &sessions).await.unwrap();
        assert_eq!(response.user.username, "admin");
        assert_eq!(response.user.role, "admin");
        assert!(!response.token.is_empty());

        // Get current user with valid token
        let user_info = get_current_user(&response.token, &sessions).await.unwrap();
        assert_eq!(user_info.username, "admin");
        assert_eq!(user_info.role, "admin");

        // Logout
        logout(&response.token, &sessions).await;

        // Getting current user should now fail
        let result = get_current_user(&response.token, &sessions).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_login_wrong_password() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        let sessions = SessionManager::new();

        // Seed a user
        let hash = hash_password("admin123").await.unwrap();
        sqlx::query("INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?)")
            .bind("admin")
            .bind(&hash)
            .bind("admin")
            .execute(&pool)
            .await
            .unwrap();

        // Login with wrong password
        let req = LoginRequest {
            username: "admin".to_string(),
            password: "wrong_password".to_string(),
        };

        let result = login(req, &pool, &sessions).await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Invalid username or password");
    }

    #[tokio::test]
    async fn test_get_current_user_invalid_token() {
        let sessions = SessionManager::new();
        let result = get_current_user("invalid-token", &sessions).await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Invalid or expired session");
    }
}

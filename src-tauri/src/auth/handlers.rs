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

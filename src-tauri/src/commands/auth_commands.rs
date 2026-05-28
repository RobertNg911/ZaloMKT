use crate::auth::{SessionManager, models::*};
use sqlx::SqlitePool;
use tauri::State;

#[tauri::command]
pub async fn login(
    pool: State<'_, SqlitePool>,
    sessions: State<'_, SessionManager>,
    username: String,
    password: String,
) -> Result<LoginResponse, String> {
    let req = LoginRequest { username, password };
    crate::auth::handlers::login(req, &pool, &sessions).await
}

#[tauri::command]
pub async fn logout(
    sessions: State<'_, SessionManager>,
    token: String,
) -> Result<(), String> {
    crate::auth::handlers::logout(&token, &sessions).await;
    Ok(())
}

#[tauri::command]
pub async fn get_current_user(
    sessions: State<'_, SessionManager>,
    token: String,
) -> Result<UserInfo, String> {
    crate::auth::handlers::get_current_user(&token, &sessions).await
}

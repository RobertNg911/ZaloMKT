use std::sync::Arc;
use tauri::State;
use sqlx::SqlitePool;
use crate::auth::SessionManager;
use crate::templates;
use crate::zalo::oauth::OAuthManager;

#[tauri::command]
pub async fn get_templates(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    tag: Option<String>,
) -> Result<Vec<templates::models::Template>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    templates::handler::get_templates(pool.inner(), tag.as_deref()).await
}

#[tauri::command]
pub async fn sync_templates(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    oauth_manager: State<'_, Arc<OAuthManager>>,
    token: String,
) -> Result<(Vec<templates::models::Template>, templates::models::SyncResult), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    templates::handler::sync_and_get_templates(pool.inner(), oauth_manager.inner().clone()).await
}

#[tauri::command]
pub async fn get_contact_lists(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
) -> Result<Vec<templates::models::ContactListInfo>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    templates::handler::get_contact_lists(pool.inner()).await
}

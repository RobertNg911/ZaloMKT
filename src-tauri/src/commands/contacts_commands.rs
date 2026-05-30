use tauri::State;
use sqlx::SqlitePool;
use crate::auth::SessionManager;
use crate::contacts::handler;
use crate::contacts::models::*;

#[tauri::command]
pub async fn preview_import(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    file_path: String,
    file_name: String,
) -> Result<PreviewData, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::preview_import(&pool, &file_path, &file_name).await
}

#[tauri::command]
pub async fn confirm_import(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    file_path: String,
    file_name: String,
    options: ImportOptions,
) -> Result<ImportResult, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::confirm_import(&pool, &file_path, &file_name, &options).await
}

#[tauri::command]
pub async fn get_contacts(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    search: Option<String>,
    page: Option<usize>,
) -> Result<(Vec<ContactRow>, usize), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::get_contacts(&pool, search, page.unwrap_or(1), 50).await
}

#[tauri::command]
pub async fn get_blacklist(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
) -> Result<Vec<BlacklistEntry>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::get_blacklist(&pool).await
}

#[tauri::command]
pub async fn add_to_blacklist(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    phone: String,
    reason: Option<String>,
) -> Result<(), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::add_to_blacklist(&pool, &phone, reason.as_deref()).await
}

#[tauri::command]
pub async fn remove_from_blacklist(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    phone: String,
) -> Result<(), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::remove_from_blacklist(&pool, &phone).await
}

#[tauri::command]
pub async fn import_blacklist_csv(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    file_path: String,
) -> Result<ImportResult, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::import_blacklist_csv(&pool, &file_path).await
}

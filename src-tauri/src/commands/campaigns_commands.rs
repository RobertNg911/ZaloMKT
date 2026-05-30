use std::sync::Arc;
use tauri::State;
use sqlx::SqlitePool;
use crate::auth::SessionManager;
use crate::campaigns;
use crate::zalo::oauth::OAuthManager;

#[tauri::command]
pub async fn compose_campaign(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    input: campaigns::models::CampaignComposeInput,
) -> Result<campaigns::models::Campaign, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    let result = campaigns::handler::compose_campaign(pool.inner(), input).await?;
    Ok(result.campaign)
}

#[tauri::command]
pub async fn start_sending(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    oauth_manager: State<'_, Arc<OAuthManager>>,
    token: String,
    campaign_id: i64,
) -> Result<(), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    campaigns::handler::start_campaign_send(
        pool.inner(),
        oauth_manager.inner().clone(),
        campaign_id,
    ).await
}

#[tauri::command]
pub async fn get_campaign_status(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    campaign_id: i64,
) -> Result<campaigns::models::Campaign, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    campaigns::handler::get_campaign(pool.inner(), campaign_id).await
}

#[tauri::command]
pub async fn get_campaign_list(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
) -> Result<Vec<campaigns::models::Campaign>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    campaigns::handler::get_campaign_list(pool.inner()).await
}

#[tauri::command]
pub async fn get_quota_info(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    oauth_manager: State<'_, Arc<OAuthManager>>,
    token: String,
    template_id: i64,
    contact_count: i64,
) -> Result<campaigns::models::QuotaInfo, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    campaigns::handler::get_quota_info(pool.inner(), oauth_manager.inner().clone(), template_id, contact_count).await
}

#[tauri::command]
pub async fn clone_campaign(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    input: crate::campaigns::models::CloneCampaignInput,
) -> Result<crate::campaigns::models::CloneCampaignResult, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    crate::campaigns::handler::clone_campaign(pool.inner(), input).await
}

#[tauri::command]
pub async fn resend_failed(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    input: crate::campaigns::models::ResendFailedInput,
) -> Result<crate::campaigns::models::CloneCampaignResult, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    crate::campaigns::handler::resend_failed_messages(pool.inner(), input).await
}

#[tauri::command]
pub async fn save_draft(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    input: crate::campaigns::models::DraftSaveInput,
) -> Result<crate::campaigns::models::Campaign, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    crate::campaigns::handler::save_draft(pool.inner(), input).await
}

#[tauri::command]
pub async fn get_drafts(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
) -> Result<Vec<crate::campaigns::models::Campaign>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    crate::campaigns::handler::get_drafts(pool.inner()).await
}

#[tauri::command]
pub async fn resume_draft(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    campaign_id: i64,
) -> Result<(crate::campaigns::models::Campaign, Option<serde_json::Value>), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    crate::campaigns::handler::resume_draft(pool.inner(), campaign_id).await
}

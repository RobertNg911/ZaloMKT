use std::sync::Arc;
use tauri::State;
use sqlx::SqlitePool;
use crate::auth::SessionManager;
use crate::dashboard;
use crate::zalo::oauth::OAuthManager;

/// Get aggregate dashboard statistics.
#[tauri::command]
pub async fn get_dashboard_stats(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
) -> Result<dashboard::models::DashboardStats, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    dashboard::handler::get_dashboard_stats(pool.inner()).await
}

/// Get delivery trend time-series data for the specified date range.
///
/// `date_range` should be "-7 days", "-30 days", or "0" for all time.
#[tauri::command]
pub async fn get_delivery_trend(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    date_range: String,
) -> Result<Vec<dashboard::models::DeliveryTrendPoint>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    dashboard::handler::get_delivery_trend(pool.inner(), &date_range).await
}

/// Get filtered campaign list.
#[tauri::command]
pub async fn get_filtered_campaigns(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    filters: dashboard::models::CampaignFilters,
) -> Result<Vec<crate::campaigns::models::Campaign>, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    dashboard::handler::get_filtered_campaigns(pool.inner(), &filters).await
}

/// Export filtered campaigns as CSV.
#[tauri::command]
pub async fn export_campaigns_csv(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    filters: dashboard::models::CampaignFilters,
) -> Result<String, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    dashboard::handler::export_campaigns_csv(pool.inner(), &filters).await
}

/// Export messages as CSV, optionally filtered by campaign_id.
#[tauri::command]
pub async fn export_messages_csv(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    campaign_id: Option<i64>,
) -> Result<String, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    dashboard::handler::export_messages_csv(pool.inner(), campaign_id).await
}

/// Get daily quota usage estimate.
#[tauri::command]
pub async fn get_daily_quota(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    oauth_manager: State<'_, Arc<OAuthManager>>,
    token: String,
) -> Result<dashboard::models::DailyQuota, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    dashboard::handler::get_daily_quota(pool.inner(), oauth_manager.inner()).await
}

/// Get yesterday's message report rate for quality monitoring.
#[tauri::command]
pub async fn get_yesterday_report_rate(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
) -> Result<dashboard::models::ReportRate, String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    dashboard::handler::get_yesterday_report_rate(pool.inner()).await
}

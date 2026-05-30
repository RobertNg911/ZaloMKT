mod db;
mod auth;
mod commands;
mod contacts;
mod templates;
mod campaigns;
mod dashboard;
mod webhook;
mod zalo;
mod scheduler;
mod tray;

use std::sync::Arc;
use tauri::Manager;
use auth::SessionManager;
use zalo::oauth::OAuthManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_handle = app.handle().clone();
            let app_handle2 = app_handle.clone();
            let app_handle3 = app_handle.clone();
            let app_handle4 = app.handle().clone();

            // Initialize database and run migrations
            tauri::async_runtime::block_on(async move {
                match db::init_db(&app_handle).await {
                    Ok(pool) => {
                        log::info!("Database initialized successfully");
                        if let Err(e) = db::run_migrations(&pool).await {
                            log::error!("Failed to run migrations: {}", e);
                        } else {
                            log::info!("Migrations completed successfully");
                        }
                        app_handle.manage(pool);
                    }
                    Err(e) => {
                        log::error!("Failed to initialize database: {}", e);
                    }
                }
            });

            // Seed default admin user if no users exist
            tauri::async_runtime::block_on(async {
                let pool = app_handle2.state::<sqlx::SqlitePool>();
                seed_admin_user(&pool).await;
            });

            // Create session manager and manage as Tauri state
            let session_manager = SessionManager::new();
            app.manage(session_manager);

            // Initialize OAuth manager
            tauri::async_runtime::block_on(async {
                let pool = app_handle3.state::<sqlx::SqlitePool>();

                let app_id = std::env::var("ZALO_APP_ID")
                    .unwrap_or_else(|_| {
                        log::warn!("ZALO_APP_ID not set. OAuth flow will fail until configured.");
                        String::new()
                    });
                let secret_key = std::env::var("ZALO_SECRET_KEY")
                    .unwrap_or_else(|_| {
                        log::warn!("ZALO_SECRET_KEY not set. OAuth flow will fail until configured.");
                        String::new()
                    });

                match OAuthManager::new(pool.inner().clone(), app_id, secret_key).await {
                    Ok(manager) => {
                        let manager = Arc::new(manager);
                        app.manage(manager.clone());

                        // Start the token refresh scheduler in background
                        let scheduler_manager = manager.clone();
                        tokio::spawn(async move {
                            // Wait a moment for app to stabilize
                            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                            log::info!("Starting token refresh scheduler");
                            scheduler::token_refresh::start_token_refresh_scheduler(scheduler_manager);
                        });

                        // Start the campaign scheduler in background
                        let campaign_pool = app_handle3.state::<sqlx::SqlitePool>();
                        let campaign_pool = campaign_pool.inner().clone();
                        let campaign_oa = manager.clone();
                        tokio::spawn(async move {
                            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
                            log::info!("Starting campaign scheduler");
                            scheduler::campaign_scheduler::start_campaign_scheduler(campaign_pool, campaign_oa);
                        });

                        log::info!("OAuth manager initialized successfully");
                    }
                    Err(e) => {
                        log::error!("Failed to initialize OAuth manager: {}", e);
                    }
                }
            });

            // Start the webhook server in background
            let webhook_pool = app_handle4.state::<sqlx::SqlitePool>();
            let webhook_pool = webhook_pool.inner().clone();
            std::thread::spawn(move || {
                // Small delay so the app fully initializes
                std::thread::sleep(std::time::Duration::from_secs(2));
                webhook::server::start_webhook_server(webhook_pool);
            });

            // Setup system tray
            if let Err(e) = tray::setup_system_tray(app) {
                log::error!("Failed to setup system tray: {}", e);
            }

            // Minimize to tray on window close
            if let Some(window) = app.get_webview_window("main") {
                let app_handle_tray = app.handle().clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        log::info!("Window close requested, minimizing to tray");

                        // Get the window to hide it
                        if let Some(w) = app_handle_tray.get_webview_window("main") {
                            let _ = w.hide();
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth_commands::login,
            commands::auth_commands::logout,
            commands::auth_commands::get_current_user,
            commands::zalo_commands::connect_oa,
            commands::zalo_commands::get_oauth_status,
            commands::zalo_commands::refresh_oauth_token,
            commands::zalo_commands::disconnect_oa,
            commands::zalo_commands::get_scheduler_logs,
            commands::contacts_commands::preview_import,
            commands::contacts_commands::confirm_import,
            commands::contacts_commands::get_contacts,
            commands::contacts_commands::get_blacklist,
            commands::contacts_commands::add_to_blacklist,
            commands::contacts_commands::remove_from_blacklist,
            commands::contacts_commands::import_blacklist_csv,
            commands::templates_commands::get_templates,
            commands::templates_commands::sync_templates,
            commands::templates_commands::get_contact_lists,
            commands::webhook_commands::start_webhook_server,
            commands::webhook_commands::get_webhook_events,
            commands::webhook_commands::get_campaign_messages,
            commands::campaigns_commands::compose_campaign,
            commands::campaigns_commands::start_sending,
            commands::campaigns_commands::get_campaign_status,
            commands::campaigns_commands::get_campaign_list,
            commands::campaigns_commands::get_quota_info,
            commands::campaigns_commands::clone_campaign,
            commands::campaigns_commands::resend_failed,
            commands::campaigns_commands::save_draft,
            commands::campaigns_commands::get_drafts,
            commands::campaigns_commands::resume_draft,
            commands::dashboard_commands::get_dashboard_stats,
            commands::dashboard_commands::get_delivery_trend,
            commands::dashboard_commands::get_filtered_campaigns,
            commands::dashboard_commands::export_campaigns_csv,
            commands::dashboard_commands::export_messages_csv,
            commands::dashboard_commands::get_daily_quota,
            commands::dashboard_commands::get_yesterday_report_rate,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Seed the default admin user if the users table is empty
async fn seed_admin_user(pool: &sqlx::SqlitePool) {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .unwrap_or((0,));

    if count.0 == 0 {
        let password_hash = auth::handlers::hash_password("admin123")
            .await
            .unwrap_or_else(|_| {
                // Fallback: use a simple hash if bcrypt fails
                "$2b$12$LJ3m4ys3Lg8YOBGJfOHNI.Nx0Zxr3B5M7Yx0V5a1K3fR5v8s8j3S".to_string()
            });

        match sqlx::query(
            "INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?)",
        )
        .bind("admin")
        .bind(&password_hash)
        .bind("admin")
        .execute(pool)
        .await
        {
            Ok(_) => log::info!("Default admin user seeded (admin/admin123)"),
            Err(e) => log::error!("Failed to seed admin user: {}", e),
        }
    } else {
        log::info!("Users table already populated, skipping seed");
    }
}

pub fn get_app_data_dir() -> Option<std::path::PathBuf> {
    dirs::data_dir().map(|d| d.join("com.zalomkt.app"))
}

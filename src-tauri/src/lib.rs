mod db;
mod auth;
mod commands;

use tauri::Manager;
use auth::SessionManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let app_handle = app.handle().clone();
            let app_handle2 = app_handle.clone();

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

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth_commands::login,
            commands::auth_commands::logout,
            commands::auth_commands::get_current_user,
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

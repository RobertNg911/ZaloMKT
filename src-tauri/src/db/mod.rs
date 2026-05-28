use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;
use std::path::PathBuf;
use tauri::AppHandle;
use tauri::Manager;

/// Get the database file path in the app data directory
pub fn get_db_path(app_handle: &AppHandle) -> PathBuf {
    let app_dir = app_handle
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| {
            dirs::data_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("com.zalomkt.app")
        });
    std::fs::create_dir_all(&app_dir).ok();
    app_dir.join("zalomkt.db")
}

/// Initialize the SQLite database file, creating it if it doesn't exist
pub async fn init_db(app_handle: &AppHandle) -> Result<SqlitePool, sqlx::Error> {
    let db_path = get_db_path(app_handle);
    let db_url = format!("sqlite:{}?mode=rwc", db_path.display());
    log::info!("Database path: {}", db_path.display());

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    // Enable WAL mode for better concurrent access
    sqlx::query("PRAGMA journal_mode=WAL")
        .execute(&pool)
        .await?;

    // Enable foreign keys
    sqlx::query("PRAGMA foreign_keys=ON")
        .execute(&pool)
        .await?;

    Ok(pool)
}

/// Initialize an in-memory SQLite database (for testing)
pub async fn init_db_in_memory() -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;

    sqlx::query("PRAGMA journal_mode=WAL")
        .execute(&pool)
        .await?;

    sqlx::query("PRAGMA foreign_keys=ON")
        .execute(&pool)
        .await?;

    Ok(pool)
}

/// Run SQLx migrations on the database
pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::migrate!("src/db/migrations").run(pool).await?;
    Ok(())
}

/// Log a scheduler event to the scheduler_log table
pub async fn log_scheduler_event_with_pool(
    pool: &SqlitePool,
    action: &str,
    details: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO scheduler_log (action, details) VALUES (?, ?)")
        .bind(action)
        .bind(details)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::Row;

    /// Helper: initialize in-memory DB and run migrations
    async fn setup() -> SqlitePool {
        let pool = init_db_in_memory().await.unwrap();
        run_migrations(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_migration_creates_all_tables() {
        let pool = setup().await;

        // Verify all expected tables exist
        let tables = vec![
            "users",
            "oa_credentials",
            "templates",
            "campaigns",
            "contacts",
            "campaign_contacts",
            "messages",
            "webhook_events",
            "scheduler_log",
        ];

        for table in &tables {
            let row = sqlx::query(
                "SELECT count(*) as cnt FROM sqlite_master WHERE type='table' AND name=?",
            )
            .bind(table)
            .fetch_one(&pool)
            .await
            .unwrap();

            let count: i64 = row.get("cnt");
            assert_eq!(count, 1, "Table '{}' should exist", table);
        }
    }

    #[tokio::test]
    async fn test_users_table_constraints() {
        let pool = setup().await;

        // Verify UNIQUE constraint on username
        sqlx::query(
            "INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?)",
        )
        .bind("admin")
        .bind("hash1")
        .bind("admin")
        .execute(&pool)
        .await
        .unwrap();

        let result = sqlx::query(
            "INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?)",
        )
        .bind("admin")
        .bind("hash2")
        .bind("admin")
        .execute(&pool)
        .await;

        assert!(result.is_err(), "Duplicate username should be rejected");
    }

    #[tokio::test]
    async fn test_contacts_table_constraints() {
        let pool = setup().await;

        // Verify UNIQUE constraint on phone
        sqlx::query("INSERT INTO contacts (phone, name) VALUES (?, ?)")
            .bind("84900000001")
            .bind("Test User")
            .execute(&pool)
            .await
            .unwrap();

        let result = sqlx::query("INSERT INTO contacts (phone, name) VALUES (?, ?)")
            .bind("84900000001")
            .bind("Another User")
            .execute(&pool)
            .await;

        assert!(result.is_err(), "Duplicate phone should be rejected");
    }

    #[tokio::test]
    async fn test_campaign_contacts_unique_constraint() {
        let pool = setup().await;

        // Insert prerequisite data
        sqlx::query("INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?)")
            .bind("admin")
            .bind("hash")
            .bind("admin")
            .execute(&pool)
            .await
            .unwrap();

        sqlx::query("INSERT INTO contacts (phone, name) VALUES (?, ?)")
            .bind("84900000001")
            .bind("Test User")
            .execute(&pool)
            .await
            .unwrap();

        sqlx::query("INSERT INTO campaigns (name, created_by) VALUES (?, ?)")
            .bind("Test Campaign")
            .bind(1i64)
            .execute(&pool)
            .await
            .unwrap();

        // Insert campaign_contact
        sqlx::query("INSERT INTO campaign_contacts (campaign_id, contact_id) VALUES (?, ?)")
            .bind(1i64)
            .bind(1i64)
            .execute(&pool)
            .await
            .unwrap();

        // Duplicate should be rejected
        let result =
            sqlx::query("INSERT INTO campaign_contacts (campaign_id, contact_id) VALUES (?, ?)")
                .bind(1i64)
                .bind(1i64)
                .execute(&pool)
                .await;

        assert!(
            result.is_err(),
            "Duplicate campaign_contact should be rejected"
        );
    }

    #[tokio::test]
    async fn test_messages_table_indexes_exist() {
        let pool = setup().await;

        // Use PRAGMA index_list to verify indexes exist
        let indexes = vec!["idx_messages_status", "idx_messages_campaign", "idx_messages_msg_id"];

        for index_name in &indexes {
            let row = sqlx::query(
                "SELECT count(*) as cnt FROM sqlite_master WHERE type='index' AND name=?",
            )
            .bind(index_name)
            .fetch_one(&pool)
            .await
            .unwrap();

            let count: i64 = row.get("cnt");
            assert_eq!(count, 1, "Index '{}' should exist", index_name);
        }
    }

    #[tokio::test]
    async fn test_webhook_events_index_exists() {
        let pool = setup().await;

        let row = sqlx::query(
            "SELECT count(*) as cnt FROM sqlite_master WHERE type='index' AND name='idx_webhook_msg_id'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();

        let count: i64 = row.get("cnt");
        assert_eq!(count, 1, "Index idx_webhook_msg_id should exist");
    }

    #[tokio::test]
    async fn test_messages_table_columns() {
        let pool = setup().await;

        // Verify messages table has expected columns
        let row = sqlx::query("PRAGMA table_info('messages')")
            .fetch_all(&pool)
            .await
            .unwrap();

        let column_names: Vec<String> = row
            .iter()
            .map(|r| r.get::<String, _>("name"))
            .collect();

        assert!(column_names.contains(&"id".to_string()));
        assert!(column_names.contains(&"campaign_id".to_string()));
        assert!(column_names.contains(&"contact_id".to_string()));
        assert!(column_names.contains(&"phone".to_string()));
        assert!(column_names.contains(&"template_id".to_string()));
        assert!(column_names.contains(&"template_data".to_string()));
        assert!(column_names.contains(&"msg_id".to_string()));
        assert!(column_names.contains(&"status".to_string()));
        assert!(column_names.contains(&"error_code".to_string()));
        assert!(column_names.contains(&"error_message".to_string()));
        assert!(column_names.contains(&"attempt_count".to_string()));
        assert!(column_names.contains(&"sent_at".to_string()));
        assert!(column_names.contains(&"delivered_at".to_string()));
        assert!(column_names.contains(&"quota_remaining".to_string()));
        assert!(column_names.contains(&"tracking_id".to_string()));
        assert!(column_names.contains(&"created_at".to_string()));
        assert!(column_names.contains(&"updated_at".to_string()));
    }
}

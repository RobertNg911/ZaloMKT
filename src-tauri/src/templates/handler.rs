use std::sync::Arc;
use sqlx::SqlitePool;
use super::models::*;
use crate::zalo::oauth::OAuthManager;

/// Query templates from the database, optionally filtered by tag
pub async fn get_templates(
    pool: &SqlitePool,
    tag: Option<&str>,
) -> Result<Vec<Template>, String> {
    // Stub: will fail tests until implemented
    let _ = (pool, tag);
    unimplemented!("get_templates not yet implemented")
}

/// Fetch from Zalo API, sync to DB, and return templates with sync result
pub async fn sync_and_get_templates(
    pool: &SqlitePool,
    oauth_manager: Arc<OAuthManager>,
) -> Result<(Vec<Template>, SyncResult), String> {
    // Stub: will fail tests until implemented
    let _ = (pool, oauth_manager);
    unimplemented!("sync_and_get_templates not yet implemented")
}

/// Get contact list information grouped by import batch (created_at)
pub async fn get_contact_lists(
    pool: &SqlitePool,
) -> Result<Vec<ContactListInfo>, String> {
    // Stub: will fail tests until implemented
    let _ = pool;
    unimplemented!("get_contact_lists not yet implemented")
}

/// Convert a TemplateRow (DB) to a Template (frontend), parsing params JSON
fn row_to_template(row: TemplateRow) -> Result<Template, String> {
    // Stub: will fail tests until implemented
    let _ = row;
    unimplemented!("row_to_template not yet implemented")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    async fn insert_test_template(
        pool: &SqlitePool,
        zalo_id: &str,
        name: &str,
        tag: &str,
        params: Option<&str>,
    ) {
        sqlx::query(
            "INSERT OR IGNORE INTO templates (zalo_template_id, name, tag, params) VALUES (?, ?, ?, ?)"
        )
        .bind(zalo_id)
        .bind(name)
        .bind(tag)
        .bind(params)
        .execute(pool)
        .await
        .unwrap();
    }

    #[test]
    fn test_get_templates_all() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            insert_test_template(&pool, "TPL001", "Order Confirmation", "transaction", None).await;
            insert_test_template(&pool, "TPL002", "CSKH Notice", "cskh", None).await;
            insert_test_template(&pool, "TPL003", "Promotion Alert", "promotion", None).await;

            let templates = get_templates(&pool, None).await.unwrap();
            assert_eq!(templates.len(), 3);
        });
    }

    #[test]
    fn test_get_templates_filtered_by_tag() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            insert_test_template(&pool, "TPL001", "Order Confirmation", "transaction", None).await;
            insert_test_template(&pool, "TPL002", "CSKH Notice", "cskh", None).await;
            insert_test_template(&pool, "TPL003", "Promotion Alert", "promotion", None).await;
            insert_test_template(&pool, "TPL004", "Feedback", "cskh", None).await;

            // Filter by cskh
            let templates = get_templates(&pool, Some("cskh")).await.unwrap();
            assert_eq!(templates.len(), 2);

            // Filter with no matches
            let templates = get_templates(&pool, Some("nonexistent")).await.unwrap();
            assert_eq!(templates.len(), 0);
        });
    }

    #[test]
    fn test_get_templates_empty_db() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            let templates = get_templates(&pool, None).await.unwrap();
            assert_eq!(templates.len(), 0);
        });
    }

    #[test]
    fn test_get_contact_lists_empty() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            let lists = get_contact_lists(&pool).await.unwrap();
            assert_eq!(lists.len(), 0);
        });
    }

    #[test]
    fn test_get_contact_lists_with_data() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            // Insert contacts with the same created_at to simulate one import
            sqlx::query(
                "INSERT INTO contacts (phone, name, created_at) VALUES (?, ?, ?)"
            )
            .bind("84900000001")
            .bind("Nguyen Van A")
            .bind("2026-01-15 10:00:00")
            .execute(&pool)
            .await
            .unwrap();

            sqlx::query(
                "INSERT INTO contacts (phone, name, created_at) VALUES (?, ?, ?)"
            )
            .bind("84900000002")
            .bind("Tran Thi B")
            .bind("2026-01-15 10:00:01")
            .execute(&pool)
            .await
            .unwrap();

            let lists = get_contact_lists(&pool).await.unwrap();
            assert_eq!(lists.len(), 1, "Should have one contact list group");
            let list = &lists[0];
            assert_eq!(list.contacts_count, 2);
        });
    }

    #[test]
    fn test_row_to_template_with_params() {
        let row = TemplateRow {
            id: 1,
            zalo_template_id: "TPL001".to_string(),
            name: "Test".to_string(),
            tag: Some("transaction".to_string()),
            template_type: Some("text".to_string()),
            params: Some(r#"[{"name":"customer_name","param_type":"string"}]"#.to_string()),
            preview_url: None,
            status: Some("active".to_string()),
            is_uid_template: Some(false),
            created_at: "2026-01-01".to_string(),
        };

        let template = row_to_template(row).unwrap();
        assert_eq!(template.params.len(), 1);
        assert_eq!(template.params[0].name, "customer_name");
    }

    #[test]
    fn test_row_to_template_empty_params() {
        let row = TemplateRow {
            id: 2,
            zalo_template_id: "TPL002".to_string(),
            name: "No Params".to_string(),
            tag: None,
            template_type: None,
            params: None,
            preview_url: None,
            status: None,
            is_uid_template: None,
            created_at: "2026-01-01".to_string(),
        };

        let template = row_to_template(row).unwrap();
        assert_eq!(template.params.len(), 0);
    }
}

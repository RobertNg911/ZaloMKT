use std::sync::Arc;
use sqlx::SqlitePool;
use crate::zalo::oauth::OAuthManager;
use super::models::ZaloTemplateItem;

/// Fetch templates from the Zalo API using the OAuth manager's token
pub async fn fetch_templates_from_zalo(
    oauth_manager: Arc<OAuthManager>,
) -> Result<Vec<ZaloTemplateItem>, String> {
    // Stub: will fail tests until implemented
    let _ = oauth_manager;
    unimplemented!("fetch_templates_from_zalo not yet implemented")
}

/// Parse the Zalo API response into a list of template items
fn parse_template_response(body: &str) -> Result<Vec<ZaloTemplateItem>, String> {
    // Stub: will fail tests until implemented
    let _ = body;
    unimplemented!("parse_template_response not yet implemented")
}

/// Insert or update templates in the database from Zalo API items
pub async fn sync_templates_to_db(
    pool: &SqlitePool,
    items: Vec<ZaloTemplateItem>,
    synced_at: &str,
) -> Result<usize, String> {
    // Stub: will fail tests until implemented
    let _ = (pool, items, synced_at);
    unimplemented!("sync_templates_to_db not yet implemented")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn create_test_item(template_id: &str, name: &str, tag: Option<&str>) -> ZaloTemplateItem {
        ZaloTemplateItem {
            template_id: Some(template_id.to_string()),
            template_name: Some(name.to_string()),
            tag: tag.map(|s| s.to_string()),
            template_type: Some("text".to_string()),
            params: None,
            preview_url: None,
            status: Some("active".to_string()),
            is_uid_template: Some(0),
        }
    }

    #[test]
    fn test_parse_template_response_success() {
        let json = r#"{
            "data": [
                {
                    "template_id": "TPL001",
                    "template_name": "Order Confirmation",
                    "tag": "transaction",
                    "template_type": "text",
                    "params": [],
                    "preview_url": "https://example.com/preview",
                    "status": "active",
                    "is_uid_template": 0
                }
            ],
            "error": null,
            "message": null
        }"#;

        let items = parse_template_response(json).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].template_id, Some("TPL001".to_string()));
    }

    #[test]
    fn test_parse_template_response_error() {
        let json = r#"{
            "data": null,
            "error": -201,
            "message": "Invalid access token"
        }"#;

        let result = parse_template_response(json);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("-201"));
    }

    #[test]
    fn test_parse_template_response_empty() {
        let json = r#"{
            "data": [],
            "error": null,
            "message": null
        }"#;

        let items = parse_template_response(json).unwrap();
        assert_eq!(items.len(), 0);
    }

    #[test]
    fn test_parse_template_response_null_data() {
        let json = r#"{
            "error": null,
            "message": null,
            "data": null
        }"#;

        let result = parse_template_response(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_sync_templates_to_db_inserts_new() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            let items = vec![
                create_test_item("TPL001", "Order Confirmation", Some("transaction")),
                create_test_item("TPL002", "CSKH Notice", Some("cskh")),
                create_test_item("TPL003", "Promotion Alert", Some("promotion")),
            ];

            let count = sync_templates_to_db(&pool, items, "2026-01-15T10:00:00Z").await.unwrap();
            assert_eq!(count, 3, "Should have inserted 3 new templates");
        });
    }

    #[test]
    fn test_sync_templates_to_db_skips_existing() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            // Insert one template first
            sqlx::query(
                "INSERT INTO templates (zalo_template_id, name, tag) VALUES (?, ?, ?)"
            )
            .bind("TPL001")
            .bind("Existing Template")
            .bind("transaction")
            .execute(&pool)
            .await
            .unwrap();

            let items = vec![
                create_test_item("TPL001", "Updated Name", Some("cskh")),
                create_test_item("TPL002", "New Template", Some("promotion")),
            ];

            let count = sync_templates_to_db(&pool, items, "2026-01-15T10:00:00Z").await.unwrap();
            // Only TPL002 should be new
            assert_eq!(count, 1, "Should have inserted only 1 new template");
        });
    }

    #[test]
    fn test_sync_templates_to_db_empty_batch() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            let count = sync_templates_to_db(&pool, vec![], "2026-01-15T10:00:00Z").await.unwrap();
            assert_eq!(count, 0);
        });
    }
}

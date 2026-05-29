use std::sync::Arc;
use sqlx::SqlitePool;
use crate::zalo::oauth::OAuthManager;
use super::models::{ZaloTemplateItem, ZaloTemplateApiResponse};

/// Fetch templates from the Zalo API using the OAuth manager's token
pub async fn fetch_templates_from_zalo(
    oauth_manager: Arc<OAuthManager>,
) -> Result<Vec<ZaloTemplateItem>, String> {
    let token = oauth_manager.ensure_valid_token().await?;

    let client = reqwest::Client::new();
    let response = client
        .get("https://openapi.zalo.me/v3.0/oa/message/template")
        .header("access_token", &token)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch templates: {}", e))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("Failed to read template response: {}", e))?;

    // Check for token error (-201) and retry once (same pattern as api_client.rs)
    if status.as_u16() == 401 || body.contains("-201") {
        log::info!("Token rejected during template fetch, attempting refresh and retry");
        let token = oauth_manager.ensure_valid_token().await?;

        let response2 = client
            .get("https://openapi.zalo.me/v3.0/oa/message/template")
            .header("access_token", &token)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch templates on retry: {}", e))?;

        let body2 = response2
            .text()
            .await
            .map_err(|e| format!("Failed to read template retry response: {}", e))?;

        return parse_template_response(&body2);
    }

    parse_template_response(&body)
}

/// Parse the Zalo API response into a list of template items
fn parse_template_response(body: &str) -> Result<Vec<ZaloTemplateItem>, String> {
    let response: ZaloTemplateApiResponse = serde_json::from_str(body)
        .map_err(|e| format!("Failed to parse template response: {} - body: {}", e, body))?;

    match response.data {
        Some(items) => Ok(items),
        None => Err(format!(
            "Template API error: {:?} - {:?}",
            response.error, response.message
        )),
    }
}

/// Insert or update templates in the database from Zalo API items.
/// Uses INSERT OR IGNORE to skip existing templates (by zalo_template_id UNIQUE constraint).
/// Returns the number of new templates inserted.
pub async fn sync_templates_to_db(
    pool: &SqlitePool,
    items: Vec<ZaloTemplateItem>,
    synced_at: &str,
) -> Result<usize, String> {
    let mut count = 0usize;

    for item in &items {
        let template_id = item.template_id.as_deref().unwrap_or("");
        let name = item.template_name.as_deref().unwrap_or("Unknown");
        let tag = item.tag.as_deref();
        let template_type = item.template_type.as_deref();
        let preview_url = item.preview_url.as_deref();
        let status = item.status.as_deref();

        // Convert params to JSON string
        let params_json = item.params.as_ref().map(|params| {
            serde_json::to_string(params).unwrap_or_else(|_| "[]".to_string())
        });

        let is_uid = item.is_uid_template.unwrap_or(0);

        let result = sqlx::query(
            "INSERT OR IGNORE INTO templates (zalo_template_id, name, tag, template_type, params, preview_url, status, is_uid_template) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(template_id)
        .bind(name)
        .bind(tag)
        .bind(template_type)
        .bind(&params_json)
        .bind(preview_url)
        .bind(status)
        .bind(is_uid)
        .execute(pool)
        .await
        .map_err(|e| format!("DB insert error: {}", e))?;

        if result.rows_affected() > 0 {
            count += 1;
        }
    }

    // Update sync metadata
    sqlx::query(
        "INSERT OR REPLACE INTO sync_metadata (key, value, updated_at) VALUES ('templates_last_synced_at', ?, datetime('now'))"
    )
    .bind(synced_at)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to update sync metadata: {}", e))?;

    Ok(count)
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

            // Verify rows in DB
            let rows: Vec<(i64, String, String)> = sqlx::query_as(
                "SELECT id, zalo_template_id, name FROM templates ORDER BY zalo_template_id"
            )
            .fetch_all(&pool)
            .await
            .unwrap();

            assert_eq!(rows.len(), 3);
            assert_eq!(rows[0].1, "TPL001");
            assert_eq!(rows[1].1, "TPL002");
            assert_eq!(rows[2].1, "TPL003");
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
            // Only TPL002 should be new - TPL001 was ignored due to UNIQUE constraint
            assert_eq!(count, 1, "Should have inserted only 1 new template");

            // Verify TPL001 was NOT updated (INSERT OR IGNORE keeps original)
            let row: (String,) = sqlx::query_as(
                "SELECT name FROM templates WHERE zalo_template_id = ?"
            )
            .bind("TPL001")
            .fetch_one(&pool)
            .await
            .unwrap();

            assert_eq!(
                row.0, "Existing Template",
                "INSERT OR IGNORE should keep original name"
            );
        });
    }

    #[test]
    fn test_sync_templates_to_db_handles_params_json() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            let item = ZaloTemplateItem {
                template_id: Some("TPL001".to_string()),
                template_name: Some("With Params".to_string()),
                tag: Some("transaction".to_string()),
                template_type: Some("text".to_string()),
                params: Some(vec![
                    super::super::models::ZaloTemplateParamResponse {
                        name: Some("customer_name".to_string()),
                        param_type: Some("string".to_string()),
                        desc: Some("Tên khách hàng".to_string()),
                        optional: Some(false),
                    },
                ]),
                preview_url: Some("https://example.com/preview".to_string()),
                status: Some("active".to_string()),
                is_uid_template: Some(0),
            };

            let count = sync_templates_to_db(&pool, vec![item], "2026-01-15T10:00:00Z")
                .await
                .unwrap();
            assert_eq!(count, 1);

            // Verify params were stored as JSON
            let row: (String,) = sqlx::query_as(
                "SELECT params FROM templates WHERE zalo_template_id = ?"
            )
            .bind("TPL001")
            .fetch_one(&pool)
            .await
            .unwrap();

            assert!(row.0.contains("customer_name"));
            assert!(row.0.contains("Tên khách hàng"));
        });
    }

    #[test]
    fn test_sync_templates_to_db_empty_batch() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            let count = sync_templates_to_db(&pool, vec![], "2026-01-15T10:00:00Z")
                .await
                .unwrap();
            assert_eq!(count, 0);
        });
    }
}

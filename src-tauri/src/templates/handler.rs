use std::sync::Arc;
use sqlx::SqlitePool;
use super::models::*;
use super::sync;
use crate::zalo::oauth::OAuthManager;

/// Query templates from the database, optionally filtered by tag
pub async fn get_templates(
    pool: &SqlitePool,
    tag: Option<&str>,
) -> Result<Vec<Template>, String> {
    let rows: Vec<TemplateRow> = if let Some(tag_val) = tag {
        sqlx::query_as::<_, TemplateRow>(
            "SELECT id, zalo_template_id, name, tag, template_type, params, preview_url, status, is_uid_template, created_at FROM templates WHERE tag = ? ORDER BY name"
        )
        .bind(tag_val)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?
    } else {
        sqlx::query_as::<_, TemplateRow>(
            "SELECT id, zalo_template_id, name, tag, template_type, params, preview_url, status, is_uid_template, created_at FROM templates ORDER BY name"
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?
    };

    // Convert TemplateRow to Template (parse params JSON)
    rows.into_iter().map(|row| row_to_template(row)).collect()
}

/// Fetch from Zalo API, sync to DB, and return templates with sync result
pub async fn sync_and_get_templates(
    pool: &SqlitePool,
    oauth_manager: Arc<OAuthManager>,
) -> Result<(Vec<Template>, SyncResult), String> {
    let synced_at = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

    let items = sync::fetch_templates_from_zalo(oauth_manager).await?;
    let count = sync::sync_templates_to_db(pool, items, &synced_at).await?;
    let templates = get_templates(pool, None).await?;

    Ok((
        templates,
        SyncResult {
            templates_count: count,
            synced_at,
        },
    ))
}

/// Get contact list information grouped by import batch (by created_at date)
pub async fn get_contact_lists(
    pool: &SqlitePool,
) -> Result<Vec<ContactListInfo>, String> {
    // Group contacts by the date portion of created_at, count per group
    #[derive(Debug, sqlx::FromRow)]
    struct ListGroup {
        created_at: String,
        cnt: i64,
    }

    let groups: Vec<ListGroup> = sqlx::query_as(
        "SELECT DATE(created_at) as created_at, COUNT(*) as cnt FROM contacts WHERE is_blacklisted = 0 GROUP BY DATE(created_at) ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    let mut lists = Vec::new();

    for group in groups {
        // Get first contact in this batch for sample data
        #[derive(Debug, sqlx::FromRow)]
        struct SampleContact {
            phone: String,
            name: Option<String>,
            custom_fields: Option<String>,
        }

        let sample: Option<SampleContact> = sqlx::query_as(
            "SELECT phone, name, custom_fields FROM contacts WHERE is_blacklisted = 0 AND DATE(created_at) = ? ORDER BY id LIMIT 1"
        )
        .bind(&group.created_at)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?;

        let (headers, sample_row) = if let Some(s) = sample {
            let mut headers = vec!["Phone".to_string(), "Name".to_string()];
            let mut row = vec![s.phone, s.name.unwrap_or_default()];

            // Parse custom_fields JSON for additional columns
            if let Some(cf) = s.custom_fields {
                if let Ok(fields) = serde_json::from_str::<serde_json::Value>(&cf) {
                    if let Some(obj) = fields.as_object() {
                        for (key, value) in obj {
                            headers.push(key.clone());
                            row.push(value.as_str().unwrap_or("").to_string());
                        }
                    }
                }
            }

            (headers, row)
        } else {
            (vec!["Phone".to_string()], vec!["".to_string()])
        };

        let name = format!("Import {}", group.created_at);

        lists.push(ContactListInfo {
            name,
            contacts_count: group.cnt,
            sample_row,
            headers,
        });
    }

    Ok(lists)
}

/// Convert a TemplateRow (DB) to a Template (frontend), parsing params JSON
fn row_to_template(row: TemplateRow) -> Result<Template, String> {
    let params: Vec<TemplateParam> = match row.params {
        Some(json_str) if !json_str.is_empty() => {
            serde_json::from_str(&json_str)
                .map_err(|e| format!("Failed to parse template params: {} - json: {}", e, json_str))?
        }
        _ => Vec::new(),
    };

    Ok(Template {
        id: row.id,
        zalo_template_id: row.zalo_template_id,
        name: row.name,
        tag: row.tag,
        template_type: row.template_type,
        params,
        preview_url: row.preview_url,
        status: row.status,
        is_uid_template: row.is_uid_template,
        created_at: row.created_at,
    })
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
            // Should be sorted by name
            assert_eq!(templates[0].name, "CSKH Notice");
            assert_eq!(templates[1].name, "Order Confirmation");
            assert_eq!(templates[2].name, "Promotion Alert");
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
            assert_eq!(templates[0].name, "CSKH Notice");
            assert_eq!(templates[1].name, "Feedback");

            // Filter by transaction
            let templates = get_templates(&pool, Some("transaction")).await.unwrap();
            assert_eq!(templates.len(), 1);
            assert_eq!(templates[0].name, "Order Confirmation");

            // Filter with no matches
            let templates = get_templates(&pool, Some("nonexistent")).await.unwrap();
            assert_eq!(templates.len(), 0);
        });
    }

    #[test]
    fn test_get_templates_parses_params() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            let params_json = r#"[
                {"name": "customer_name", "param_type": "string", "desc": "Tên khách hàng", "optional": false},
                {"name": "order_id", "param_type": "string", "desc": "Mã đơn hàng", "optional": false}
            ]"#;

            insert_test_template(
                &pool,
                "TPL001",
                "Order Confirmation",
                "transaction",
                Some(params_json),
            )
            .await;

            let templates = get_templates(&pool, None).await.unwrap();
            assert_eq!(templates.len(), 1);
            assert_eq!(templates[0].params.len(), 2);
            assert_eq!(templates[0].params[0].name, "customer_name");
            assert_eq!(
                templates[0].params[0].desc,
                Some("Tên khách hàng".to_string())
            );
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
                "INSERT INTO contacts (phone, name, custom_fields, created_at) VALUES (?, ?, ?, ?)"
            )
            .bind("84900000001")
            .bind("Nguyen Van A")
            .bind(r#"{"email": "a@example.com"}"#)
            .bind("2026-01-15 10:00:00")
            .execute(&pool)
            .await
            .unwrap();

            sqlx::query(
                "INSERT INTO contacts (phone, name, custom_fields, created_at) VALUES (?, ?, ?, ?)"
            )
            .bind("84900000002")
            .bind("Tran Thi B")
            .bind(r#"{"email": "b@example.com"}"#)
            .bind("2026-01-15 10:00:01")
            .execute(&pool)
            .await
            .unwrap();

            let lists = get_contact_lists(&pool).await.unwrap();
            assert_eq!(lists.len(), 1, "Should have one contact list group");

            let list = &lists[0];
            assert_eq!(list.contacts_count, 2);
            // First contact (by id) should be the sample
            assert!(!list.sample_row.is_empty());
            assert_eq!(list.sample_row[0], "84900000001");
        });
    }

    #[test]
    fn test_get_contact_lists_multiple_groups() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();

            // Import batch 1
            sqlx::query(
                "INSERT INTO contacts (phone, name, created_at) VALUES (?, ?, ?)"
            )
            .bind("84900000001")
            .bind("User A")
            .bind("2026-01-15 10:00:00")
            .execute(&pool)
            .await
            .unwrap();

            // Import batch 2
            sqlx::query(
                "INSERT INTO contacts (phone, name, created_at) VALUES (?, ?, ?)"
            )
            .bind("84900000002")
            .bind("User B")
            .bind("2026-01-16 10:00:00")
            .execute(&pool)
            .await
            .unwrap();

            let lists = get_contact_lists(&pool).await.unwrap();
            assert_eq!(lists.len(), 2, "Should have two import groups");

            // Most recent first
            assert!(lists[0].name.contains("2026-01-16"));
            assert_eq!(lists[0].contacts_count, 1);
            assert!(lists[1].name.contains("2026-01-15"));
            assert_eq!(lists[1].contacts_count, 1);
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
            params: Some(
                r#"[{"name":"customer_name","param_type":"string"}]"#.to_string(),
            ),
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

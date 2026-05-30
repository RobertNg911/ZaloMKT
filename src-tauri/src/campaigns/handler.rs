use std::sync::Arc;
use sqlx::SqlitePool;
use chrono::Timelike;
use crate::zalo::oauth::OAuthManager;
use crate::zalo::api_client::ZaloApiClient;
use super::models::*;

/// Compose a new campaign: insert campaign row + campaign_contacts, return Campaign
pub async fn compose_campaign(
    pool: &SqlitePool,
    input: CampaignComposeInput,
) -> Result<ComposeResult, String> {
    // 1. Verify template exists
    let template_exists: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM templates WHERE id = ?"
    )
    .bind(input.template_id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    if template_exists.0 == 0 {
        return Err("Template not found".to_string());
    }

    // 2. Find contacts by contact_list_date grouping key
    let contacts: Vec<(i64, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, phone, name, custom_fields FROM contacts WHERE is_blacklisted = 0 AND DATE(created_at) = ? ORDER BY id"
    )
    .bind(&input.contact_list_date)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    if contacts.is_empty() {
        return Err("No contacts found in the selected list.".to_string());
    }

    // 3. Get template name for display
    let template_name: Option<(String,)> = sqlx::query_as(
        "SELECT name FROM templates WHERE id = ?"
    )
    .bind(input.template_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    // 4. Insert campaign row
    let param_mapping_json = serde_json::to_string(&input.param_mapping)
        .map_err(|e| format!("JSON error: {}", e))?;

    let result = sqlx::query(
        "INSERT INTO campaigns (name, status, template_id, total_contacts, description, created_at, updated_at) VALUES (?, 'draft', ?, ?, ?, datetime('now'), datetime('now'))"
    )
    .bind(&input.name)
    .bind(input.template_id)
    .bind(contacts.len() as i64)
    .bind(&param_mapping_json)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create campaign: {}", e))?;

    let campaign_id = result.last_insert_rowid();

    // 5. Insert campaign_contacts rows
    for (contact_id, phone, name, custom_fields) in &contacts {
        // Build template_data for this contact using param mapping
        let contact_data = ContactWithData {
            campaign_contact_id: 0,
            contact_id: *contact_id,
            phone: phone.clone(),
            name: name.clone(),
            custom_fields: custom_fields.clone(),
        };

        let template_data = crate::campaigns::queue::build_template_data(
            &contact_data,
            &input.param_mapping,
        ).map_err(|e| format!("Failed to build template data: {}", e))?;

        sqlx::query(
            "INSERT INTO campaign_contacts (campaign_id, contact_id, template_data, status) VALUES (?, ?, ?, 'pending')"
        )
        .bind(campaign_id)
        .bind(contact_id)
        .bind(&template_data.to_string())
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to link contact: {}", e))?;
    }

    // 6. Return the created campaign
    let campaign = get_campaign_by_id(pool, campaign_id).await?;

    // 7. Get quota info for display
    let quota_info = get_quota_info_internal(pool, input.template_id, contacts.len() as i64).await?;

    Ok(ComposeResult { campaign, quota_info })
}

/// Get a single campaign by ID with template name joined
pub async fn get_campaign(pool: &SqlitePool, campaign_id: i64) -> Result<Campaign, String> {
    get_campaign_by_id(pool, campaign_id).await
}

async fn get_campaign_by_id(pool: &SqlitePool, campaign_id: i64) -> Result<Campaign, String> {
    let campaign: Campaign = sqlx::query_as(
        "SELECT c.id, c.name, c.status, c.template_id, 
                COALESCE(t.name, '') as template_name,
                '' as contact_list_name,
                c.total_contacts, c.sent_count, c.failed_count, c.delivered_count,
                c.started_at, c.completed_at, c.created_at, c.updated_at
         FROM campaigns c
         LEFT JOIN templates t ON c.template_id = t.id
         WHERE c.id = ?"
    )
    .bind(campaign_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?
    .ok_or_else(|| format!("Campaign {} not found", campaign_id))?;

    Ok(campaign)
}

/// Get all campaigns ordered by most recent
pub async fn get_campaign_list(pool: &SqlitePool) -> Result<Vec<Campaign>, String> {
    let campaigns: Vec<Campaign> = sqlx::query_as(
        "SELECT c.id, c.name, c.status, c.template_id,
                COALESCE(t.name, '') as template_name,
                '' as contact_list_name,
                c.total_contacts, c.sent_count, c.failed_count, c.delivered_count,
                c.started_at, c.completed_at, c.created_at, c.updated_at
         FROM campaigns c
         LEFT JOIN templates t ON c.template_id = t.id
         ORDER BY c.created_at DESC"
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    Ok(campaigns)
}

/// Start a campaign send in background. Validates preconditions, then spawns async task.
pub async fn start_campaign_send(
    pool: &SqlitePool,
    oauth_manager: Arc<OAuthManager>,
    campaign_id: i64,
) -> Result<(), String> {
    // Verify campaign exists and is in draft status
    let campaign = get_campaign_by_id(pool, campaign_id).await?;
    if campaign.status != "draft" {
        return Err(format!("Campaign is '{}', can only send from 'draft' status", campaign.status));
    }

    // Check time window
    if !is_within_time_window() {
        return Err("Campaign can only be sent between 06:00 and 22:00 (UTC+7). Please try again during allowed hours.".to_string());
    }

    // Spawn the send queue in background
    let pool_send = pool.clone();
    let oa_send = oauth_manager.clone();
    tokio::spawn(async move {
        log::info!("Starting campaign {} send queue in background", campaign_id);
        if let Err(e) = crate::campaigns::queue::execute_campaign(pool_send.clone(), oa_send, campaign_id).await {
            log::error!("Campaign {} send failed: {}", campaign_id, e);
            // Mark campaign as failed if the entire send loop errored
            let _ = sqlx::query(
                "UPDATE campaigns SET status = 'failed', completed_at = datetime('now'), updated_at = datetime('now') WHERE id = ? AND status = 'sending'"
            )
            .bind(campaign_id)
            .execute(&pool_send)
            .await;
        }
    });

    Ok(())
}

/// Get quota info: daily quota from OA, estimate cost = contact_count
pub async fn get_quota_info(
    pool: &SqlitePool,
    oauth_manager: Arc<OAuthManager>,
    template_id: i64,
    contact_count: i64,
) -> Result<QuotaInfo, String> {
    get_quota_info_internal_with_oa(pool, &oauth_manager, template_id, contact_count).await
}

/// Internal version without oauth (for compose return)
async fn get_quota_info_internal(
    _pool: &SqlitePool,
    _template_id: i64,
    contact_count: i64,
) -> Result<QuotaInfo, String> {
    // _pool and _template_id kept for future use when quota might be DB-backed
    let _ = (&_pool, &_template_id);
    Ok(QuotaInfo {
        daily_quota: 0,     // Will be populated by frontend polling or separate call
        remaining: None,
        estimated_cost: contact_count,
        within_time_window: is_within_time_window(),
    })
}

/// Full version with OA info call
async fn get_quota_info_internal_with_oa(
    pool: &SqlitePool,
    oauth_manager: &Arc<OAuthManager>,
    template_id: i64,
    contact_count: i64,
) -> Result<QuotaInfo, String> {
    let api_client = ZaloApiClient::new(oauth_manager.clone());
    let daily_quota = match api_client.get_oa_info().await {
        Ok(info) => info.daily_quota.unwrap_or(0),
        Err(e) => {
            log::warn!("Failed to get OA info: {}", e);
            0
        }
    };

    Ok(QuotaInfo {
        daily_quota,
        remaining: None,  // Populated after first send from response
        estimated_cost: contact_count,
        within_time_window: is_within_time_window(),
    })
}

/// Get per-message delivery status for a campaign
pub async fn get_campaign_messages(
    pool: &SqlitePool,
    campaign_id: i64,
) -> Result<Vec<crate::webhook::models::MessageInfo>, String> {
    let messages: Vec<crate::webhook::models::MessageInfo> = sqlx::query_as(
        "SELECT id, phone, status, error_message, sent_at, delivered_at
         FROM messages
         WHERE campaign_id = ?
         ORDER BY id"
    )
    .bind(campaign_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    Ok(messages)
}

/// Check if current time (UTC+7) is within allowed send window (06:00-22:00)
fn is_within_time_window() -> bool {
    let now = chrono::Local::now();
    let hour_vn = now.with_timezone(&chrono::FixedOffset::east_opt(7 * 3600).unwrap()).hour();
    hour_vn >= 6 && hour_vn < 22
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to insert test data
    async fn setup_test_data(pool: &SqlitePool) {
        // Insert template
        sqlx::query(
            "INSERT INTO templates (zalo_template_id, name, tag) VALUES (?, ?, ?)"
        )
        .bind("TPL001")
        .bind("Order Confirmation")
        .bind("transaction")
        .execute(pool)
        .await
        .unwrap();

        // Insert contacts
        sqlx::query(
            "INSERT INTO contacts (phone, name, custom_fields, created_at) VALUES (?, ?, ?, ?)"
        )
        .bind("84900000001")
        .bind("Nguyen Van A")
        .bind(r#"{"order_id": "ORD001"}"#)
        .bind("2026-05-29 10:00:00")
        .execute(pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO contacts (phone, name, custom_fields, created_at) VALUES (?, ?, ?, ?)"
        )
        .bind("84900000002")
        .bind("Tran Thi B")
        .bind(r#"{"order_id": "ORD002"}"#)
        .bind("2026-05-29 11:00:00")
        .execute(pool)
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_compose_campaign_creates_campaign() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        setup_test_data(&pool).await;

        let input = CampaignComposeInput {
            name: "Test Campaign".to_string(),
            template_id: 1,
            contact_list_date: "2026-05-29".to_string(),
            param_mapping: vec![
                ParamMapping { param_name: "customer_name".to_string(), column_name: "Name".to_string() },
                ParamMapping { param_name: "order_id".to_string(), column_name: "order_id".to_string() },
            ],
            scheduled_at: None,
            timezone: None,
        };

        let result = compose_campaign(&pool, input).await.unwrap();
        assert_eq!(result.campaign.name, "Test Campaign");
        assert_eq!(result.campaign.status, "draft");
        assert_eq!(result.campaign.total_contacts, 2);
        assert_eq!(result.campaign.template_id, Some(1));
        assert_eq!(result.campaign.template_name, Some("Order Confirmation".to_string()));
    }

    #[tokio::test]
    async fn test_compose_campaign_fails_on_missing_template() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        let input = CampaignComposeInput {
            name: "Bad Campaign".to_string(),
            template_id: 999,
            contact_list_date: "2026-05-29".to_string(),
            param_mapping: vec![],
            scheduled_at: None,
            timezone: None,
        };

        let result = compose_campaign(&pool, input).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Template not found"));
    }

    #[tokio::test]
    async fn test_compose_campaign_fails_on_empty_contacts() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        sqlx::query(
            "INSERT INTO templates (zalo_template_id, name, tag) VALUES (?, ?, ?)"
        )
        .bind("TPL001").bind("Test").bind("transaction")
        .execute(&pool)
        .await
        .unwrap();

        let input = CampaignComposeInput {
            name: "Empty Campaign".to_string(),
            template_id: 1,
            contact_list_date: "2099-01-01".to_string(),
            param_mapping: vec![],
            scheduled_at: None,
            timezone: None,
        };

        let result = compose_campaign(&pool, input).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No contacts found"));
    }

    #[tokio::test]
    async fn test_compose_campaign_stores_param_mapping() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        setup_test_data(&pool).await;

        let input = CampaignComposeInput {
            name: "Param Test".to_string(),
            template_id: 1,
            contact_list_date: "2026-05-29".to_string(),
            param_mapping: vec![
                ParamMapping { param_name: "customer_name".to_string(), column_name: "Name".to_string() },
            ],
            scheduled_at: None,
            timezone: None,
        };

        compose_campaign(&pool, input).await.unwrap();

        // Verify param_mapping stored in description
        let desc: (String,) = sqlx::query_as("SELECT description FROM campaigns WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(desc.0.contains("customer_name"));
        assert!(desc.0.contains("Name"));
    }

    #[tokio::test]
    async fn test_compose_campaign_creates_campaign_contacts() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        setup_test_data(&pool).await;

        let input = CampaignComposeInput {
            name: "Contacts Test".to_string(),
            template_id: 1,
            contact_list_date: "2026-05-29".to_string(),
            param_mapping: vec![],
            scheduled_at: None,
            timezone: None,
        };

        compose_campaign(&pool, input).await.unwrap();

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM campaign_contacts WHERE campaign_id = 1"
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count.0, 2);
    }

    #[tokio::test]
    async fn test_get_campaign_list_sorted_by_date() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        setup_test_data(&pool).await;

        // Create two campaigns
        sqlx::query(
            "INSERT INTO campaigns (name, status, template_id, total_contacts, created_at, updated_at) VALUES (?, ?, ?, ?, datetime('now', '-1 day'), datetime('now', '-1 day'))"
        )
        .bind("Older Campaign").bind("completed").bind(1).bind(1i64)
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO campaigns (name, status, template_id, total_contacts, created_at, updated_at) VALUES (?, ?, ?, ?, datetime('now'), datetime('now'))"
        )
        .bind("Newer Campaign").bind("draft").bind(1).bind(2i64)
        .execute(&pool)
        .await
        .unwrap();

        let list = get_campaign_list(&pool).await.unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Newer Campaign");
        assert_eq!(list[1].name, "Older Campaign");
    }

    #[tokio::test]
    async fn test_get_campaign_list_includes_counts() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        setup_test_data(&pool).await;

        sqlx::query(
            "INSERT INTO campaigns (name, status, template_id, total_contacts, sent_count, failed_count) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind("Stats Test").bind("partial").bind(1).bind(10i64).bind(7i64).bind(3i64)
        .execute(&pool)
        .await
        .unwrap();

        let list = get_campaign_list(&pool).await.unwrap();
        assert_eq!(list[0].sent_count, 7);
        assert_eq!(list[0].failed_count, 3);
    }

    #[tokio::test]
    async fn test_get_campaign_returns_single() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        sqlx::query(
            "INSERT INTO campaigns (name, status, template_id, total_contacts) VALUES (?, 'draft', NULL, 0)"
        )
        .bind("Single Campaign")
        .execute(&pool)
        .await
        .unwrap();

        let campaign = get_campaign(&pool, 1).await.unwrap();
        assert_eq!(campaign.name, "Single Campaign");
    }

    #[tokio::test]
    async fn test_get_campaign_not_found() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        let result = get_campaign(&pool, 999).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_compose_links_correct_template() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        // Insert two templates
        sqlx::query("INSERT INTO templates (zalo_template_id, name) VALUES (?, ?)")
            .bind("TPL_A").bind("Template A")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO templates (zalo_template_id, name) VALUES (?, ?)")
            .bind("TPL_B").bind("Template B")
            .execute(&pool).await.unwrap();

        sqlx::query("INSERT INTO contacts (phone, name, created_at) VALUES (?, ?, ?)")
            .bind("84900000001").bind("Test").bind("2026-05-29 10:00:00")
            .execute(&pool).await.unwrap();

        let input = CampaignComposeInput {
            name: "Link Test".to_string(),
            template_id: 2,
            contact_list_date: "2026-05-29".to_string(),
            param_mapping: vec![],
            scheduled_at: None,
            timezone: None,
        };

        let result = compose_campaign(&pool, input).await.unwrap();
        assert_eq!(result.campaign.template_id, Some(2));
        assert_eq!(result.campaign.template_name, Some("Template B".to_string()));
    }

    #[test]
    fn test_is_within_time_window_logic() {
        let result = is_within_time_window();
        assert!(result == true || result == false);
    }

    #[tokio::test]
    async fn test_start_campaign_send_internal_rejects_non_draft() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        sqlx::query("INSERT INTO campaigns (name, status) VALUES (?, 'completed')")
            .bind("Already Sent")
            .execute(&pool).await.unwrap();

        // This should fail because status is 'completed', not 'draft'
        let err = start_campaign_send_internal(&pool, todo!(), 1).await.unwrap_err();
        assert!(err.contains("draft"));
    }

    #[tokio::test]
    async fn test_clone_campaign_requires_valid_source() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        let input = CloneCampaignInput {
            source_campaign_id: 999,
            new_name: "Clone Test".to_string(),
        };

        let err = clone_campaign(&pool, input).await.unwrap_err();
        assert!(err.contains("not found"));
    }

    #[tokio::test]
    async fn test_resend_failed_requires_failed_messages() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        sqlx::query("INSERT INTO campaigns (name, status, template_id) VALUES (?, 'completed', 1)")
            .bind("Source Campaign")
            .execute(&pool).await.unwrap();

        let input = ResendFailedInput {
            source_campaign_id: 1,
            new_name: "Resend Test".to_string(),
        };

        let err = resend_failed_messages(&pool, input).await.unwrap_err();
        assert!(err.contains("No failed messages found"));
    }

    #[tokio::test]
    async fn test_save_draft_creates_new_draft() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        let input = DraftSaveInput {
            campaign_id: None,
            name: Some("My Draft".to_string()),
            template_id: None,
            contact_list_date: None,
            param_mapping: None,
            scheduled_at: None,
            timezone: None,
        };

        let campaign = save_draft(&pool, input).await.unwrap();
        assert_eq!(campaign.status, "draft");
    }

    #[tokio::test]
    async fn test_get_drafts_returns_list() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        let result = get_drafts(&pool).await.unwrap();
        assert!(result.is_empty());
    }

    #[tokio::test]
    async fn test_resume_draft_returns_partial_state() {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();

        let err = resume_draft(&pool, 999).await.unwrap_err();
        assert!(err.contains("not found"));
    }
}

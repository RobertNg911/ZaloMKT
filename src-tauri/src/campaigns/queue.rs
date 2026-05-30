use std::sync::Arc;
use std::collections::HashMap;
use sqlx::SqlitePool;
use chrono::Timelike;
use uuid::Uuid;
use crate::zalo::oauth::OAuthManager;
use super::models::*;
use super::error_codes::ZaloError;

/// Build template_data JSON for one contact using param_mapping
/// Only includes mapped params (no extra keys to avoid keyword mismatch)
pub fn build_template_data(
    contact: &ContactWithData,
    param_mapping: &[ParamMapping],
) -> Result<serde_json::Value, String> {
    let custom_fields: HashMap<String, String> = contact.custom_fields
        .as_ref()
        .and_then(|cf| serde_json::from_str(cf).ok())
        .unwrap_or_default();

    let mut data = serde_json::Map::new();
    for mapping in param_mapping {
        let value = if mapping.column_name.eq_ignore_ascii_case("phone") {
            contact.phone.clone()
        } else if mapping.column_name.eq_ignore_ascii_case("name") {
            contact.name.clone().unwrap_or_default()
        } else {
            custom_fields.get(&mapping.column_name)
                .cloned()
                .unwrap_or_default()
        };
        data.insert(mapping.param_name.clone(), serde_json::Value::String(value));
    }
    Ok(serde_json::Value::Object(data))
}

/// Send one template message via ZBS POST API.
/// Follows same 401-retry pattern as templates/sync.rs.
pub async fn send_template_message(
    oauth_manager: &OAuthManager,
    phone: &str,
    template_id: &str,
    template_data: &serde_json::Value,
    tracking_id: &str,
) -> Result<ZaloSendData, ZaloError> {
    let token = oauth_manager.ensure_valid_token().await
        .map_err(|e| ZaloError::GeneralApiError(0, e))?;

    let client = reqwest::Client::new();
    let body = serde_json::json!({
        "phone": phone,
        "template_id": template_id,
        "template_data": template_data,
        "tracking_id": tracking_id,
    });

    let response = client
        .post("https://openapi.zalo.me/v3.0/oa/message/template")
        .header("access_token", &token)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| ZaloError::GeneralApiError(0, format!("HTTP error: {}", e)))?;

    let status = response.status();
    let body_text = response.text().await
        .map_err(|e| ZaloError::GeneralApiError(0, format!("Read error: {}", e)))?;

    // Token error retry (same pattern as templates/sync.rs)
    if status.as_u16() == 401 || body_text.contains("-201") || body_text.contains("-124") {
        log::info!("Token rejected during send, attempting refresh and retry");
        let token = oauth_manager.ensure_valid_token().await
            .map_err(|e| ZaloError::GeneralApiError(0, e))?;

        let response2 = client
            .post("https://openapi.zalo.me/v3.0/oa/message/template")
            .header("access_token", &token)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| ZaloError::GeneralApiError(0, format!("HTTP error: {}", e)))?;

        let body2 = response2.text().await
            .map_err(|e| ZaloError::GeneralApiError(0, format!("Read error: {}", e)))?;

        return parse_send_response(&body2);
    }

    parse_send_response(&body_text)
}

fn parse_send_response(body: &str) -> Result<ZaloSendData, ZaloError> {
    let parsed: ZaloSendResponse = serde_json::from_str(body)
        .map_err(|e| ZaloError::GeneralApiError(0, format!("Parse error: {} - body: {}", e, body)))?;

    match parsed.error {
        Some(0) => parsed.data.ok_or_else(|| ZaloError::GeneralApiError(0, "Empty data in success response".to_string())),
        Some(code) => Err(ZaloError::from_code(code, &parsed.message.unwrap_or_default())),
        None => parsed.data.ok_or_else(|| ZaloError::GeneralApiError(0, "No error code in response".to_string())),
    }
}

/// Execute a campaign send loop — sequential with 200ms delay.
/// Called via tokio::spawn from the Tauri command handler.
pub async fn execute_campaign(
    pool: SqlitePool,
    oauth_manager: Arc<OAuthManager>,
    campaign_id: i64,
) -> Result<CampaignResult, String> {
    // 1. Load campaign and verify status is 'draft'
    let campaign: Campaign = sqlx::query_as(
        "SELECT c.id, c.name, c.status, c.template_id, 
                COALESCE(t.name, '') as template_name,
                '' as contact_list_name,
                c.total_contacts, c.sent_count, c.failed_count,
                c.started_at, c.completed_at,
                c.scheduled_at, c.timezone,
                c.created_at, c.updated_at
         FROM campaigns c
         LEFT JOIN templates t ON c.template_id = t.id
         WHERE c.id = ?"
    )
    .bind(campaign_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| format!("Failed to load campaign: {}", e))?;

    if campaign.status != "draft" {
        return Err(format!("Campaign status is '{}', expected 'draft'", campaign.status));
    }

    // 2. Check time window (06:00-22:00 UTC+7)
    let now = chrono::Local::now();
    let hour_vn = now.with_timezone(&chrono::FixedOffset::east_opt(7 * 3600).unwrap()).hour();
    if hour_vn < 6 || hour_vn >= 22 {
        // Mark campaign as failed due to time window
        sqlx::query(
            "UPDATE campaigns SET status = 'failed', completed_at = datetime('now'), updated_at = datetime('now') WHERE id = ?"
        )
        .bind(campaign_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to update campaign: {}", e))?;
        return Err("Campaign cannot be sent outside 06:00-22:00 (UTC+7). Please try again during allowed hours.".to_string());
    }

    // 3. Load template info
    let template: (String,) = sqlx::query_as(
        "SELECT zalo_template_id FROM templates WHERE id = ?"
    )
    .bind(campaign.template_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| format!("Failed to load template: {}", e))?;
    let zalo_template_id = template.0;

    // 4. Load param_mapping from campaigns.description (stored as JSON)
    let param_mapping_json: Option<(String,)> = sqlx::query_as(
        "SELECT description FROM campaigns WHERE id = ? AND description IS NOT NULL"
    )
    .bind(campaign_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| format!("Failed to read param mapping: {}", e))?
    .map(|r: (String,)| r);

    let param_mapping: Vec<ParamMapping> = match param_mapping_json {
        Some((json_str,)) => serde_json::from_str(&json_str).unwrap_or_default(),
        None => Vec::new(),
    };

    // 5. Load campaign contacts
    let contacts: Vec<ContactWithData> = sqlx::query_as::<_, (i64, i64, String, Option<String>, Option<String>)>(
        "SELECT cc.id, cc.contact_id, c.phone, c.name, c.custom_fields
         FROM campaign_contacts cc
         JOIN contacts c ON cc.contact_id = c.id
         WHERE cc.campaign_id = ?
         ORDER BY cc.id"
    )
    .bind(campaign_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| format!("Failed to load contacts: {}", e))?
    .into_iter()
    .map(|(cc_id, ct_id, phone, name, custom_fields)| ContactWithData {
        campaign_contact_id: cc_id,
        contact_id: ct_id,
        phone,
        name,
        custom_fields,
    })
    .collect();

    if contacts.is_empty() {
        return Err("Campaign has no contacts to send to.".to_string());
    }

    // 6. Transition campaign to 'sending'
    sqlx::query(
        "UPDATE campaigns SET status = 'sending', started_at = datetime('now'), updated_at = datetime('now') WHERE id = ?"
    )
    .bind(campaign_id)
    .execute(&pool)
    .await
    .map_err(|e| format!("Failed to start campaign: {}", e))?;

    let mut successes: i64 = 0;
    let mut failures: i64 = 0;

    // 7. Send loop — sequential with 200ms delay
    for contact in &contacts {
        let template_data = match build_template_data(contact, &param_mapping) {
            Ok(data) => data,
            Err(e) => {
                log::error!("Failed to build template data for contact {}: {}", contact.contact_id, e);
                update_contact_status(&pool, contact.campaign_contact_id, "failed", Some(&e)).await.ok();
                failures += 1;
                tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
                continue;
            }
        };

        let tracking_id = format!("campaign-{}-contact-{}", campaign_id, contact.contact_id);

        let message_id = Uuid::new_v4().to_string();

        // Insert message record with status='queued'
        sqlx::query(
            "INSERT INTO messages (id, campaign_id, contact_id, phone, template_id, template_data, status, tracking_id)
             VALUES (?, ?, ?, ?, ?, ?, 'queued', ?)"
        )
        .bind(&message_id)
        .bind(campaign_id)
        .bind(contact.contact_id)
        .bind(&contact.phone)
        .bind(campaign.template_id)
        .bind(&template_data.to_string())
        .bind(&tracking_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to insert message: {}", e))?;

        // Send via ZBS API
        match send_template_message(
            &oauth_manager,
            &contact.phone,
            &zalo_template_id,
            &template_data,
            &tracking_id,
        ).await {
            Ok(send_data) => {
                // Success — update message and campaign_contact status
                let msg_id = send_data.msg_id.unwrap_or_default();
                let quota_remaining = send_data.quota
                    .as_ref()
                    .and_then(|q| q.remaining_quota.as_ref().and_then(|s| s.parse::<i64>().ok()));

                sqlx::query(
                    "UPDATE messages SET status = 'sent', msg_id = ?, sent_at = datetime('now'), quota_remaining = ?, updated_at = datetime('now') WHERE id = ?"
                )
                .bind(&msg_id)
                .bind(quota_remaining)
                .bind(&message_id)
                .execute(&pool)
                .await
                .map_err(|e| format!("Failed to update message: {}", e))?;

                update_contact_status(&pool, contact.campaign_contact_id, "success", None).await.ok();
                successes += 1;
            }
            Err(zalo_error) => {
                // Failure — update message and campaign_contact with error info
                let error_msg = zalo_error.user_message();
                let error_code = format!("{:?}", zalo_error);

                sqlx::query(
                    "UPDATE messages SET status = 'failed', error_code = ?, error_message = ?, updated_at = datetime('now') WHERE id = ?"
                )
                .bind(&error_code)
                .bind(&error_msg)
                .bind(&message_id)
                .execute(&pool)
                .await
                .map_err(|e| format!("Failed to update message: {}", e))?;

                update_contact_status(&pool, contact.campaign_contact_id, "failed", Some(&error_msg)).await.ok();
                failures += 1;

                log::warn!("Send failed for contact {}: {}", contact.contact_id, error_msg);
            }
        }

        // 200ms delay between sends (respect rate limits)
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
    }

    // 8. Determine final campaign status
    let final_status = if successes > 0 && failures == 0 {
        "completed"
    } else if successes > 0 && failures > 0 {
        "partial"
    } else {
        "failed"
    };

    sqlx::query(
        "UPDATE campaigns SET status = ?, sent_count = ?, failed_count = ?, completed_at = datetime('now'), updated_at = datetime('now') WHERE id = ?"
    )
    .bind(final_status)
    .bind(successes)
    .bind(failures)
    .bind(campaign_id)
    .execute(&pool)
    .await
    .map_err(|e| format!("Failed to finalize campaign: {}", e))?;

    log::info!("Campaign {} completed: status={}, sent={}, failed={}", campaign_id, final_status, successes, failures);

    Ok(CampaignResult {
        campaign_id,
        total: successes + failures,
        sent: successes,
        failed: failures,
    })
}

async fn update_contact_status(pool: &SqlitePool, campaign_contact_id: i64, status: &str, error: Option<&str>) -> Result<(), String> {
    sqlx::query(
        "UPDATE campaign_contacts SET status = ?, error = ? WHERE id = ?"
    )
    .bind(status)
    .bind(error)
    .bind(campaign_contact_id)
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to update contact status: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_template_data_with_all_mappings() {
        let contact = ContactWithData {
            campaign_contact_id: 1,
            contact_id: 1,
            phone: "84900000001".to_string(),
            name: Some("Nguyen Van A".to_string()),
            custom_fields: Some(r#"{"email": "a@test.com", "order_id": "ORD001"}"#.to_string()),
        };

        let mappings = vec![
            ParamMapping { param_name: "customer_name".to_string(), column_name: "Name".to_string() },
            ParamMapping { param_name: "order_id".to_string(), column_name: "order_id".to_string() },
        ];

        let data = build_template_data(&contact, &mappings).unwrap();
        let obj = data.as_object().unwrap();
        assert_eq!(obj.get("customer_name").and_then(|v| v.as_str()), Some("Nguyen Van A"));
        assert_eq!(obj.get("order_id").and_then(|v| v.as_str()), Some("ORD001"));
    }

    #[test]
    fn test_build_template_data_no_extras() {
        let contact = ContactWithData {
            campaign_contact_id: 1,
            contact_id: 1,
            phone: "84900000001".to_string(),
            name: Some("Test".to_string()),
            custom_fields: Some(r#"{"a": "1", "b": "2"}"#.to_string()),
        };

        let mappings = vec![
            ParamMapping { param_name: "only_this".to_string(), column_name: "phone".to_string() },
        ];

        let data = build_template_data(&contact, &mappings).unwrap();
        let obj = data.as_object().unwrap();
        assert_eq!(obj.len(), 1, "Should only include mapped params");
        assert_eq!(obj.get("only_this").and_then(|v| v.as_str()), Some("84900000001"));
    }

    #[test]
    fn test_build_template_data_phone_fallback() {
        let contact = ContactWithData {
            campaign_contact_id: 1,
            contact_id: 1,
            phone: "84900000001".to_string(),
            name: None,
            custom_fields: None,
        };

        let mappings = vec![
            ParamMapping { param_name: "phone_param".to_string(), column_name: "phone".to_string() },
        ];

        let data = build_template_data(&contact, &mappings).unwrap();
        let obj = data.as_object().unwrap();
        assert_eq!(obj.get("phone_param").and_then(|v| v.as_str()), Some("84900000001"));
    }

    #[test]
    fn test_build_template_data_empty_mappings() {
        let contact = ContactWithData {
            campaign_contact_id: 1,
            contact_id: 1,
            phone: "84900000001".to_string(),
            name: Some("Test".to_string()),
            custom_fields: None,
        };

        let data = build_template_data(&contact, &[]).unwrap();
        let obj = data.as_object().unwrap();
        assert_eq!(obj.len(), 0, "Empty mappings should produce empty object");
    }

    #[test]
    fn test_parse_send_response_success() {
        let json = r#"{
            "error": 0,
            "message": "Success",
            "data": {
                "msg_id": "abc123",
                "sent_time": "1626926349402",
                "quota": {
                    "dailyQuota": "500",
                    "remainingQuota": "499"
                }
            }
        }"#;

        let result = parse_send_response(json).unwrap();
        assert_eq!(result.msg_id, Some("abc123".to_string()));
        assert!(result.quota.is_some());
        assert_eq!(result.quota.as_ref().unwrap().remaining_quota, Some("499".to_string()));
    }

    #[test]
    fn test_parse_send_response_error() {
        let json = r#"{
            "error": -144,
            "message": "OA has exceeded its daily sending quota"
        }"#;

        let err = parse_send_response(json).unwrap_err();
        match err {
            ZaloError::DailyQuotaExceeded => {},
            _ => panic!("Expected DailyQuotaExceeded, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_send_response_unknown_error() {
        let json = r#"{
            "error": -999,
            "message": "Some unknown error"
        }"#;

        let err = parse_send_response(json).unwrap_err();
        match err {
            ZaloError::GeneralApiError(-999, _) => {},
            _ => panic!("Expected GeneralApiError(-999, _), got {:?}", err),
        }
    }
}

use std::sync::Arc;
use sqlx::SqlitePool;
use crate::zalo::oauth::OAuthManager;
use crate::zalo::api_client::ZaloApiClient;
use super::models::*;

/// Aggregate dashboard statistics from the campaigns table.
///
/// Returns total campaigns, total sent/delivered/failed counts across all
/// campaigns, and the overall delivery rate as a percentage.
pub async fn get_dashboard_stats(pool: &SqlitePool) -> Result<DashboardStats, String> {
    let row = sqlx::query_as::<_, (i64, i64, i64, i64)>(
        "SELECT COALESCE(COUNT(*), 0) as total_campaigns,
                COALESCE(SUM(sent_count), 0) as total_sent,
                COALESCE(SUM(delivered_count), 0) as total_delivered,
                COALESCE(SUM(failed_count), 0) as total_failed
         FROM campaigns"
    )
    .fetch_one(pool)
    .await
    .map_err(|e| format!("DB error querying dashboard stats: {}", e))?;

    let (total_campaigns, total_sent, total_delivered, total_failed) = row;
    let delivery_rate = if total_sent > 0 {
        (total_delivered as f64 / total_sent as f64) * 100.0
    } else {
        0.0
    };

    Ok(DashboardStats {
        total_campaigns,
        total_sent,
        total_delivered,
        total_failed,
        delivery_rate,
    })
}

/// Get delivery trend time-series data.
///
/// `date_range` should be one of:
/// - `"-7 days"` — last 7 days
/// - `"-30 days"` — last 30 days
/// - `"0"` or any other value — all time (no date filter)
///
/// Returns per-day aggregates (sent, delivered, delivery_rate) from the messages table.
pub async fn get_delivery_trend(pool: &SqlitePool, date_range: &str) -> Result<Vec<DeliveryTrendPoint>, String> {
    let points: Vec<DeliveryTrendPoint> = if date_range == "0" {
        // All time — no date filter
        sqlx::query_as(
            "SELECT DATE(sent_at) as date,
                    COUNT(*) as sent,
                    COALESCE(SUM(CASE WHEN status = 'delivered' THEN 1 ELSE 0 END), 0) as delivered,
                    0.0 as delivery_rate
             FROM messages
             WHERE sent_at IS NOT NULL
             GROUP BY DATE(sent_at)
             ORDER BY date ASC"
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error querying delivery trend: {}", e))?
    } else {
        // Filter by date range using SQLite date modifiers
        sqlx::query_as(
            "SELECT DATE(sent_at) as date,
                    COUNT(*) as sent,
                    COALESCE(SUM(CASE WHEN status = 'delivered' THEN 1 ELSE 0 END), 0) as delivered,
                    0.0 as delivery_rate
             FROM messages
             WHERE sent_at IS NOT NULL
               AND DATE(sent_at) >= DATE('now', ?)
             GROUP BY DATE(sent_at)
             ORDER BY date ASC"
        )
        .bind(date_range)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error querying delivery trend: {}", e))?
    };

    // Post-process to calculate delivery_rate for each point
    let result: Vec<DeliveryTrendPoint> = points
        .into_iter()
        .map(|mut p| {
            p.delivery_rate = if p.sent > 0 {
                (p.delivered as f64 / p.sent as f64) * 100.0
            } else {
                0.0
            };
            p
        })
        .collect();

    Ok(result)
}

/// Get filtered campaign list with dynamic WHERE clauses.
///
/// Supports filtering by status(es), date range, search text (matches name),
/// and template_id. All filters are optional.
pub async fn get_filtered_campaigns(
    pool: &SqlitePool,
    filters: &CampaignFilters,
) -> Result<Vec<crate::campaigns::models::Campaign>, String> {
    let mut sql = String::from(
        "SELECT c.id, c.name, c.status, c.template_id,
                COALESCE(t.name, '') as template_name,
                '' as contact_list_name,
                c.total_contacts, c.sent_count, c.failed_count, c.delivered_count,
                c.started_at, c.completed_at,
                c.scheduled_at, c.timezone,
                c.created_at, c.updated_at
         FROM campaigns c
         LEFT JOIN templates t ON c.template_id = t.id
         WHERE 1=1"
    );

    // Build dynamic WHERE clauses
    if let Some(ref statuses) = filters.status {
        if !statuses.is_empty() {
            // Create parameterized placeholders: ?, ?, ?
            let placeholders: Vec<String> = statuses.iter().map(|_| "?".to_string()).collect();
            sql.push_str(&format!(" AND c.status IN ({})", placeholders.join(", ")));
        }
    }
    if filters.date_from.is_some() {
        sql.push_str(" AND c.created_at >= ?");
    }
    if filters.date_to.is_some() {
        sql.push_str(" AND c.created_at <= ?");
    }
    if filters.search.is_some() {
        sql.push_str(" AND c.name LIKE ?");
    }
    if filters.template_id.is_some() {
        sql.push_str(" AND c.template_id = ?");
    }

    sql.push_str(" ORDER BY c.created_at DESC");

    // Build the query and bind parameters dynamically
    let mut query = sqlx::query_as::<_, crate::campaigns::models::Campaign>(&sql);

    if let Some(ref statuses) = filters.status {
        for s in statuses {
            query = query.bind(s);
        }
    }
    if let Some(ref date_from) = filters.date_from {
        query = query.bind(date_from);
    }
    if let Some(ref date_to) = filters.date_to {
        query = query.bind(date_to);
    }
    if let Some(ref search) = filters.search {
        // Use SQL LIKE pattern matching
        query = query.bind(format!("%{}%", search));
    }
    if let Some(template_id) = filters.template_id {
        query = query.bind(template_id);
    }

    let campaigns = query
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error querying filtered campaigns: {}", e))?;

    Ok(campaigns)
}

/// Get daily quota usage estimate.
///
/// Fetches the OA's daily_quota from the Zalo API, counts today's sent messages,
/// and returns used/remaining/percentage.
pub async fn get_daily_quota(
    pool: &SqlitePool,
    oauth_manager: &Arc<OAuthManager>,
) -> Result<DailyQuota, String> {
    let api_client = ZaloApiClient::new(oauth_manager.clone());
    let daily_quota = match api_client.get_oa_info().await {
        Ok(info) => info.daily_quota.unwrap_or(0),
        Err(e) => {
            log::warn!("Failed to get OA info for daily quota: {}", e);
            0
        }
    };

    // Count today's sent messages
    let today_sent: (i64,) = sqlx::query_as(
        "SELECT COALESCE(COUNT(*), 0)
         FROM messages
         WHERE DATE(sent_at) = DATE('now')"
    )
    .fetch_one(pool)
    .await
    .map_err(|e| format!("DB error counting today's messages: {}", e))?;

    let used = today_sent.0;
    let remaining = if daily_quota > 0 {
        std::cmp::max(0, daily_quota - used)
    } else {
        0
    };
    let percentage = if daily_quota > 0 {
        (used as f64 / daily_quota as f64) * 100.0
    } else {
        0.0
    };

    Ok(DailyQuota {
        daily_quota,
        used,
        remaining,
        percentage,
    })
}

/// Get yesterday's message report rate.
///
/// Calculates delivered/total ratio for messages sent yesterday.
/// Used for quality warnings if delivery rate drops below threshold.
pub async fn get_yesterday_report_rate(pool: &SqlitePool) -> Result<ReportRate, String> {
    let row: (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(COUNT(*), 0) as sent,
                COALESCE(SUM(CASE WHEN status = 'delivered' THEN 1 ELSE 0 END), 0) as delivered
         FROM messages
         WHERE DATE(sent_at) = DATE('now', '-1 day')"
    )
    .fetch_one(pool)
    .await
    .map_err(|e| format!("DB error querying yesterday report rate: {}", e))?;

    let (sent, delivered) = row;
    let rate = if sent > 0 {
        (delivered as f64 / sent as f64) * 100.0
    } else {
        0.0
    };

    Ok(ReportRate { sent, delivered, rate })
}

/// Export filtered campaigns as a CSV string.
///
/// Uses `filters` to run the same query as `get_filtered_campaigns`,
/// then serializes the result as CSV with all campaign fields.
pub async fn export_campaigns_csv(
    pool: &SqlitePool,
    filters: &CampaignFilters,
) -> Result<String, String> {
    let campaigns = get_filtered_campaigns(pool, filters).await?;

    let mut wtr = csv::Writer::from_writer(Vec::new());

    // Write header
    wtr.write_record(&[
        "ID", "Name", "Status", "Template ID", "Template Name",
        "Total Contacts", "Sent", "Delivered", "Failed",
        "Started At", "Completed At", "Created At", "Updated At",
    ])
    .map_err(|e| format!("CSV write header error: {}", e))?;

    for c in &campaigns {
        wtr.write_record(&[
            c.id.to_string(),
            c.name.clone(),
            c.status.clone(),
            c.template_id.map(|id| id.to_string()).unwrap_or_default(),
            c.template_name.clone().unwrap_or_default(),
            c.total_contacts.to_string(),
            c.sent_count.to_string(),
            c.delivered_count.to_string(),
            c.failed_count.to_string(),
            c.started_at.clone().unwrap_or_default(),
            c.completed_at.clone().unwrap_or_default(),
            c.created_at.clone(),
            c.updated_at.clone(),
        ])
        .map_err(|e| format!("CSV write row error: {}", e))?;
    }

    wtr.flush().map_err(|e| format!("CSV flush error: {}", e))?;
    let data = wtr.into_inner().map_err(|e| format!("CSV inner error: {}", e))?;
    String::from_utf8(data).map_err(|e| format!("CSV UTF-8 error: {}", e))
}

/// Export messages as a CSV string.
///
/// If `campaign_id` is `Some`, filters to that campaign only.
/// Otherwise exports all messages with campaign name joined.
pub async fn export_messages_csv(
    pool: &SqlitePool,
    campaign_id: Option<i64>,
) -> Result<String, String> {
    let messages = if let Some(cid) = campaign_id {
        sqlx::query_as::<_, (String, String, String, String, Option<String>, Option<String>, Option<String>)>(
            "SELECT m.id, m.phone, m.status, COALESCE(c.name, '') as campaign_name,
                    m.error_message, m.sent_at, m.delivered_at
             FROM messages m
             LEFT JOIN campaigns c ON m.campaign_id = c.id
             WHERE m.campaign_id = ?
             ORDER BY m.id"
        )
        .bind(cid)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error querying messages CSV: {}", e))?
    } else {
        sqlx::query_as::<_, (String, String, String, String, Option<String>, Option<String>, Option<String>)>(
            "SELECT m.id, m.phone, m.status, COALESCE(c.name, '') as campaign_name,
                    m.error_message, m.sent_at, m.delivered_at
             FROM messages m
             LEFT JOIN campaigns c ON m.campaign_id = c.id
             ORDER BY m.id"
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error querying all messages CSV: {}", e))?
    };

    let mut wtr = csv::Writer::from_writer(Vec::new());

    wtr.write_record(&[
        "Message ID", "Phone", "Status", "Campaign Name",
        "Error Message", "Sent At", "Delivered At",
    ])
    .map_err(|e| format!("CSV write header error: {}", e))?;

    for msg in &messages {
        wtr.write_record(&[
            msg.0.clone(),
            msg.1.clone(),
            msg.2.clone(),
            msg.3.clone(),
            msg.4.clone().unwrap_or_default(),
            msg.5.clone().unwrap_or_default(),
            msg.6.clone().unwrap_or_default(),
        ])
        .map_err(|e| format!("CSV write row error: {}", e))?;
    }

    wtr.flush().map_err(|e| format!("CSV flush error: {}", e))?;
    let data = wtr.into_inner().map_err(|e| format!("CSV inner error: {}", e))?;
    String::from_utf8(data).map_err(|e| format!("CSV UTF-8 error: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_test_db() -> SqlitePool {
        let pool = crate::db::init_db_in_memory().await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        pool
    }

    async fn insert_template(pool: &SqlitePool, id: i64, name: &str) {
        sqlx::query("INSERT INTO templates (id, zalo_template_id, name) VALUES (?, ?, ?)")
            .bind(id)
            .bind(format!("TPL{:03}", id))
            .bind(name)
            .execute(pool)
            .await
            .unwrap();
    }

    async fn insert_campaign(pool: &SqlitePool, id: i64, name: &str, status: &str, template_id: Option<i64>, sent: i64, delivered: i64, failed: i64, created_at: &str) {
        sqlx::query(
            "INSERT INTO campaigns (id, name, status, template_id, total_contacts, sent_count, delivered_count, failed_count, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(id)
        .bind(name)
        .bind(status)
        .bind(template_id)
        .bind(sent + delivered + failed)
        .bind(sent)
        .bind(delivered)
        .bind(failed)
        .bind(created_at)
        .bind(created_at)
        .execute(pool)
        .await
        .unwrap();
    }

    async fn insert_message(pool: &SqlitePool, id: &str, campaign_id: i64, phone: &str, status: &str, sent_at: &str) {
        sqlx::query(
            "INSERT INTO messages (id, campaign_id, phone, status, sent_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(id)
        .bind(campaign_id)
        .bind(phone)
        .bind(status)
        .bind(sent_at)
        .bind(sent_at)
        .bind(sent_at)
        .execute(pool)
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_get_dashboard_stats_empty() {
        let pool = setup_test_db().await;
        let stats = get_dashboard_stats(&pool).await.unwrap();
        assert_eq!(stats.total_campaigns, 0);
        assert_eq!(stats.total_sent, 0);
        assert_eq!(stats.total_delivered, 0);
        assert_eq!(stats.total_failed, 0);
        assert!((stats.delivery_rate - 0.0).abs() < f64::EPSILON);
    }

    #[tokio::test]
    async fn test_get_dashboard_stats_with_data() {
        let pool = setup_test_db().await;
        insert_template(&pool, 1, "Test Template").await;
        insert_campaign(&pool, 1, "Campaign 1", "completed", Some(1), 100, 95, 5, "2026-05-28 10:00:00").await;
        insert_campaign(&pool, 2, "Campaign 2", "completed", Some(1), 200, 180, 20, "2026-05-29 10:00:00").await;

        let stats = get_dashboard_stats(&pool).await.unwrap();
        assert_eq!(stats.total_campaigns, 2);
        assert_eq!(stats.total_sent, 300);
        assert_eq!(stats.total_delivered, 275);
        assert_eq!(stats.total_failed, 25);
        assert!((stats.delivery_rate - 91.66666666666667).abs() < 0.001);
    }

    #[tokio::test]
    async fn test_get_delivery_trend_empty() {
        let pool = setup_test_db().await;
        let trend = get_delivery_trend(&pool, "-7 days").await.unwrap();
        assert!(trend.is_empty());
    }

    #[tokio::test]
    async fn test_get_delivery_trend_with_data() {
        let pool = setup_test_db().await;
        insert_campaign(&pool, 1, "Trend Campaign", "completed", None, 10, 8, 2, "2026-05-28 00:00:00").await;
        insert_message(&pool, "msg1", 1, "84900000001", "delivered", "2026-05-28 10:00:00").await;
        insert_message(&pool, "msg2", 1, "84900000002", "delivered", "2026-05-28 11:00:00").await;
        insert_message(&pool, "msg3", 1, "84900000003", "failed", "2026-05-29 10:00:00").await;
        insert_message(&pool, "msg4", 1, "84900000004", "delivered", "2026-05-29 11:00:00").await;

        let trend = get_delivery_trend(&pool, "0").await.unwrap();
        assert_eq!(trend.len(), 2);
        // May 28: 2 sent, 2 delivered → 100%
        assert_eq!(trend[0].date, "2026-05-28");
        assert_eq!(trend[0].sent, 2);
        assert_eq!(trend[0].delivered, 2);
        assert!((trend[0].delivery_rate - 100.0).abs() < f64::EPSILON);
        // May 29: 2 sent, 1 delivered → 50%
        assert_eq!(trend[1].date, "2026-05-29");
        assert_eq!(trend[1].sent, 2);
        assert_eq!(trend[1].delivered, 1);
        assert!((trend[1].delivery_rate - 50.0).abs() < f64::EPSILON);
    }

    #[tokio::test]
    async fn test_get_filtered_campaigns_no_filters() {
        let pool = setup_test_db().await;
        insert_template(&pool, 1, "Template A").await;
        insert_campaign(&pool, 1, "Campaign A", "draft", Some(1), 0, 0, 0, "2026-05-28 10:00:00").await;
        insert_campaign(&pool, 2, "Campaign B", "completed", Some(1), 50, 45, 5, "2026-05-29 10:00:00").await;

        let filters = CampaignFilters {
            status: None,
            date_from: None,
            date_to: None,
            search: None,
            template_id: None,
        };
        let campaigns = get_filtered_campaigns(&pool, &filters).await.unwrap();
        assert_eq!(campaigns.len(), 2);
    }

    #[tokio::test]
    async fn test_get_filtered_campaigns_by_status() {
        let pool = setup_test_db().await;
        insert_template(&pool, 1, "Template A").await;
        insert_campaign(&pool, 1, "Draft Campaign", "draft", Some(1), 0, 0, 0, "2026-05-28 10:00:00").await;
        insert_campaign(&pool, 2, "Completed Campaign", "completed", Some(1), 50, 45, 5, "2026-05-29 10:00:00").await;

        let filters = CampaignFilters {
            status: Some(vec!["draft".to_string()]),
            date_from: None,
            date_to: None,
            search: None,
            template_id: None,
        };
        let campaigns = get_filtered_campaigns(&pool, &filters).await.unwrap();
        assert_eq!(campaigns.len(), 1);
        assert_eq!(campaigns[0].name, "Draft Campaign");
    }

    #[tokio::test]
    async fn test_get_filtered_campaigns_by_search() {
        let pool = setup_test_db().await;
        insert_template(&pool, 1, "Template A").await;
        insert_campaign(&pool, 1, "Special Campaign", "draft", Some(1), 0, 0, 0, "2026-05-28 10:00:00").await;
        insert_campaign(&pool, 2, "Regular Campaign", "draft", Some(1), 0, 0, 0, "2026-05-29 10:00:00").await;

        let filters = CampaignFilters {
            status: None,
            date_from: None,
            date_to: None,
            search: Some("Special".to_string()),
            template_id: None,
        };
        let campaigns = get_filtered_campaigns(&pool, &filters).await.unwrap();
        assert_eq!(campaigns.len(), 1);
        assert_eq!(campaigns[0].name, "Special Campaign");
    }

    #[tokio::test]
    async fn test_get_filtered_campaigns_by_template() {
        let pool = setup_test_db().await;
        insert_template(&pool, 1, "Template A").await;
        insert_template(&pool, 2, "Template B").await;
        insert_campaign(&pool, 1, "Campaign A", "draft", Some(1), 0, 0, 0, "2026-05-28 10:00:00").await;
        insert_campaign(&pool, 2, "Campaign B", "draft", Some(2), 0, 0, 0, "2026-05-29 10:00:00").await;

        let filters = CampaignFilters {
            status: None,
            date_from: None,
            date_to: None,
            search: None,
            template_id: Some(2),
        };
        let campaigns = get_filtered_campaigns(&pool, &filters).await.unwrap();
        assert_eq!(campaigns.len(), 1);
        assert_eq!(campaigns[0].template_id, Some(2));
    }

    #[tokio::test]
    async fn test_get_yesterday_report_rate_no_data() {
        let pool = setup_test_db().await;
        let rate = get_yesterday_report_rate(&pool).await.unwrap();
        assert_eq!(rate.sent, 0);
        assert_eq!(rate.delivered, 0);
        assert!((rate.rate - 0.0).abs() < f64::EPSILON);
    }

    #[tokio::test]
    async fn test_export_campaigns_csv() {
        let pool = setup_test_db().await;
        insert_template(&pool, 1, "Template A").await;
        insert_campaign(&pool, 1, "CSV Campaign", "completed", Some(1), 100, 90, 10, "2026-05-29 10:00:00").await;

        let filters = CampaignFilters {
            status: None,
            date_from: None,
            date_to: None,
            search: None,
            template_id: None,
        };
        let csv = export_campaigns_csv(&pool, &filters).await.unwrap();
        assert!(csv.contains("ID,Name,Status"));
        assert!(csv.contains("1,CSV Campaign,completed"));
        assert!(csv.contains("100,90,10"));
    }

    #[tokio::test]
    async fn test_export_messages_csv() {
        let pool = setup_test_db().await;
        insert_campaign(&pool, 1, "CSV Campaign", "completed", None, 10, 8, 2, "2026-05-29 00:00:00").await;
        insert_message(&pool, "msg-001", 1, "84900000001", "delivered", "2026-05-29 10:00:00").await;
        insert_message(&pool, "msg-002", 1, "84900000002", "failed", "2026-05-29 11:00:00").await;

        let csv = export_messages_csv(&pool, None).await.unwrap();
        assert!(csv.contains("Message ID,Phone,Status"));
        assert!(csv.contains("msg-001,84900000001,delivered"));
        assert!(csv.contains("msg-002,84900000002,failed"));
    }

    #[tokio::test]
    async fn test_export_messages_csv_by_campaign() {
        let pool = setup_test_db().await;
        insert_campaign(&pool, 1, "Campaign 1", "completed", None, 10, 8, 2, "2026-05-29 00:00:00").await;
        insert_campaign(&pool, 2, "Campaign 2", "completed", None, 10, 8, 2, "2026-05-29 00:00:00").await;
        insert_message(&pool, "msg-001", 1, "84900000001", "delivered", "2026-05-29 10:00:00").await;
        insert_message(&pool, "msg-002", 2, "84900000002", "delivered", "2026-05-29 11:00:00").await;

        let csv = export_messages_csv(&pool, Some(1)).await.unwrap();
        assert!(csv.contains("msg-001"));
        assert!(!csv.contains("msg-002"));
    }
}

use serde::{Deserialize, Serialize};

/// Aggregate dashboard statistics for the campaign overview
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_campaigns: i64,
    pub total_sent: i64,
    pub total_delivered: i64,
    pub total_failed: i64,
    pub delivery_rate: f64, // percentage: (delivered / sent) * 100, 0 if no sends
}

/// One data point in the delivery rate time-series chart
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DeliveryTrendPoint {
    pub date: String,
    pub sent: i64,
    pub delivered: i64,
    pub delivery_rate: f64,
}

/// Input filters for the campaign list query (deserialized from frontend)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignFilters {
    pub status: Option<Vec<String>>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub search: Option<String>,
    pub template_id: Option<i64>,
}

/// Daily quota usage estimate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyQuota {
    pub daily_quota: i64,
    pub used: i64,
    pub remaining: i64,
    pub percentage: f64, // used / daily_quota * 100
}

/// Yesterday's message report rate (delivery quality metric)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReportRate {
    pub sent: i64,
    pub delivered: i64,
    pub rate: f64, // delivered / sent * 100, 0 if no sends
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dashboard_stats_serialization() {
        let stats = DashboardStats {
            total_campaigns: 10,
            total_sent: 1000,
            total_delivered: 950,
            total_failed: 50,
            delivery_rate: 95.0,
        };
        let json = serde_json::to_string(&stats).unwrap();
        let deserialized: DashboardStats = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.total_campaigns, 10);
        assert_eq!(deserialized.total_sent, 1000);
        assert_eq!(deserialized.total_delivered, 950);
        assert_eq!(deserialized.total_failed, 50);
        assert!((deserialized.delivery_rate - 95.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_delivery_trend_point_serialization() {
        let point = DeliveryTrendPoint {
            date: "2026-05-29".to_string(),
            sent: 200,
            delivered: 180,
            delivery_rate: 90.0,
        };
        let json = serde_json::to_string(&point).unwrap();
        let deserialized: DeliveryTrendPoint = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.date, "2026-05-29");
        assert_eq!(deserialized.sent, 200);
        assert_eq!(deserialized.delivered, 180);
    }

    #[test]
    fn test_campaign_filters_deserialization() {
        let json = r#"{
            "status": ["draft", "completed"],
            "date_from": "2026-01-01",
            "date_to": "2026-12-31",
            "search": "test",
            "template_id": 5
        }"#;
        let filters: CampaignFilters = serde_json::from_str(json).unwrap();
        assert_eq!(filters.status, Some(vec!["draft".to_string(), "completed".to_string()]));
        assert_eq!(filters.date_from, Some("2026-01-01".to_string()));
        assert_eq!(filters.search, Some("test".to_string()));
        assert_eq!(filters.template_id, Some(5));
    }

    #[test]
    fn test_campaign_filters_empty() {
        let json = r#"{}"#;
        let filters: CampaignFilters = serde_json::from_str(json).unwrap();
        assert!(filters.status.is_none());
        assert!(filters.date_from.is_none());
        assert!(filters.date_to.is_none());
        assert!(filters.search.is_none());
        assert!(filters.template_id.is_none());
    }

    #[test]
    fn test_daily_quota_serialization() {
        let quota = DailyQuota {
            daily_quota: 20000,
            used: 5000,
            remaining: 15000,
            percentage: 25.0,
        };
        let json = serde_json::to_string(&quota).unwrap();
        let deserialized: DailyQuota = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.daily_quota, 20000);
        assert_eq!(deserialized.used, 5000);
        assert_eq!(deserialized.remaining, 15000);
    }

    #[test]
    fn test_report_rate_serialization() {
        let rate = ReportRate {
            sent: 500,
            delivered: 480,
            rate: 96.0,
        };
        let json = serde_json::to_string(&rate).unwrap();
        let deserialized: ReportRate = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.sent, 500);
        assert_eq!(deserialized.delivered, 480);
    }
}

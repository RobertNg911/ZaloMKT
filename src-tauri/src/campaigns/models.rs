use serde::{Deserialize, Serialize};

/// DB row + frontend type for a campaign
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Campaign {
    pub id: i64,
    pub name: String,
    pub status: String,          // draft, sending, completed, partial, failed
    pub template_id: Option<i64>,
    pub template_name: Option<String>,  // joined from templates table
    pub contact_list_name: Option<String>, // display-only from compose input
    pub total_contacts: i64,
    pub sent_count: i64,
    pub failed_count: i64,
    pub delivered_count: i64,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub timezone: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Input for composing a new campaign
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignComposeInput {
    pub name: String,
    pub template_id: i64,
    pub contact_list_date: String,  // DATE(created_at) grouping key
    pub param_mapping: Vec<ParamMapping>,
    pub scheduled_at: Option<String>,   // ISO datetime string, null = send immediately
    pub timezone: Option<String>,       // IANA timezone, default "Asia/Ho_Chi_Minh"
}

/// One parameter mapping entry (param_name -> column_name)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamMapping {
    pub param_name: String,
    pub column_name: String,
}

/// Quota + cost estimate returned before sending
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaInfo {
    pub daily_quota: i64,
    pub remaining: Option<i64>,
    pub estimated_cost: i64,
    pub within_time_window: bool,   // true if 06:00-22:00 UTC+7
}

/// Result returned to frontend after campaign composes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposeResult {
    pub campaign: Campaign,
    pub quota_info: QuotaInfo,
}

/// Per-contact data enriched for send (joined from contacts table)
#[derive(Debug, Clone)]
pub struct ContactWithData {
    pub campaign_contact_id: i64,
    pub contact_id: i64,
    pub phone: String,
    pub name: Option<String>,
    pub custom_fields: Option<String>,  // JSON object of extra columns
}

/// Zalo POST send API response
#[derive(Debug, Deserialize)]
pub struct ZaloSendResponse {
    pub error: Option<i64>,
    pub message: Option<String>,
    pub data: Option<ZaloSendData>,
}

#[derive(Debug, Deserialize)]
pub struct ZaloSendData {
    pub msg_id: Option<String>,
    pub sent_time: Option<String>,
    pub quota: Option<ZaloQuota>,
}

#[derive(Debug, Deserialize)]
pub struct ZaloQuota {
    #[serde(alias = "dailyQuota")]
    pub daily_quota: Option<String>,
    #[serde(alias = "remainingQuota")]
    pub remaining_quota: Option<String>,
}

/// Aggregate result returned after campaign send completes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignResult {
    pub campaign_id: i64,
    pub total: i64,
    pub sent: i64,
    pub failed: i64,
}

/// Input for cloning a campaign
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneCampaignInput {
    pub source_campaign_id: i64,
    pub new_name: String,
}

/// Result after cloning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneCampaignResult {
    pub new_campaign: Campaign,
    pub contact_count: i64,
}

/// Input for resending failed messages from a campaign
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResendFailedInput {
    pub source_campaign_id: i64,
    pub new_name: String,
}

/// Input for saving a partial campaign draft (all fields optional for work-in-progress)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftSaveInput {
    pub campaign_id: Option<i64>,     // None = new draft, Some = update existing
    pub name: Option<String>,
    pub template_id: Option<i64>,
    pub contact_list_date: Option<String>,
    pub param_mapping: Option<Vec<ParamMapping>>,
    pub scheduled_at: Option<String>,
    pub timezone: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_campaign_has_scheduling_fields() {
        let campaign = Campaign {
            id: 1,
            name: "test".to_string(),
            status: "draft".to_string(),
            template_id: None,
            template_name: None,
            contact_list_name: None,
            total_contacts: 0,
            sent_count: 0,
            failed_count: 0,
            delivered_count: 0,
            started_at: None,
            completed_at: None,
            scheduled_at: None,
            timezone: None,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };
        assert!(campaign.scheduled_at.is_none());
        assert_eq!(campaign.timezone, None);
    }

    #[test]
    fn test_campaign_compose_input_has_scheduling() {
        let input = CampaignComposeInput {
            name: "test".to_string(),
            template_id: 1,
            contact_list_date: "2026-01-01".to_string(),
            param_mapping: vec![],
            scheduled_at: Some("2026-06-01T10:00:00".to_string()),
            timezone: Some("Asia/Ho_Chi_Minh".to_string()),
        };
        assert!(input.scheduled_at.is_some());
        assert_eq!(input.timezone, Some("Asia/Ho_Chi_Minh".to_string()));
    }

    #[test]
    fn test_new_types_compile() {
        let clone_input = CloneCampaignInput {
            source_campaign_id: 1,
            new_name: "Clone".to_string(),
        };
        assert_eq!(clone_input.source_campaign_id, 1);

        let resend_input = ResendFailedInput {
            source_campaign_id: 1,
            new_name: "Resend".to_string(),
        };
        assert_eq!(resend_input.new_name, "Resend");

        let draft = DraftSaveInput {
            campaign_id: None,
            name: Some("Draft".to_string()),
            template_id: None,
            contact_list_date: None,
            param_mapping: None,
            scheduled_at: None,
            timezone: None,
        };
        assert_eq!(draft.name, Some("Draft".to_string()));
    }
}

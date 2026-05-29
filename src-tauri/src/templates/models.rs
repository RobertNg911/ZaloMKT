use serde::{Deserialize, Serialize};

// ── DB Row ──────────────────────────────────────────

/// Database row matching the `templates` table
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TemplateRow {
    pub id: i64,
    pub zalo_template_id: String,
    pub name: String,
    pub tag: Option<String>,
    pub template_type: Option<String>,
    pub params: Option<String>,
    pub preview_url: Option<String>,
    pub status: Option<String>,
    pub is_uid_template: Option<bool>,
    pub created_at: String,
}

// ── API / Frontend Types ────────────────────────────

/// Serializable version for the frontend (params parsed from JSON)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub id: i64,
    pub zalo_template_id: String,
    pub name: String,
    pub tag: Option<String>,
    pub template_type: Option<String>,
    pub params: Vec<TemplateParam>,
    pub preview_url: Option<String>,
    pub status: Option<String>,
    pub is_uid_template: Option<bool>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateParam {
    pub name: String,
    #[serde(rename = "param_type")]
    pub param_type: Option<String>,
    pub desc: Option<String>,
    pub optional: Option<bool>,
}

// ── Zalo API Response Types ─────────────────────────

#[derive(Debug, Deserialize)]
pub struct ZaloTemplateApiResponse {
    pub data: Option<Vec<ZaloTemplateItem>>,
    pub error: Option<i64>,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ZaloTemplateItem {
    pub template_id: Option<String>,
    pub template_name: Option<String>,
    pub tag: Option<String>,
    pub template_type: Option<String>,
    pub params: Option<Vec<ZaloTemplateParamResponse>>,
    pub preview_url: Option<String>,
    pub status: Option<String>,
    pub is_uid_template: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ZaloTemplateParamResponse {
    pub name: Option<String>,
    pub param_type: Option<String>,
    pub desc: Option<String>,
    pub optional: Option<bool>,
}

// ── UI Types ────────────────────────────────────────

/// Contact list info for the template mapping UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactListInfo {
    pub name: String,
    pub contacts_count: i64,
    pub sample_row: Vec<String>,
    pub headers: Vec<String>,
}

/// Result of a sync operation returned to the frontend
#[derive(Debug, Serialize, Deserialize)]
pub struct SyncResult {
    pub templates_count: usize,
    pub synced_at: String,
}

// ── Tests ───────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_serialization_roundtrip() {
        let template = Template {
            id: 1,
            zalo_template_id: "TPL001".to_string(),
            name: "Order Confirmation".to_string(),
            tag: Some("transaction".to_string()),
            template_type: Some("text".to_string()),
            params: vec![
                TemplateParam {
                    name: "customer_name".to_string(),
                    param_type: Some("string".to_string()),
                    desc: Some("Tên khách hàng".to_string()),
                    optional: Some(false),
                },
                TemplateParam {
                    name: "order_id".to_string(),
                    param_type: Some("string".to_string()),
                    desc: Some("Mã đơn hàng".to_string()),
                    optional: Some(false),
                },
            ],
            preview_url: Some("https://example.com/preview".to_string()),
            status: Some("active".to_string()),
            is_uid_template: Some(false),
            created_at: "2026-01-01 00:00:00".to_string(),
        };

        let json = serde_json::to_string(&template).unwrap();
        let deserialized: Template = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.id, 1);
        assert_eq!(deserialized.zalo_template_id, "TPL001");
        assert_eq!(deserialized.name, "Order Confirmation");
        assert_eq!(deserialized.tag, Some("transaction".to_string()));
        assert_eq!(deserialized.params.len(), 2);
        assert_eq!(deserialized.params[0].name, "customer_name");
        assert_eq!(deserialized.params[1].name, "order_id");
        assert_eq!(deserialized.status, Some("active".to_string()));
    }

    #[test]
    fn test_template_param_serialization() {
        let param = TemplateParam {
            name: "customer_name".to_string(),
            param_type: Some("string".to_string()),
            desc: Some("Tên khách hàng".to_string()),
            optional: Some(false),
        };

        let json = serde_json::to_string(&param).unwrap();
        let deserialized: TemplateParam = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.name, "customer_name");
        assert_eq!(deserialized.param_type, Some("string".to_string()));
        assert_eq!(deserialized.desc, Some("Tên khách hàng".to_string()));
        assert_eq!(deserialized.optional, Some(false));
    }

    #[test]
    fn test_zalo_template_api_response_parsing() {
        let json = r#"{
            "data": [
                {
                    "template_id": "TPL001",
                    "template_name": "Order Confirmation",
                    "tag": "transaction",
                    "template_type": "text",
                    "params": [
                        {"name": "customer_name", "param_type": "string", "desc": "Tên khách hàng", "optional": false}
                    ],
                    "preview_url": "https://example.com/preview",
                    "status": "active",
                    "is_uid_template": 0
                }
            ],
            "error": null,
            "message": null
        }"#;

        let response: ZaloTemplateApiResponse = serde_json::from_str(json).unwrap();
        assert!(response.error.is_none());
        assert!(response.data.is_some());

        let items = response.data.unwrap();
        assert_eq!(items.len(), 1);

        let item = &items[0];
        assert_eq!(item.template_id, Some("TPL001".to_string()));
        assert_eq!(item.template_name, Some("Order Confirmation".to_string()));
        assert_eq!(item.tag, Some("transaction".to_string()));
        assert_eq!(item.is_uid_template, Some(0));
        assert!(item.params.is_some());
        assert_eq!(item.params.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_zalo_template_api_response_error() {
        let json = r#"{
            "data": null,
            "error": -201,
            "message": "Invalid access token"
        }"#;

        let response: ZaloTemplateApiResponse = serde_json::from_str(json).unwrap();
        assert!(response.data.is_none());
        assert_eq!(response.error, Some(-201));
        assert_eq!(response.message, Some("Invalid access token".to_string()));
    }

    #[test]
    fn test_zalo_template_api_response_empty() {
        let json = r#"{
            "data": [],
            "error": null,
            "message": null
        }"#;

        let response: ZaloTemplateApiResponse = serde_json::from_str(json).unwrap();
        assert!(response.data.is_some());
        assert_eq!(response.data.unwrap().len(), 0);
    }

    #[test]
    fn test_zalo_template_item_with_uid_template() {
        let json = r#"{
            "template_id": "TPL002",
            "template_name": "Promotion Alert",
            "tag": "promotion",
            "is_uid_template": 1
        }"#;

        let item: ZaloTemplateItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.is_uid_template, Some(1));
        assert!(item.params.is_none());
        assert!(item.preview_url.is_none());
    }

    #[test]
    fn test_template_param_with_optional() {
        let json = r#"{"name": "note", "param_type": "string", "desc": "Ghi chú", "optional": true}"#;
        let param: TemplateParam = serde_json::from_str(json).unwrap();
        assert_eq!(param.optional, Some(true));
    }

    #[test]
    fn test_sync_result_serialization() {
        let result = SyncResult {
            templates_count: 5,
            synced_at: "2026-01-15T10:30:00Z".to_string(),
        };

        let json = serde_json::to_string(&result).unwrap();
        let deserialized: SyncResult = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.templates_count, 5);
        assert_eq!(deserialized.synced_at, "2026-01-15T10:30:00Z");
    }

    #[test]
    fn test_contact_list_info_serialization() {
        let info = ContactListInfo {
            name: "Import 2026-01-15".to_string(),
            contacts_count: 100,
            sample_row: vec!["84900000001".to_string(), "Nguyen Van A".to_string()],
            headers: vec!["Phone".to_string(), "Name".to_string()],
        };

        let json = serde_json::to_string(&info).unwrap();
        let deserialized: ContactListInfo = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.name, "Import 2026-01-15");
        assert_eq!(deserialized.contacts_count, 100);
        assert_eq!(deserialized.sample_row.len(), 2);
        assert_eq!(deserialized.headers.len(), 2);
    }
}

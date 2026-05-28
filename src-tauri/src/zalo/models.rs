use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct OaCredentials {
    pub id: i64,
    pub app_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub oa_id: Option<String>,
    pub oa_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OaInfoResponse {
    pub data: Option<OaInfo>,
    pub error: Option<i64>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OaInfo {
    #[serde(alias = "oa_id")]
    pub oa_id: Option<String>,
    #[serde(alias = "oa_name")]
    pub oa_name: Option<String>,
    pub id: Option<String>,
    pub name: Option<String>,
    pub avatar: Option<String>,
    pub daily_quota: Option<i64>,
}

impl OaInfo {
    pub fn get_oa_id(&self) -> Option<String> {
        self.oa_id.clone().or_else(|| self.id.clone())
    }

    pub fn get_oa_name(&self) -> Option<String> {
        self.oa_name.clone().or_else(|| self.name.clone())
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum ConnectionStatus {
    Connected,
    Expiring,
    Expired,
    Disconnected,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OAuthStatus {
    pub status: ConnectionStatus,
    pub oa_name: Option<String>,
    pub oa_id: Option<String>,
    pub expires_at: Option<i64>,
    pub expires_in_days: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct OAuthCredentialsRow {
    pub id: i64,
    pub app_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub oa_id: Option<String>,
    pub oa_name: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_status_serialization() {
        // Verify serialization round-trip
        let statuses = vec![
            ConnectionStatus::Connected,
            ConnectionStatus::Expiring,
            ConnectionStatus::Expired,
            ConnectionStatus::Disconnected,
        ];

        for status in &statuses {
            let json = serde_json::to_string(status).unwrap();
            let deserialized: ConnectionStatus = serde_json::from_str(&json).unwrap();
            assert_eq!(*status, deserialized);
        }
    }

    #[test]
    fn test_oauth_status_serialization() {
        let status = OAuthStatus {
            status: ConnectionStatus::Connected,
            oa_name: Some("Test OA".to_string()),
            oa_id: Some("12345".to_string()),
            expires_at: Some(1700000000),
            expires_in_days: Some(24),
        };

        let json = serde_json::to_string(&status).unwrap();
        let deserialized: OAuthStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.status, ConnectionStatus::Connected);
        assert_eq!(deserialized.oa_name.unwrap(), "Test OA");
    }

    #[test]
    fn test_oauth_status_disconnected() {
        let status = OAuthStatus {
            status: ConnectionStatus::Disconnected,
            oa_name: None,
            oa_id: None,
            expires_at: None,
            expires_in_days: None,
        };

        let json = serde_json::to_string(&status).unwrap();
        assert!(json.contains("Disconnected"));
    }

    #[test]
    fn test_token_response_deserialization() {
        let json = r#"{
            "access_token": "test_access_token_value",
            "refresh_token": "test_refresh_token_value",
            "expires_in": 86400
        }"#;

        let response: TokenResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.access_token, "test_access_token_value");
        assert_eq!(response.refresh_token, "test_refresh_token_value");
        assert_eq!(response.expires_in, 86400);
    }

    #[test]
    fn test_oa_info_getters() {
        // Test with oa_id/oa_name fields
        let info = OaInfo {
            oa_id: Some("OA001".to_string()),
            id: None,
            oa_name: Some("My OA".to_string()),
            name: None,
            avatar: None,
            daily_quota: Some(20000),
        };
        assert_eq!(info.get_oa_id(), Some("OA001".to_string()));
        assert_eq!(info.get_oa_name(), Some("My OA".to_string()));

        // Test with id/name fields fallback (alternative API version)
        let info2 = OaInfo {
            oa_id: None,
            id: Some("OA002".to_string()),
            oa_name: None,
            name: Some("My OA 2".to_string()),
            avatar: None,
            daily_quota: None,
        };
        assert_eq!(info2.get_oa_id(), Some("OA002".to_string()));
        assert_eq!(info2.get_oa_name(), Some("My OA 2".to_string()));
    }
}

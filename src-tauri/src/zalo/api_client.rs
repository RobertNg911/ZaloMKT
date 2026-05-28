use std::sync::Arc;
use super::oauth::OAuthManager;
use super::models::OaInfo;

/// Zalo API HTTP client with automatic token injection
pub struct ZaloApiClient {
    client: reqwest::Client,
    oauth_manager: Arc<OAuthManager>,
}

impl ZaloApiClient {
    pub fn new(oauth_manager: Arc<OAuthManager>) -> Self {
        Self {
            client: reqwest::Client::new(),
            oauth_manager,
        }
    }

    /// Get OA information (name, avatar, quota, etc.)
    pub async fn get_oa_info(&self) -> Result<OaInfo, String> {
        // Get a valid token (auto-refreshes if needed)
        let token = self.oauth_manager.ensure_valid_token().await?;

        let response = self
            .client
            .get("https://openapi.zalo.me/v2.0/oa/getoa")
            .header("access_token", &token)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch OA info: {}", e))?;

        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|e| format!("Failed to read OA info response: {}", e))?;

        // Check for token error (-201) and retry once
        if status.as_u16() == 401 || body.contains("-201") {
            log::info!("Token rejected, attempting refresh and retry");
            let token = self.oauth_manager.ensure_valid_token().await?;

            let response2 = self
                .client
                .get("https://openapi.zalo.me/v2.0/oa/getoa")
                .header("access_token", &token)
                .send()
                .await
                .map_err(|e| format!("Failed to fetch OA info on retry: {}", e))?;

            let body2 = response2
                .text()
                .await
                .map_err(|e| format!("Failed to read OA info retry response: {}", e))?;

            return parse_oa_info_response(&body2);
        }

        parse_oa_info_response(&body)
    }
}

fn parse_oa_info_response(body: &str) -> Result<OaInfo, String> {
    let info_response: Result<super::models::OaInfoResponse, _> = serde_json::from_str(body);

    match info_response {
        Ok(r) => match r.data {
            Some(info) => Ok(info),
            None => Err(format!(
                "OA info error: {:?} - {:?}",
                r.error, r.message
            )),
        },
        Err(e) => Err(format!("Failed to parse OA info response: {} - body: {}", e, body)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_oa_info_response_success() {
        let json = r#"{
            "data": {
                "oa_id": "123456789",
                "oa_name": "My Test OA",
                "avatar": "https://example.com/avatar.jpg",
                "daily_quota": 20000
            }
        }"#;

        let info = parse_oa_info_response(json).unwrap();
        assert_eq!(info.get_oa_id(), Some("123456789".to_string()));
        assert_eq!(info.get_oa_name(), Some("My Test OA".to_string()));
        assert_eq!(info.daily_quota, Some(20000));
    }

    #[test]
    fn test_parse_oa_info_response_error() {
        let json = r#"{
            "error": -201,
            "message": "Invalid access token"
        }"#;

        let result = parse_oa_info_response(json);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("-201"));
    }

    #[test]
    fn test_parse_oa_info_response_empty_data() {
        let json = r#"{
            "error": null,
            "message": null,
            "data": null
        }"#;

        let result = parse_oa_info_response(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_oa_info_response_alt_field_names() {
        // Some API versions return id/name instead of oa_id/oa_name
        let json = r#"{
            "data": {
                "id": "987654321",
                "name": "Alt OA Name"
            }
        }"#;

        let info = parse_oa_info_response(json).unwrap();
        assert_eq!(info.get_oa_id(), Some("987654321".to_string()));
        assert_eq!(info.get_oa_name(), Some("Alt OA Name".to_string()));
    }
}

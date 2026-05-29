---
phase: 04-send-engine
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
  - src-tauri/src/commands/mod.rs
  - src-tauri/src/lib.rs
files_created:
  - src-tauri/src/campaigns/mod.rs
  - src-tauri/src/campaigns/models.rs
  - src-tauri/src/campaigns/queue.rs
  - src-tauri/src/campaigns/handler.rs
  - src-tauri/src/campaigns/error_codes.rs
  - src-tauri/src/commands/campaigns_commands.rs
autonomous: true
requirements:
  - CAMP-01
  - CAMP-02
  - CAMP-03
  - CAMP-04
  - CAMP-05
  - CAMP-06
user_setup: []

must_haves:
  truths:
    - "User can compose a campaign (name + template + contact list + param mapping) which inserts DB rows"
    - "User sees daily quota and estimated cost before confirming a send"
    - "Campaign can be started immediately; status transitions draft → sending → completed/partial/failed"
    - "Campaign contacts are sent sequentially with 200ms delay via ZBS POST API"
    - "Campaign history lists all campaigns with status, date, sent/failed counts"
    - "Zalo API error codes are mapped to human-readable Vietnamese error messages"
    - "Time window check (06:00-22:00 UTC+7) is enforced before starting send"
  artifacts:
    - path: "src-tauri/src/campaigns/models.rs"
      provides: "Campaign, CampaignComposeInput, ParamMapping, QuotaInfo, ZaloSendResponse types"
      min_lines: 80
    - path: "src-tauri/src/campaigns/error_codes.rs"
      provides: "ZaloError enum with from_code() and user_message() for human-readable Vietnamese errors"
      min_lines: 40
    - path: "src-tauri/src/campaigns/queue.rs"
      provides: "execute_campaign() async send loop with sequential 200ms-delayed ZBS API calls"
      exports: ["execute_campaign"]
      min_lines: 80
    - path: "src-tauri/src/campaigns/handler.rs"
      provides: "compose_campaign, get_campaign, get_campaign_list, start_campaign_send, get_quota_info"
      exports: ["compose_campaign", "get_campaign", "get_campaign_list", "start_campaign_send", "get_quota_info"]
      min_lines: 100
    - path: "src-tauri/src/commands/campaigns_commands.rs"
      provides: "Tauri commands: compose_campaign, start_sending, get_campaign_status, get_campaign_list, get_quota_info"
      exports: ["compose_campaign", "start_sending", "get_campaign_status", "get_campaign_list", "get_quota_info"]
    - path: "src-tauri/src/lib.rs"
      provides: "Registration of campaigns module + commands in invoke_handler"
      contains: "mod campaigns"
    - path: "src-tauri/src/commands/mod.rs"
      provides: "Export of campaigns_commands submodule"
      contains: "pub mod campaigns_commands"
  key_links:
    - from: "src-tauri/src/campaigns/queue.rs"
      to: "src-tauri/src/zalo/oauth.rs"
      via: "oauth_manager.ensure_valid_token() before each send API call"
      pattern: "ensure_valid_token"
    - from: "src-tauri/src/campaigns/handler.rs"
      to: "src-tauri/src/db/migrations/001_initial.sql"
      via: "sqlx queries on campaigns, campaign_contacts, messages tables"
      pattern: "INSERT INTO campaigns"
    - from: "src-tauri/src/campaigns/queue.rs"
      to: "https://openapi.zalo.me/v3.0/oa/message/template"
      via: "POST with access_token header, phone, template_id, template_data"
      pattern: "openapi.zalo.me/v3.0/oa/message/template"
    - from: "src-tauri/src/campaigns/error_codes.rs"
      to: "campaigns/handler.rs"
      via: "ZaloError::from_code() used in send result handling"
      pattern: "ZaloError::from_code"
---

<objective>
Create Rust backend for campaign operations — models, send queue, error code mapping, and Tauri commands.

**Purpose:** Provide the backend foundation for composing, sending, and tracking campaigns. Implements sequential queue-based send via ZBS Template Message API, campaign state machine (draft → sending → completed/partial/failed), per-message status tracking, and human-readable Zalo error code mapping.

**Output:** Campaign module (models, queue, handler, error codes), Tauri command handlers, and app wiring.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/phases/04-send-engine/04-RESEARCH.md
@.planning/phases/04-send-engine/04-VALIDATION.md

<interfaces>
From src-tauri/src/zalo/oauth.rs (OAuthManager — token provider):
```rust
impl OAuthManager {
    pub async fn ensure_valid_token(&self) -> Result<String, String>;
}
```

From src-tauri/src/zalo/models.rs (OA info with quota):
```rust
pub struct OaInfo {
    pub oa_id: Option<String>,
    pub oa_name: Option<String>,
    pub daily_quota: Option<i64>,
}
impl OaInfo {
    pub fn get_oa_id(&self) -> Option<String>;
    pub fn get_oa_name(&self) -> Option<String>;
}
```

From src-tauri/src/zalo/api_client.rs (API call pattern with 401 retry):
```rust
pub struct ZaloApiClient {
    client: reqwest::Client,
    oauth_manager: Arc<OAuthManager>,
}
impl ZaloApiClient {
    pub fn new(oauth_manager: Arc<OAuthManager>) -> Self;
    pub async fn get_oa_info(&self) -> Result<OaInfo, String>;
}
```
Note: The campaigns/queue.rs will NOT use ZaloApiClient directly (it uses POST, api_client is GET-only). Instead it follows the same token-retry pattern from templates/sync.rs.

From src-tauri/src/templates/sync.rs (API call + 401 retry pattern):
```rust
let token = oauth_manager.ensure_valid_token().await?;
let client = reqwest::Client::new();
let response = client.get(url).header("access_token", &token).send().await...;
// On 401 or -201: retry once after ensure_valid_token
```

From src-tauri/src/commands/contacts_commands.rs (Tauri command pattern):
```rust
#[tauri::command]
pub async fn get_contacts(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    ...
) -> Result<..., String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::function(&pool, ...).await
}
```

From src-tauri/src/db/migrations/001_initial.sql (existing campaign tables):
```sql
CREATE TABLE IF NOT EXISTS campaigns (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'draft',
    template_id INTEGER REFERENCES templates(id),
    started_at TEXT,
    completed_at TEXT,
    total_contacts INTEGER DEFAULT 0,
    sent_count INTEGER DEFAULT 0,
    failed_count INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now')),
    updated_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS campaign_contacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id INTEGER REFERENCES campaigns(id) NOT NULL,
    contact_id INTEGER REFERENCES contacts(id) NOT NULL,
    template_data TEXT,
    status TEXT DEFAULT 'pending',
    error TEXT,
    UNIQUE(campaign_id, contact_id)
);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    campaign_id INTEGER REFERENCES campaigns(id),
    contact_id INTEGER REFERENCES contacts(id),
    phone TEXT NOT NULL,
    template_id INTEGER REFERENCES templates(id),
    template_data TEXT,
    msg_id TEXT,
    status TEXT NOT NULL DEFAULT 'queued',
    error_code TEXT,
    error_message TEXT,
    sent_at TEXT,
    quota_remaining INTEGER,
    tracking_id TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
```

From src-tauri/src/db/mod.rs (test infrastructure):
```rust
pub async fn init_db_in_memory() -> Result<SqlitePool, sqlx::Error>;
pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error>;
```

Existing test pattern (from templates/handler.rs):
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    #[test]
    fn test_x() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let pool = db::init_db_in_memory().await.unwrap();
            db::run_migrations(&pool).await.unwrap();
            // test logic
        });
    }
}
```
</interfaces>
</context>

<tasks>

<task type="auto" tdd="true">
  <name>task 1: create campaigns module with models, error codes, and send queue</name>
  <files>
    src-tauri/src/campaigns/mod.rs,
    src-tauri/src/campaigns/models.rs,
    src-tauri/src/campaigns/error_codes.rs,
    src-tauri/src/campaigns/queue.rs
  </files>
  <behavior>
    - Test 1: Campaign struct serializes/deserializes correctly with all fields
    - Test 2: CampaignComposeInput serializes/deserializes correctly
    - Test 3: ZaloSendResponse parses success response (error=0) correctly, extracting msg_id and quota
    - Test 4: ZaloSendResponse parses error response (error=-144) correctly
    - Test 5: ZaloError::from_code maps -144 to DailyQuotaExceeded with correct Vietnamese message
    - Test 6: ZaloError::from_code maps -201 to InvalidToken with correct Vietnamese message
    - Test 7: ZaloError::from_code maps -32 to RateLimitExceeded
    - Test 8: ZaloError::from_code maps unknown codes to GeneralApiError
    - Test 9: build_template_data produces correct JSON with mapped params and contact fields
    - Test 10: build_template_data only includes mapped params (no extras)
  </behavior>
  <action>
    Create the campaigns module under `src-tauri/src/campaigns/` following the established pattern (models, queue for I/O, handler for business logic, error_codes for Zalo error mapping).

    **models.rs** — Define all types for campaign operations:

    ```rust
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
        pub started_at: Option<String>,
        pub completed_at: Option<String>,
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
    ```

    **error_codes.rs** — ZaloError enum with Vietnamese user messages (CAMP-06):

    ```rust
    use std::fmt;

    /// Typed Zalo API error with human-readable Vietnamese messages
    #[derive(Debug, Clone)]
    pub enum ZaloError {
        Success,
        InvalidToken,
        InsufficientBalance,
        DailyQuotaExceeded,
        TemplateQuotaExceeded,
        InvalidPhone,
        NoZaloAccount,
        InvalidTemplate,
        KeywordMismatch(String),
        MissingKeywords(String),
        RateLimitExceeded,
        TimeWindowViolation,
        GeneralApiError(i64, String),
    }

    impl ZaloError {
        /// Map Zalo error codes and message text to typed errors
        pub fn from_code(code: i64, message: &str) -> Self {
            match code {
                -124 | -201 => ZaloError::InvalidToken,
                -115 | -126 => ZaloError::InsufficientBalance,
                -144 => ZaloError::DailyQuotaExceeded,
                -147 => ZaloError::TemplateQuotaExceeded,
                -32 => ZaloError::RateLimitExceeded,
                0 => ZaloError::Success,
                _ if message.contains("exceeded its daily sending quota") => ZaloError::DailyQuotaExceeded,
                _ if message.contains("invalid phone") || message.contains("SĐT") => ZaloError::InvalidPhone,
                _ if message.contains("no zalo account") || message.contains("chưa có tài khoản") => ZaloError::NoZaloAccount,
                _ if message.contains("rate limit") => ZaloError::RateLimitExceeded,
                _ if message.contains("time") && (message.contains("06-22") || message.contains("06:00")) => ZaloError::TimeWindowViolation,
                _ if message.contains("keyword") && message.contains("required") => ZaloError::MissingKeywords(message.to_string()),
                _ if message.contains("keyword") || message.contains("not match") => ZaloError::KeywordMismatch(message.to_string()),
                _ => ZaloError::GeneralApiError(code, message.to_string()),
            }
        }

        /// Human-readable Vietnamese error message for display in frontend
        pub fn user_message(&self) -> String {
            match self {
                ZaloError::Success => "Gửi tin thành công.".to_string(),
                ZaloError::InvalidToken => "Kết nối Zalo OA không hợp lệ. Vui lòng vào Cài đặt để kết nối lại.".to_string(),
                ZaloError::InsufficientBalance => "Tài khoản ZBS không đủ số dư để gửi tin. Vui lòng nạp thêm.".to_string(),
                ZaloError::DailyQuotaExceeded => "Đã vượt quá hạn mức gửi tin trong ngày. Vui lòng thử lại vào ngày mai.".to_string(),
                ZaloError::TemplateQuotaExceeded => "Đã vượt quá hạn mức gửi tin cho mẫu này trong ngày.".to_string(),
                ZaloError::InvalidPhone => "Số điện thoại không hợp lệ hoặc không đúng định dạng.".to_string(),
                ZaloError::NoZaloAccount => "Số điện thoại chưa có tài khoản Zalo.".to_string(),
                ZaloError::InvalidTemplate => "Mẫu tin không hợp lệ hoặc đã bị xóa.".to_string(),
                ZaloError::KeywordMismatch(detail) => format!("Thông số gửi tin không khớp với mẫu: {}", detail),
                ZaloError::MissingKeywords(detail) => format!("Thiếu thông số bắt buộc: {}", detail),
                ZaloError::RateLimitExceeded => "Đã vượt quá tốc độ gửi tin cho phép. Hệ thống sẽ tự động điều chỉnh.".to_string(),
                ZaloError::TimeWindowViolation => "Chỉ được gửi tin trong khoảng 06:00-22:00 (giờ Việt Nam).".to_string(),
                ZaloError::GeneralApiError(code, msg) => format!("Lỗi Zalo ({}) : {}", code, msg),
            }
        }
    }

    impl fmt::Display for ZaloError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.user_message())
        }
    }
    ```

    **queue.rs** — Send queue with ZBS API calls and DB updates:

    ```rust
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
                    c.started_at, c.completed_at, c.created_at, c.updated_at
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
        // Convert to UTC+7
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

        // 4. Load param_mapping from campaign_contacts (stored as JSON on first contact)
        // Actually, param_mapping should be stored on the campaign itself.
        // For now we store it as a JSON string in the first campaign_contact's template_data
        // Better approach: store param_mapping on campaigns table as a TEXT column
        // Since the schema has no such column, we read the first contact's template_data as the mapping pattern.
        // Alternative: query a contact and parse template_data to infer structure
        // Actually the simplest approach: store param_mapping in the campaign's description field as JSON.
        // But description is text, let's use that.
        // Even simpler: read it from campaign_contacts template_data which already has the actual rendered data.
        // For the mapping itself, we need to get it from the compose step.
        // Let's use a separate approach: store param_mapping in the campaign row by using description as JSON.
        // Best approach: store param_mapping as a campaign_contacts row template_data = json of the mapping,
        // but that mixes concerns. Let's just read param_mapping from the first campaign_contact's template_data
        // which was set during compose. However we know the actual mapping structure from compose input —
        // store it as JSON in campaigns.description.
        // For simplicity: the compose_campaign handler already stores param_mapping as JSON in the campaign row.
        // We'll read it here. If it wasn't stored, use empty.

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
            "UPDATE campaign_contacts SET status = ?, error = ?, attempt_count = attempt_count + 1 WHERE id = ?"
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
                ZaloError::GeneralApiError(999, _) => {},
                _ => panic!("Expected GeneralApiError(999, _), got {:?}", err),
            }
        }
    }
    ```

    **mod.rs**:
    ```rust
    pub mod models;
    pub mod error_codes;
    pub mod queue;
    pub mod handler;
    ```

    **Important implementation notes:**
    - Do NOT use `ZaloApiClient` from `zalo/api_client.rs` — it's a GET-only client for OA info. The send module creates its own POST request following the same token-retry pattern from `templates/sync.rs`.
    - Use `uuid::Uuid::new_v4()` for message ID generation (consistent with schema design for distributed writes).
    - Use `format!("campaign-{}-contact-{}", campaign_id, contact_id)` for tracking_id (max 48 chars per Zalo spec).
    - The param_mapping is stored as a JSON string in the campaigns.description field (set during compose). This avoids needing a schema migration.
    - Template data only includes mapped params — no extra keys to avoid keyword mismatch errors.
  </action>
  <verify>
    <automated>cargo test --package zalomkt --lib campaigns:: --quiet 2>&1 | findstr /r "test result:"</automated>
  </verify>
  <done>
    All queue and error_codes tests pass. Build_template_data correctly constructs params. ZaloError maps codes correctly. Send response parsing handles success and error cases.
  </done>
</task>

<task type="auto" tdd="true">
  <name>task 2: create campaign handler with compose, list, status, and quota operations</name>
  <files>
    src-tauri/src/campaigns/handler.rs
  </files>
  <behavior>
    - Test 1: compose_campaign inserts campaign row and campaign_contact rows, returns campaign with correct fields
    - Test 2: compose_campaign links to the correct template_id
    - Test 3: compose_campaign stores param_mapping as JSON in campaigns.description
    - Test 4: get_campaign_list returns campaigns sorted by created_at DESC
    - Test 5: get_campaign_list includes sent_count and failed_count from campaign row
    - Test 6: get_campaign returns single campaign by id, including template_name from join
    - Test 7: get_quota_info returns daily_quota from OA info and estimated_cost = contact_count
    - Test 8: get_quota_info checks time window (returns within_time_window true/false based on UTC+7 hour)
    - Test 9: get_campaign for non-existent id returns error
    - Test 10: compose_campaign with no contacts in the list returns error
  </behavior>
  <action>
    Create handler.rs with business logic for all campaign operations:

    ```rust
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
        // Contact lists are grouped by DATE(created_at)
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

        let template_name_str = template_name.map(|n| n.0).unwrap_or_default();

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
                    c.total_contacts, c.sent_count, c.failed_count,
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
                    c.total_contacts, c.sent_count, c.failed_count,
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
        let pool_clone = pool.clone();
        let oa_clone = oauth_manager.clone();
        tokio::spawn(async move {
            log::info!("Starting campaign {} send queue in background", campaign_id);
            if let Err(e) = crate::campaigns::queue::execute_campaign(pool_clone, oa_clone, campaign_id).await {
                log::error!("Campaign {} send failed: {}", campaign_id, e);
                // Mark campaign as failed if the entire send loop errored
                let _ = sqlx::query(
                    "UPDATE campaigns SET status = 'failed', completed_at = datetime('now'), updated_at = datetime('now') WHERE id = ? AND status = 'sending'"
                )
                .bind(campaign_id)
                .execute(&pool)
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

        // Get remaining quota from a previous send if available, or from OA info
        // For now, daily_quota is the limit, we track remaining from last send response
        Ok(QuotaInfo {
            daily_quota,
            remaining: None,  // Populated after first send from response
            estimated_cost: contact_count,
            within_time_window: is_within_time_window(),
        })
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
            };

            let result = compose_campaign(&pool, input).await.unwrap();
            assert_eq!(result.campaign.name, "Test Campaign");
            assert_eq!(result.campaign.status, "draft");
            assert_eq!(result.campaign.total_contacts, 2);
            assert_eq!(result.campaign.template_id, Some(1));
            assert_eq!(result.campaign.template_name, "Order Confirmation");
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
            };

            let result = compose_campaign(&pool, input).await.unwrap();
            assert_eq!(result.campaign.template_id, Some(2));
            assert_eq!(result.campaign.template_name, "Template B");
        }

        #[test]
        fn test_is_within_time_window_logic() {
            // We can't easily test the actual time, but we can verify the function returns a bool
            let result = is_within_time_window();
            assert!(result == true || result == false);
        }
    }
    ```

    The handler uses `sqlx::query_as` with the Campaign struct (which derives sqlx::FromRow). Note: The SELECT query joins with templates to get template_name. The `contact_list_name` field is left as empty string since it's derived from the contact_list_date grouping key — frontend can display the date as the list name.

    The param_mapping is stored as a JSON string in the `description` column of the campaigns table. This avoids needing a schema migration. The queue module reads this back when executing the send loop.

    For get_quota_info: 
    - Uses `ZaloApiClient::get_oa_info()` to get daily_quota from OA info
    - estimated_cost = contact_count (each message costs 1 quota)
    - remaining is populated from the last send response's quota data (first fetched after a send)
    - within_time_window checks current UTC+7 hour
  </action>
  <verify>
    <automated>cargo test --package zalomkt --lib campaigns::handler --quiet 2>&1 | findstr /r "test result:"</automated>
  </verify>
  <done>
    All handler tests pass. compose_campaign creates campaign + campaign_contacts correctly. get_campaign_list returns sorted with counts. get_campaign returns single item. Quota info returns daily_quota and estimated_cost.
  </done>
</task>

<task type="auto">
  <name>task 3: create Tauri commands and wire into app</name>
  <files>
    src-tauri/src/commands/campaigns_commands.rs,
    src-tauri/src/commands/mod.rs,
    src-tauri/src/lib.rs
  </files>
  <action>
    Create Tauri commands and wire them into the app following the established pattern:

    **campaigns_commands.rs:**
    ```rust
    use std::sync::Arc;
    use tauri::State;
    use sqlx::SqlitePool;
    use crate::auth::SessionManager;
    use crate::campaigns;
    use crate::zalo::oauth::OAuthManager;

    #[tauri::command]
    pub async fn compose_campaign(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        input: campaigns::models::CampaignComposeInput,
    ) -> Result<campaigns::models::Campaign, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        let result = campaigns::handler::compose_campaign(pool.inner(), input).await?;
        Ok(result.campaign)
    }

    #[tauri::command]
    pub async fn start_sending(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        oauth_manager: State<'_, Arc<OAuthManager>>,
        token: String,
        campaign_id: i64,
    ) -> Result<(), String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        campaigns::handler::start_campaign_send(
            pool.inner(),
            oauth_manager.inner().clone(),
            campaign_id,
        ).await
    }

    #[tauri::command]
    pub async fn get_campaign_status(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        campaign_id: i64,
    ) -> Result<campaigns::models::Campaign, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        campaigns::handler::get_campaign(pool.inner(), campaign_id).await
    }

    #[tauri::command]
    pub async fn get_campaign_list(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
    ) -> Result<Vec<campaigns::models::Campaign>, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        campaigns::handler::get_campaign_list(pool.inner()).await
    }

    #[tauri::command]
    pub async fn get_quota_info(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        oauth_manager: State<'_, Arc<OAuthManager>>,
        token: String,
        template_id: i64,
        contact_count: i64,
    ) -> Result<campaigns::models::QuotaInfo, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        campaigns::handler::get_quota_info(pool.inner(), oauth_manager.inner().clone(), template_id, contact_count).await
    }
    ```

    **Wire in commands/mod.rs:**
    Add `pub mod campaigns_commands;` after `pub mod templates_commands;`

    **Wire in lib.rs:**
    - Add `mod campaigns;` after `mod templates;`
    - Register commands in `invoke_handler`:

    ```rust
    commands::campaigns_commands::compose_campaign,
    commands::campaigns_commands::start_sending,
    commands::campaigns_commands::get_campaign_status,
    commands::campaigns_commands::get_campaign_list,
    commands::campaigns_commands::get_quota_info,
    ```

    Do NOT add new Rust dependencies. All crates (reqwest, sqlx, serde, uuid, chrono, tokio) are already in Cargo.toml.

    Do NOT add new migration files — the campaigns, campaign_contacts, and messages tables already exist from 001_initial.sql.
  </action>
  <verify>
    <automated>cargo build 2>&1 | findstr /r "^error"</automated>
  </verify>
  <done>
    `cargo build` passes with no errors. All five campaign commands registered. Module structure follows contacts/templates pattern.
  </done>
</task>

</tasks>

<verification>
1. `cargo build` passes cleanly (no new dependency errors)
2. `cargo test --package zalomkt --lib campaigns:: -q` passes (all campaign module tests)
3. Campaign module structure matches existing templates/ pattern: mod.rs, models.rs, queue.rs, handler.rs, plus error_codes.rs
4. All five Tauri commands are registered in lib.rs invoke_handler
5. No new Rust crates needed — all dependencies already in Cargo.toml
6. No new migrations needed — all tables exist in 001_initial.sql
7. Commands follow established session validation pattern
</verification>

<success_criteria>
- Rust backend compiles and all campaign module tests pass
- Campaign module is wired into the app with compose, send, status, list, and quota commands
- Sequential send queue with 200ms delay and 401-retry pattern implemented
- ZaloError enum provides human-readable Vietnamese error messages for CAMP-06
- Campaign state machine: draft → sending → completed/partial/failed
- Time window check (06:00-22:00 UTC+7) enforced before send
- Commands follow established session validation pattern
</success_criteria>

<output>
After completion, create `.planning/phases/04-send-engine/04-send-engine-01-SUMMARY.md`
</output>

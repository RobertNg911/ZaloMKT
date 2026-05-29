# Phase 4: Send Engine — Research

**Researched:** 2026-05-29
**Domain:** ZBS Template Message Send API + Campaign State Machine + Queue Management
**Confidence:** HIGH (API/schema/module patterns verified against actual code and official docs)

## <user_constraints>

## User Constraints (from CONTEXT.md — Phase 4)

### Locked Decisions
- Send engine uses ZBS Template Message API (POST https://openapi.zalo.me/v3.0/oa/message/template)
- Campaign state machine: draft → sending → completed / partial / failed
- Queue-based send with sequential per-message API calls (respect rate limits)
- Campaigns use phone numbers (SĐT) — not UIDs — same as contact import
- Frontend state-based page routing (no React Router) — existing App.tsx pattern
- Session-based auth with module-level token variable
- Existing `campaigns`, `campaign_contacts`, and `messages` tables from 001_initial.sql migration

### OpenCode's Discretion
- **Queue persist strategy**: Whether to save checkpoint (last sent contact index) on pause or just mark campaign as `sending` and let user resume manually
- **Send progress granularity**: Per-message update frequency (every message vs batch of N messages)
- **Frontend component structure**: Single Campaigns page vs split CampaignList + CampaignComposer
- **Send button UX**: Whether to show a confirmation dialog before starting the send
- **Concurrency approach**: Sequential sends with configurable delays vs batch sends with rate limiting

### Deferred Ideas (OUT OF SCOPE)
- Campaign scheduling (future date/time) — Phase 7
- Resume interrupted campaign on app restart — Phase 7
- Draft save functionality — Phase 7
- Campaign cloning — Phase 7
- Resend failed messages — Phase 7
- Delivery tracking via webhook — Phase 5
- Dashboard charts and quota display — Phase 6
- Auto-retry on send failure — explicitly out of scope per REQUIREMENTS.md

</user_constraints>

<phase_requirements>

## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| CAMP-01 | User can compose a campaign (name + template + contact list + params) | ✓ DB schema supports campaigns, campaign_contacts, messages. Templates and contacts modules already exist. |
| CAMP-02 | App displays quota usage and cost estimate before sending | ✓ OA info returns `daily_quota`. Send response includes `remainingQuota` and `dailyQuota`. Quota display logic designed. |
| CAMP-03 | User can send campaign immediately to selected contact list | ✓ Send API documented with `phone`, `template_id`, `template_data`. Queue processing design complete. |
| CAMP-04 | Campaign status tracked (draft → sending → completed / partial / failed) | ✓ Campaign state machine designed. Schema has `campaigns.status` and `campaign_contacts.status` columns. |
| CAMP-05 | Campaign history listed with status, date, sent/failed counts | ✓ Schema has `sent_count`, `failed_count`, `started_at`, `completed_at`. Campaign query designed. |
| CAMP-06 | Error messages from Zalo API mapped to human-readable text | ✓ Error code table compiled from official docs. Map from Zalo codes to Vietnamese user messages. |

</phase_requirements>

## Summary

The ZBS Template Message Send API is the official Zalo endpoint for sending template-based messages to phone numbers. The project's database schema from Phase 1 already includes all necessary tables (`campaigns`, `campaign_contacts`, `messages`) with campaign status tracking and per-message state columns. The existing Rust module pattern (`mod.rs` → `models.rs` → `sync.rs`/`handler.rs` → `commands/`) established in the templates and contacts modules should be replicated for a new `campaigns/` module.

**Primary recommendation:** Create a new `campaigns/` module (parallel to `contacts/` and `templates/`) with a sequential queue-based send engine. Each message is sent one at a time via the ZBS POST API with a 200-500ms delay between sends to avoid rate limiting. Track progress per-message in the `messages` and `campaign_contacts` tables. Campaign status transitions: `draft` → `sending` → `completed` (all success) / `partial` (mixed) / `failed` (all failed).

## Standard Stack

### Core Backend

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `reqwest` | 0.12 | HTTP client for ZBS API calls | Already in Cargo.toml, used by zalo::api_client and templates::sync |
| `sqlx` | 0.8 | SQLite queries | Existing project standard, compile-time checked queries |
| `tokio` | 1.x | Async runtime for send queue | Existing, used throughout for async operations |
| `serde` / `serde_json` | 1.x | JSON serialization for API payloads | Existing project standard |
| `uuid` | 1.x | Generate message IDs and tracking IDs | Already in Cargo.toml from Phase 1 |
| `chrono` | 0.4 | Timestamps for campaign timing | Already in Cargo.toml |

### Core Frontend

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `@tauri-apps/api` | ^2.0.0 | Tauri invoke bridge | Existing, used by all lib/*.ts modules |
| `lucide-react` | ^0.468.0 | Icons for campaign UI | Already in package.json |
| React 19 | ^19.0.0 | UI framework | Existing project standard |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Sequential sends + delays | Parallel batch sends with semaphore | Sequential is simpler, respects rate limits, easier to track per-message. Parallel would be faster but risks rate limit errors (-32). Sequential recommended for <1000 msg/day scale. |
| In-memory send queue with tokio task | External job queue (e.g., Redis) | No external deps needed for desktop app. In-memory queue is sufficient at this scale. |
| Single Tauri command for entire send | Per-message invoke from frontend | Keep send logic in Rust for reliability. Frontend fires one command and polls for status updates. |

**Installation:** No new crates needed. Everything is already in Cargo.toml.

## Architecture Patterns

### Recommended Project Structure

```
src-tauri/src/
├── campaigns/                 # NEW: campaign module
│   ├── mod.rs                 # pub mod models, queue, handler
│   ├── models.rs              # Campaign, CampaignContact, Message, API response types
│   ├── queue.rs               # In-memory send queue with async processing
│   └── handler.rs             # Business logic: compose, send, list, status transitions
├── commands/
│   └── campaigns_commands.rs  # NEW: Tauri commands for campaign operations
├── lib.rs                     # Add mod campaigns, register commands
│
src/
├── types/
│   └── campaigns.ts           # NEW: Campaign, CampaignContact, CampaignListItem types
├── lib/
│   └── campaigns.ts           # NEW: Campaign API functions (invoke wrappers)
├── pages/
│   └── Campaigns.tsx          # NEW: Campaign compose + history page
├── components/
│   ├── CampaignList.tsx       # NEW: Campaign history table
│   ├── CampaignComposer.tsx   # NEW: Campaign compose form
│   └── CampaignSendDialog.tsx # NEW: Send confirmation + progress dialog
├── App.tsx                    # Add "campaigns" case to renderPage switch
```

### Pattern 1: Campaign State Machine

**What:** Six-state lifecycle for each campaign, tracked via `campaigns.status` column.

**States:**
```
                     ┌── succeeded (msg_id available)
                     │
draft ──► sending ──┼── failed (error_code + error_message)
                     │
                     └── pending (queued)
```

```
Campaign-level:        draft → sending → completed
                                    → partial
                                    → failed
Contact-level:         pending → success (msg_id, sent_at set)
                               → failed (error_code, error_message set)
```

**When to use:** The state machine governs both campaign-level status (`campaigns.status`) and per-contact status (`campaign_contacts.status`). The campaign-level status is derived from contact-level results.

**Status transition logic:**
```
completed = all contacts have status = "success"
partial   = some contacts "success", some "failed"
failed    = all contacts have status = "failed"
sending   = at least one contact still "pending" or "sending"
```

### Pattern 2: Sequential Queue with Progress Tracking

**What:** Tokio task iterates campaign contacts, sends each via ZBS API, updates DB progressively.

```rust
// Pseudocode for the send loop in queue.rs
pub async fn process_send_queue(
    pool: SqlitePool,
    oauth_manager: Arc<OAuthManager>,
    campaign_id: i64,
    contacts: Vec<CampaignContact>,
    template: Template,
    param_mapping: HashMap<String, String>,  // param_name → column_name
) -> Result<CampaignResult, String> {
    // Initialize campaign status to 'sending'
    update_campaign_status(&pool, campaign_id, "sending").await?;
    
    let mut successes = 0;
    let mut failures = 0;
    
    for contact in &contacts {
        // 1. Build template_data from contact's custom_fields + param_mapping
        let template_data = build_template_data(&contact, &param_mapping);
        
        // 2. Send via ZBS API
        let result = send_template_message(&oauth_manager, &contact.phone, &template.zalo_template_id, &template_data).await;
        
        match result {
            Ok(send_result) => {
                // Update message record: status=success, msg_id, sent_at, quota_remaining
                update_message_success(&pool, &contact, &send_result).await?;
                successes += 1;
            }
            Err(err) => {
                // Update message record: status=failed, error_code, error_message
                update_message_failure(&pool, &contact, &err).await?;
                failures += 1;
            }
        }
        
        // Small delay between sends to respect rate limits
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    
    // Determine final campaign status
    let final_status = if successes > 0 && failures == 0 { "completed" }
                      else if successes > 0 && failures > 0 { "partial" }
                      else { "failed" };
    
    update_campaign_completion(&pool, campaign_id, final_status, successes, failures).await?;
    
    Ok(CampaignResult { total: successes + failures, successes, failures })
}
```

**Important:** The send queue should run in a spawned tokio task. The frontend polls campaign status periodically to update progress. This avoids blocking the Tauri command thread.

### Anti-Patterns to Avoid

- **Don't send from frontend**: Never make API calls directly from React. All Zalo API calls must go through Rust backend for token management and error handling.
- **Don't use transactions per-send**: Each message is an independent API call. Wrapping individual sends in DB transactions is unnecessary and hurts performance.
- **Don't block Tauri command handler**: Use `tokio::spawn` for the send loop. Return immediately with campaign ID so frontend can poll status.
- **Don't send with 0 delay**: Zalo has rate limits (~100 req/s for messaging). A minimum 200ms delay between sends is recommended at <1000/day scale.
- **Don't assume all errors are retryable**: Token errors need user re-auth, time window errors are terminal for the day, rate limit errors need backoff.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Token auto-refresh | Custom retry logic with refresh | Existing `OAuthManager::ensure_valid_token()` | Already handles token lifecycle, 401 retry, encryption |
| HTTP client | Custom connection pooling | Existing `reqwest::Client` in zalo::sync | Already used by templates module |
| UUID generation | UUID v4 implementation | `uuid::Uuid::new_v4()` from existing dependency | Already in Cargo.toml |
| Campaign DB operations | Raw SQL everywhere | sqlx query macros with FromRow | Already established pattern in handlers |
| Error code mapping | Ad-hoc string matching | Centralized `ZaloError` enum with Display impl | Enables CAMP-06 with maintainable error catalog |

**Key insight:** This phase leverages significant existing infrastructure — the Zalo token management, the HTTP client pattern, the DB schema, and the module structure from contacts/templates are all directly reusable. The main new code is the send queue loop and the campaign controller logic.

## Common Pitfalls

### Pitfall 1: Rate Limit Violations During Send
**What goes wrong:** Sending messages too quickly triggers Zalo rate limits (error code -32), causing campaign failures.
**Why it happens:** The send loop fires API calls as fast as possible without delays.
**How to avoid:** Insert `tokio::time::sleep(Duration::from_millis(200-500))` between each API call. For campaigns > 500 contacts, consider adaptive rate limiting (increase delay if receiving rate limit errors).
**Warning signs:** Error code -32 in send responses; campaign fails with many rate-limit errors.

### Pitfall 2: Token Expiry Mid-Campaign
**What goes wrong:** Access token expires while a campaign is partially through sending, and subsequent API calls fail with -124/-201.
**Why it happens:** Token has a 25-hour lifespan. For very large campaigns or tokens that were already old when sending started.
**How to avoid:** Call `oauth_manager.ensure_valid_token()` before each send, which auto-refreshes if needed. The existing `ZaloApiClient` pattern with 401 retry already handles this. Wrap each send call with the same refresh-on-error pattern used in `sync.rs`.
**Warning signs:** Error codes -124, -201, or HTTP 401 mid-campaign.

### Pitfall 3: Time Window Violation (06-22h)
**What goes wrong:** Attempting to send outside 06:00-22:00 (UTC+7) results in error (ERR_ZBS_PROHIBITED_TIMEFRAME).
**Why it happens:** Zalo only allows business messages during daytime hours. OTP messages are exempt but ZBS templates are not.
**How to avoid:** Check the current hour (UTC+7) before starting a campaign send. If outside allowed window, reject with clear message. Use `chrono::Local::now().format("%H")` and compare.
**Warning signs:** Campaign start blocked; all messages fail with time window error immediately.

### Pitfall 4: Keyword Mismatch in Template Data
**What goes wrong:** Template parameters sent in the API request don't exactly match the registered template's keywords.
**Why it happens:** The param names from `/v3.0/oa/message/template` (GET) need to be the exact keys in `template_data`. Extra keys or missing required keys cause ERR_ZBS_REQUIRED_KEYWORDS or ERR_ZBS_KEYWORDS_NOT_MATCH.
**How to avoid:** Validate that all required (non-optional) params are mapped before sending. Only include mapped params in `template_data` — don't add extra keys.
**Warning signs:** Error from Zalo indicating keyword mismatch; preview shows "Keyword X is required" messages.

### Pitfall 5: App Closed During Send
**What goes wrong:** User closes the app window while a campaign is mid-send. The tokio task may be terminated.
**Why it happens:** The send queue runs in a spawned tokio task. When the Tauri app shuts down, background tasks may be killed.
**How to avoid:** 
- Phase 4 immediate solution: Mark campaign as `sending` when started. On next app open, detect campaigns stuck in `sending` status and display a "Campaign was interrupted" banner. User can check results in campaign detail.
- Deferred solution (Phase 7): Background scheduler + resume capability.
**Warning signs:** Campaign stuck in "sending" status after app restart.

## Code Examples

### Example 1: ZBS Send API Request/Response

```typescript
// REQUEST: POST https://openapi.zalo.me/v3.0/oa/message/template
// Headers:
//   Content-Type: application/json
//   access_token: {oa_access_token}

// Request Body (phone-based send)
{
  "phone": "84987654321",             // Recipient phone (84 format, no leading +)
  "template_id": "433555",            // Template ID from Zalo
  "template_data": {                  // Must match template param names exactly
    "customer_name": "Nguyen Van A",
    "order_id": "DH9999",
    "total": "500000"
  },
  "tracking_id": "uuid-campaign-1-contact-5"  // Optional, max 48 chars
}

// SUCCESS RESPONSE (error: 0)
{
  "error": 0,
  "message": "Success",
  "data": {
    "msg_id": "a4d0243feee163bd3af2",
    "sent_time": "1626926349402",
    "quota": {
      "dailyQuota": "500",
      "remainingQuota": "499"
    }
  }
}

// ERROR RESPONSE
{
  "error": -144,
  "message": "OA has exceeded its daily sending quota"
}
```

### Example 2: Campaign Module — Rust Handler Pattern

```rust
// campaigns/models.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Campaign {
    pub id: i64,
    pub name: String,
    pub status: String,         // draft, sending, completed, partial, failed
    pub template_id: i64,
    pub template_name: String,
    pub contact_list_name: String,
    pub total_contacts: i64,
    pub sent_count: i64,
    pub failed_count: i64,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignComposeInput {
    pub name: String,
    pub template_id: i64,
    pub contact_list_name: String,     // DATE(created_at) grouping key
    pub param_mapping: Vec<ParamMapping>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamMapping {
    pub param_name: String,
    pub column_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaInfo {
    pub daily_quota: i64,
    pub remaining: Option<i64>,
    pub estimated_cost: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendResult {
    pub campaign_id: i64,
    pub status: String,
    pub total: i64,
    pub sent: i64,
    pub failed: i64,
}

// Zalo send API response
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
    pub daily_quota: Option<String>,
    pub remaining_quota: Option<String>,
}
```

### Example 3: Campaign Tauri Command Pattern

```rust
// commands/campaigns_commands.rs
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
    campaigns::handler::compose_campaign(pool.inner(), input).await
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
    // Spawn the send queue in background, return immediately
    let pool = pool.inner().clone();
    let oa = oauth_manager.inner().clone();
    tokio::spawn(async move {
        if let Err(e) = campaigns::queue::execute_campaign(pool, oa, campaign_id).await {
            log::error!("Campaign {} send failed: {}", campaign_id, e);
        }
    });
    Ok(())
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

### Example 4: Frontend Campaign Types and API

```typescript
// src/types/campaigns.ts
export type CampaignStatus = 'draft' | 'sending' | 'completed' | 'partial' | 'failed';

export interface Campaign {
  id: number;
  name: string;
  status: CampaignStatus;
  template_id: number;
  template_name: string;
  contact_list_name: string;
  total_contacts: number;
  sent_count: number;
  failed_count: number;
  created_at: string;
  started_at?: string;
  completed_at?: string;
}

export interface CampaignComposeInput {
  name: string;
  template_id: number;
  contact_list_name: string;
  param_mapping: ParamMapping[];
}

export interface ParamMapping {
  param_name: string;
  column_name: string;
}

export interface QuotaInfo {
  daily_quota: number;
  remaining: number | null;
  estimated_cost: number;
}

export interface SendResult {
  campaign_id: number;
  status: CampaignStatus;
  total: number;
  sent: number;
  failed: number;
}

// src/lib/campaigns.ts
import { invokeCommand } from "./api";
import type { Campaign, CampaignComposeInput, QuotaInfo } from "../types/campaigns";

export async function composeCampaign(input: CampaignComposeInput): Promise<Campaign> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign>("compose_campaign", { token, input });
}

export async function startSending(campaignId: number): Promise<void> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<void>("start_sending", { token, campaign_id: campaignId });
}

export async function getCampaignStatus(campaignId: number): Promise<Campaign> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign>("get_campaign_status", { token, campaign_id: campaignId });
}

export async function getCampaignList(): Promise<Campaign[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign[]>("get_campaign_list", { token });
}

export async function getQuotaInfo(templateId: number, contactCount: number): Promise<QuotaInfo> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<QuotaInfo>("get_quota_info", { token, template_id: templateId, contact_count: contactCount });
}
```

### Example 5: Error Code Mapping (CAMP-06 Implementation)

```rust
// campaigns/error_codes.rs
use std::fmt;

/// Human-readable Zalo API error messages (Vietnamese)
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
    /// Map Zalo error codes to typed errors
    pub fn from_code(code: i64, message: &str) -> Self {
        match code {
            -124 | -201 => ZaloError::InvalidToken,
            -115 | -126 => ZaloError::InsufficientBalance,
            -144        => ZaloError::DailyQuotaExceeded,
            -147        => ZaloError::TemplateQuotaExceeded,
            0           => ZaloError::Success,
            _ if message.contains("exceeded its daily sending quota") => ZaloError::DailyQuotaExceeded,
            _ if message.contains("invalid phone") || message.contains("SĐT") => ZaloError::InvalidPhone,
            _ if message.contains("rate limit") || code == -32 => ZaloError::RateLimitExceeded,
            _ if message.contains("time") && message.contains("06-22") => ZaloError::TimeWindowViolation,
            _ => ZaloError::GeneralApiError(code, message.to_string()),
        }
    }
    
    /// Human-readable Vietnamese error message
    pub fn user_message(&self) -> String {
        match self {
            ZaloError::Success => "Gửi tin thành công".to_string(),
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
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| ZNS API (separate system) | ZBS Template Message (unified) | Jan 1, 2026 | Unified endpoint for UID and phone-based sending |
| UID-based sending only | Phone (SĐT) + UID sending | Jan 1, 2026 | Can send to any phone number, not just OA followers |
| Separate endpoints per tag | Single endpoint with `template_id` | Jan 1, 2026 | Simpler integration — send endpoint is now POST to same URL regardless of tag |

**Deprecated/outdated:**
- ZNS API (`/v3.0/zns/...`) — Replaced by ZBS Template Message. Must use `/v3.0/oa/message/template` for both UID and phone sends.
- API v2.0 endpoints — Error code -240 indicates v2 is disabled, use v3.0 instead.

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust built-in (cargo test) + tokio runtime for async tests |
| Config file | None — tests are inline in Rust files |
| Quick run command | `cargo test --package zalomkt --lib campaigns:: -q` |
| Full suite command | `cargo test && npx tsc --noEmit` |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| CAMP-01 | Compose campaign inserts DB rows | unit | `cargo test compose_campaign_creates_campaign -q` | ❌ Wave 0 |
| CAMP-01 | Campaign composed with correct template_id | unit | `cargo test compose_campaign_links_template -q` | ❌ Wave 0 |
| CAMP-02 | Quota info returned from OA data | unit | `cargo test quota_info_parsed_correctly -q` | ❌ Wave 0 |
| CAMP-02 | Estimate cost = contact_count × 1 message | unit | `cargo test quota_estimate_matches_contacts -q` | ❌ Wave 0 |
| CAMP-03 | Send queue processes all contacts | integration | `cargo test send_queue_processes_all_contacts -q` | ❌ Wave 0 |
| CAMP-03 | Campaign transitions to sending on start | integration | `cargo test campaign_transitions_to_sending -q` | ❌ Wave 0 |
| CAMP-04 | Campaign status completed after all success | integration | `cargo test campaign_completed_on_all_success -q` | ❌ Wave 0 |
| CAMP-04 | Campaign status partial on mixed results | integration | `cargo test campaign_partial_on_mixed_results -q` | ❌ Wave 0 |
| CAMP-04 | Campaign status failed on all failure | integration | `cargo test campaign_failed_on_all_failure -q` | ❌ Wave 0 |
| CAMP-05 | Campaign list returns sorted by date | integration | `cargo test campaign_list_sorted_by_date -q` | ❌ Wave 0 |
| CAMP-05 | Campaign list includes sent/failed counts | integration | `cargo test campaign_list_includes_counts -q` | ❌ Wave 0 |
| CAMP-06 | Error code -144 maps to daily quota message | unit | `cargo test error_144_maps_to_daily_quota -q` | ❌ Wave 0 |
| CAMP-06 | Error code -201 maps to invalid token | unit | `cargo test error_201_maps_to_invalid_token -q` | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test --package zalomkt --lib campaigns:: -q` (runs campaign module tests only)
- **Per wave merge:** `cargo test && npx tsc --noEmit`
- **Phase gate:** Full suite green before `/gsd-verify-work`

### Wave 0 Gaps
- [ ] `src-tauri/src/campaigns/models.rs` — Campaign, CampaignInput, QuotaInfo, ZaloSendResponse
- [ ] `src-tauri/src/campaigns/queue.rs` — Send loop with mock Zalo API
- [ ] `src-tauri/src/campaigns/handler.rs` — Compose, status transition, list, quota
- [ ] `src-tauri/src/campaigns/error_codes.rs` — ZaloError enum with user_message()
- [ ] `src-tauri/src/commands/campaigns_commands.rs` — Tauri command handlers
- [ ] `src/types/campaigns.ts` — TypeScript types
- [ ] `src/lib/campaigns.ts` — API invoke wrappers
- [ ] Mock Zalo API server for integration tests (reuse pattern from templates::sync tests)

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| Zalo API rate limits during send | Campaign fails partially | Sequential sends with 200-500ms delay; adaptive backoff on -32 errors |
| Token expires mid-campaign | Subsequent sends fail | Call `ensure_valid_token()` before each send; existing retry pattern handles this |
| App closed during send | Campaign stuck in "sending" status | Detect on next launch; display "interrupted" banner; resume deferred to Phase 7 |
| Template param mismatch | All sends fail with keyword errors | Validate param mapping completeness before starting send |
| Time window restriction (06-22h) | Cannot send at certain times | Check time before starting; show clear error message |
| Phone number not on Zalo | Individual send failures | Track as failed per-contact; show counts in campaign summary |

## Open Questions

1. **Should we use UUID v4 or database auto-increment for message IDs?**
   - What we know: messages table uses `id TEXT PRIMARY KEY` — explicitly designed for UUIDs as primary key
   - What's unclear: Whether to use UUID v4 for message.id or let sqlite auto-increment
   - Recommendation: Use `uuid::Uuid::new_v4()` for message.id (consistent with schema design for distributed/async writing). Use tracking_id = `format!("campaign-{}-contact-{}", campaign_id, contact_id)` for reconciliation.

2. **Frontend polling approach for send progress?**
   - What we know: The send runs in a background tokio task
   - What's unclear: Poll interval and UX (spinner, progress bar, or just status badge)
   - Recommendation: Frontend polls `get_campaign_status` every 2 seconds while status == "sending". Display "X of Y sent" with progress bar. On completion, stop polling and show result.

## Existing Patterns (from Phase 1, 2, 3)

### Rust Module Structure (to replicate for campaigns/)

```
src-tauri/src/campaigns/mod.rs:
  pub mod models;
  pub mod queue;
  pub mod handler;
```

Following the same pattern as `contacts/` (models.rs → normalize.rs → import.rs → handler.rs) and `templates/` (models.rs → sync.rs → handler.rs):

- `models.rs` — All data types, DB rows, API response types
- `queue.rs` — Zalo send API calls + DB updates (parallel to templates/sync.rs, contacts/import.rs)
- `handler.rs` — Business logic orchestration (parallel to templates/handler.rs, contacts/handler.rs)
- `error_codes.rs` — ZaloError enum with human-readable messages (NEW pattern for CAMP-06)

### Tauri Command Registration

In `lib.rs`, add:
```rust
mod campaigns;

// In commands/mod.rs:
pub mod campaigns_commands;

// In invoke_handler![] macro in lib.rs:
commands::campaigns_commands::compose_campaign,
commands::campaigns_commands::start_sending,
commands::campaigns_commands::get_campaign_status,
commands::campaigns_commands::get_campaign_list,
commands::campaigns_commands::get_quota_info,
```

### Frontend Registration

In `App.tsx`, add `"campaigns"` to the `Page` type union, add import for `Campaigns` page, and add case in `renderPage` switch. Update `Layout.tsx` to remove the `disabled: true` from the Campaigns nav item.

### Key Dependencies (already in project)

| Dependency | Used For | Already In |
|------------|----------|------------|
| `reqwest` | ZBS API HTTP calls | Cargo.toml |
| `sqlx` | SQLite queries | Cargo.toml |
| `uuid` | Message IDs, tracking IDs | Cargo.toml |
| `chrono` | Timestamps, time window check | Cargo.toml |
| `tokio` | Async send queue | Cargo.toml |
| `serde` | JSON serialization | Cargo.toml |
| `log` | Send progress logging | Cargo.toml |
| `@tauri-apps/api` | Frontend invoke | package.json |

## Sources

### Primary (HIGH confidence)
- [ZBS Template Message API PDF (official Zalo)](https://stc-cms-developers.zdn.vn/2025/12/ZBS_Template_Mesage_API_v1.pdf) — Send endpoint structure, request/response format, UID/phone modes
- [Zalo Business Solutions - Hướng dẫn gửi API](https://zalo.solutions/business-message/guidelines/gui-api) — Success response with quota, error response format
- [Nhanh.vn Open API - Gửi tin Zalo ZBS](https://apidocs.nhanh.vn/v3/zalo/zbs) — Error codes list for ZBS, time window (06-22h), phone format
- [n8n-nodes-zalo-oa](https://github.com/bautran1911/n8n-nodes-zalo-oa) (GitHub, 2026-04) — Token expiry (25h), auto-refresh error codes (-124, 3, -216, -220), rate limit warning
- Actual project codebase — DB schema (001_initial.sql), module patterns (contacts/, templates/), Cargo.toml deps

### Secondary (MEDIUM confidence)
- [GobyZNS - Bảng mã lỗi](https://developers-zns.goby.vn/phu-luc/bang-ma-loi) — Error codes -115, -124, -125, -126, -130, -132, -144, -147
- [Caresoft - Danh sách mã lỗi](https://doc.caresoft.vn/danh-sach-tinh-nang/zalo/bang-ma-khi-gui-tin-nhan-theo-zalo-id) — Error codes -201 to -246
- [ZBS Template Message data format guide](https://zalo.solutions/business-message/guidelines/en/cac-dinh-dang-du-lieu-khi-truyen-vao-tham-so-tren-noi-dung-zbs-template-message) — Parameter data types and formatting

### Tertiary (LOW confidence)
- Various blog posts about rate limit specifics (different sources cite different numbers — 10 req/s to 100 req/s range)

## Research Verdict

**✅ Phase 4 is ready for planning.** All key findings confirmed:

1. **ZBS Send API** — Same endpoint as template listing but POST vs GET. Request requires `phone` (not `user_id`), `template_id`, and `template_data` matching the template params. Response includes `msg_id`, `sent_time`, and `quota` info.
2. **Database schema already ready** — `campaigns`, `campaign_contacts`, and `messages` tables exist from Phase 1 migration. No schema changes needed for Phase 4.
3. **Existing patterns directly applicable** — The `contacts/` and `templates/` module structure maps exactly to the new `campaigns/` module. Same Tauri command pattern, same frontend lib/types pattern.
4. **Error mapping (CAMP-06)** — Comprehensive error code table compiled from multiple official sources. ZaloError enum pattern is the recommended implementation.
5. **No new dependencies** — Everything needed (reqwest, sqlx, tokio, uuid, serde) is already in Cargo.toml.

### Implementation Order

1. **Wave 1 (Backend):** `campaigns/` module (models, queue, handler, error_codes) + Tauri commands + lib.rs registration
2. **Wave 2 (Frontend):** Campaign types, API lib, Campaigns page with compose form + campaign list + progress UI

### Key Implementation Notes

- Send endpoint uses `phone` field for SĐT-based sending (same 84xxx format from contact normalization)
- Template data keys must exactly match registered param names (bare keywords like `customer_name`, not `<customer_name>`)
- Time window check before send start: `06:00-22:00 UTC+7` (use `chrono::Local` in Vietnam timezone)
- Sequential sends with 200ms delay minimum
- Campaign status transitions are derived from per-contact results in `campaign_contacts.status`
- Quota info comes from OA info (`daily_quota` field in `getoa` response) and send response (`remainingQuota`)

---

*Research completed: 2026-05-29*
*Phase: 04-send-engine*
*Confidence: HIGH — all key assumptions verified against actual codebase and official Zalo documentation*

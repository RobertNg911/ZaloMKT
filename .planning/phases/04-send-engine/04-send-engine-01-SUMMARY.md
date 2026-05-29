---
phase: 04-send-engine
plan: 01
subsystem: backend, api
tags: campaigns, send-engine, zalo-api, error-codes, queue

requires:
  - phase: 01-foundation
    provides: DB schema (campaigns, campaign_contacts, messages tables), session-based auth
  - phase: 02-contact-import
    provides: Contacts module with phone normalization and custom_fields
  - phase: 03-template-integration
    provides: Templates module, ZaloApiClient, OAuthManager::ensure_valid_token pattern, sync module API call pattern

provides:
  - Campaign module (models, queue, handler, error_codes)
  - Sequential send queue with 200ms delay and 401-retry pattern
  - ZaloError enum with human-readable Vietnamese error messages (CAMP-06)
  - Campaign state machine: draft → sending → completed/partial/failed
  - Time window enforcement (06:00-22:00 UTC+7)
  - 5 Tauri commands: compose_campaign, start_sending, get_campaign_status, get_campaign_list, get_quota_info

affects:
  - 04-send-engine Wave 2 (frontend)
  - Phase 5 (webhook/delivery)
  - Phase 6 (dashboard)

tech-stack:
  added: []
  patterns:
    - New campaigns/ module following contacts/templates module structure
    - ZaloError enum with Vietnamese user messages for API error mapping
    - Sequential tokio::spawn send queue with per-message DB updates
    - Param mapping stored as JSON in campaigns.description field

key-files:
  created:
    - src-tauri/src/campaigns/mod.rs
    - src-tauri/src/campaigns/models.rs
    - src-tauri/src/campaigns/error_codes.rs
    - src-tauri/src/campaigns/queue.rs
    - src-tauri/src/campaigns/handler.rs
    - src-tauri/src/commands/campaigns_commands.rs
  modified:
    - src-tauri/src/commands/mod.rs
    - src-tauri/src/lib.rs

key-decisions:
  - "Param mapping stored as JSON in campaigns.description field (avoids schema migration)"
  - "Send queue runs in tokio::spawn background task - frontend polls status"
  - "ZaloApiClient not used for sends - queue.rs creates own POST request following templates/sync.rs 401-retry pattern"
  - "UUID v4 for message.id (consistent with schema design for distributed writes)"
  - "tracking_id format: campaign-{campaign_id}-contact-{contact_id} (max 48 chars per Zalo spec)"
  - "Excluded attempt_count column from campaign_contacts UPDATE (column does not exist in schema)"

patterns-established:
  - "Campaign module structure: mod.rs → models.rs + error_codes.rs + queue.rs + handler.rs"
  - "Error code mapping: ZaloError enum with from_code() and user_message() for CAMP-06"
  - "Send API call: direct reqwest POST with 401-retry (not ZaloApiClient which is GET-only)"
  - "TDD with inline #[cfg(test)] mod tests following existing tokio::test pattern"

requirements-completed:
  - CAMP-01
  - CAMP-02
  - CAMP-03
  - CAMP-04
  - CAMP-05
  - CAMP-06

duration: 42min
completed: 2026-05-29
---

# Phase 4 Plan 01: Send Engine Backend Summary

**Campaign module (models, error codes, send queue, handler) with sequential queue-based ZBS API send, ZaloError Vietnamese mapping, and 5 Tauri commands wired into the app**

## Performance

- **Duration:** 42 min
- **Started:** 2026-05-29T07:45:30Z
- **Completed:** 2026-05-29T08:27:00Z
- **Tasks:** 3
- **Files modified:** 8 (6 created, 2 modified)

## Accomplishments

- Campaign models (Campaign, CampaignComposeInput, ParamMapping, QuotaInfo, ComposeResult, ContactWithData, ZaloSendResponse, CampaignResult)
- ZaloError enum with 13 variants and Vietnamese human-readable messages (CAMP-06) with code-based and message-based matching
- `build_template_data` function that constructs template_data JSON from param mappings (only includes mapped params to avoid keyword mismatch)
- `send_template_message` with 401-retry pattern identical to templates/sync.rs
- `execute_campaign` send loop: loads campaign + contacts, transitions draft→sending, sequential sends with 200ms delay, per-message DB status updates, final status determination (completed/partial/failed)
- `compose_campaign` handler: validates template, finds contacts by DATE(created_at), inserts campaign + campaign_contacts, stores param_mapping as JSON in description
- `get_campaign` / `get_campaign_list` with template_name join
- `start_campaign_send`: validates draft status + time window, spawns background tokio task
- `get_quota_info`: daily_quota from OA info, estimated_cost = contact_count
- `is_within_time_window`: UTC+7 hour check (06:00-22:00)
- 5 Tauri commands with session validation pattern
- 35 unit tests across all modules passing

## Task Commits

Each task was committed atomically:

1. **Task 1: Create campaigns module with models, error codes, and send queue** - `c4db8d2` (feat)
2. **Task 2: Create campaign handler with compose, list, status, and quota operations** - `38ef21c` (feat)
3. **Task 3: Create Tauri commands and wire into app** - `2932868` (feat)

**Plan metadata:** `pending` (docs: complete plan)

*Note: TDD tasks have tests embedded inline in module files.*

## Files Created/Modified

- `src-tauri/src/campaigns/mod.rs` - Module declarations (models, error_codes, queue, handler)
- `src-tauri/src/campaigns/models.rs` - Campaign, CampaignComposeInput, ParamMapping, QuotaInfo, ContactWithData, ZaloSendResponse, CampaignResult types
- `src-tauri/src/campaigns/error_codes.rs` - ZaloError enum with from_code() and Vietnamese user_message()
- `src-tauri/src/campaigns/queue.rs` - build_template_data, send_template_message, parse_send_response, execute_campaign, update_contact_status
- `src-tauri/src/campaigns/handler.rs` - compose_campaign, get_campaign, get_campaign_list, start_campaign_send, get_quota_info, is_within_time_window
- `src-tauri/src/commands/campaigns_commands.rs` - 5 Tauri commands with session validation
- `src-tauri/src/commands/mod.rs` - Added `pub mod campaigns_commands`
- `src-tauri/src/lib.rs` - Added `mod campaigns` and 5 command registrations in invoke_handler

## Decisions Made

- **Param mapping stored as JSON in campaigns.description field** - avoids needing a schema migration. The queue module reads this back when executing the send loop.
- **Send queue runs in tokio::spawn background task** - frontend polls `get_campaign_status` for progress updates. This avoids blocking the Tauri command thread.
- **Direct reqwest POST for sends** - ZaloApiClient is GET-only (for OA info). queue.rs creates its own POST request following the same 401-retry pattern from templates/sync.rs.
- **UUID v4 for message.id** - consistent with schema design for distributed/async writes. tracking_id uses format `campaign-{id}-contact-{id}`.
- **attempt_count excluded from campaign_contacts** - column doesn't exist in 001_initial.sql schema, removed from SQL query.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed test assertions expecting wrong error code sign**
- **Found during:** task 1 (create models, error_codes, queue)
- **Issue:** Plan's test code expected `GeneralApiError(999, _)` but `from_code` preserves the negative sign (-999), causing test failures
- **Fix:** Updated test assertions to match `GeneralApiError(-999, _)`
- **Files modified:** `src-tauri/src/campaigns/error_codes.rs`, `src-tauri/src/campaigns/queue.rs`
- **Verification:** Both tests now pass
- **Committed in:** c4db8d2 (part of task 1 commit)

**2. [Rule 1 - Bug] Removed attempt_count from campaign_contacts UPDATE SQL**
- **Found during:** task 1 (queue.rs implementation)
- **Issue:** Plan's `update_contact_status` referenced `attempt_count = attempt_count + 1` but the column does not exist in the existing schema (001_initial.sql)
- **Fix:** Removed `attempt_count` reference from SQL query
- **Files modified:** `src-tauri/src/campaigns/queue.rs`
- **Verification:** Test suite passes, no DB errors
- **Committed in:** c4db8d2 (part of task 1 commit)

**3. [Rule 3 - Blocking] Fixed async move closure reference in start_campaign_send**
- **Found during:** task 2 (handler.rs compilation)
- **Issue:** Inside `tokio::spawn(async move { ... })`, `&pool` was `&&SqlitePool` which doesn't implement sqlx's `Executor` trait. The original `pool: &SqlitePool` was captured by the move closure, and `&pool` created a double reference.
- **Fix:** Introduced `pool_send` variable (owned clone), used inside closure as `&pool_send`
- **Files modified:** `src-tauri/src/campaigns/handler.rs`
- **Verification:** Build passes, tests pass
- **Committed in:** 38ef21c (part of task 2 commit)

---

**Total deviations:** 3 auto-fixed (2 bugs, 1 blocking)
**Impact on plan:** All auto-fixes necessary for correctness. No scope creep.

## Issues Encountered

- **Unused variable warnings handled:** `template_name_str` was declared but unused (removed). `pool` and `template_id` in `get_quota_info_internal` have underscore prefixes for future use.
- **Test naming for error codes:** Plan's test expectations for `GeneralApiError(999, _)` needed correction to `GeneralApiError(-999, _)` since `from_code` preserves the original negative error code.
- **async move closure capture:** The `start_campaign_send` function's `tokio::spawn` block needed careful variable naming to avoid double-reference issues with sqlx `Executor`.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Campaign backend complete: compose, send queue, status tracking, history listing, quota info
- Ready for Wave 2 (frontend): Campaigns page with compose form, campaign list, send confirmation dialog, progress polling
- Frontend will consume 5 Tauri commands via invoke wrappers
- TypeScript types need to be created: `src/types/campaigns.ts`, `src/lib/campaigns.ts`
- Campaigns page component in `src/pages/Campaigns.tsx` with App.tsx routing
- Nav item needs re-enabling in Layout.tsx

---
*Phase: 04-send-engine*
*Completed: 2026-05-29*

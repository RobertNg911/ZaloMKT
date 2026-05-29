---
phase: 05-webhook-delivery-tracking
plan: 01
subsystem: api, database, backend
tags: webhook, tiny_http, hmac, sha2, sqlx, idempotency, tauri-commands
requires:
  - phase: 04-send-engine
    provides: messages table with msg_id and status
provides:
  - Persistent embedded webhook server on port 9200
  - HMAC-SHA256 MAC verification for Zalo webhook authenticity
  - Idempotent event processing (INSERT OR IGNORE + UNIQUE index)
  - Delivery event → messages.status='delivered' update
  - Campaign delivered_count atomic increment
  - get_webhook_events command for audit/debug
  - get_campaign_messages command for per-message delivery status
  - Delivered_count in campaign list and detail queries
affects: [06-dashboard-monitoring]
tech-stack:
  added: [hmac 0.12, sha2 0.10, hex 0.4]
  patterns: [Embedded HTTP server with tiny_http (std::thread + tokio runtime), HMAC-SHA256 MAC verification, Idempotent INSERT OR IGNORE with UNIQUE index]
key-files:
  created:
    - src-tauri/src/db/migrations/003_webhook_unique.sql
    - src-tauri/src/webhook/mod.rs
    - src-tauri/src/webhook/models.rs
    - src-tauri/src/webhook/server.rs
    - src-tauri/src/webhook/handler.rs
    - src-tauri/src/commands/webhook_commands.rs
  modified:
    - src-tauri/Cargo.toml
    - src-tauri/src/campaigns/models.rs
    - src-tauri/src/campaigns/handler.rs
    - src-tauri/src/commands/mod.rs
    - src-tauri/src/lib.rs
key-decisions:
  - "Embedded HTTP server on port 9200 (separate from OAuth callback on 9199)"
  - "HMAC-SHA256 via hmac+sha2 crates instead of heavier ring crate"
  - "Idempotency via INSERT OR IGNORE + UNIQUE(event_name, msg_id) index"
  - "tokio runtime Handle for async sqlx queries from std::thread (block_on)"
  - "Separate handler threads per request (tiny_http is synchronous)"
  - "Always return 200 even on errors (Zalo 5s timeout requirement)"
  - "Delivery events update both messages.status and campaigns.delivered_count atomically"
requirements-completed:
  - DASH-05
  - DASH-06
duration: 19 min
completed: 2026-05-29
---

# Phase 5 Plan 01: Webhook & Delivery Tracking Backend Summary

**Embedded tiny_http webhook server with HMAC-SHA256 MAC verification, idempotent event processing, atomic delivery_count updates, and per-message delivery status querying**

## Performance

- **Duration:** 19 min
- **Started:** 2026-05-29T08:44:00Z (UTC)
- **Completed:** 2026-05-29T09:03:00Z (UTC)
- **Tasks:** 3
- **Files modified:** 11

## Accomplishments

- **Webhook module** (`webhook/`) with server.rs, handler.rs, models.rs — persistent tiny_http server on port 9200, path /webhook
- **HMAC-SHA256 MAC verification** — verifies `x-zevent-signature` header against raw request body using ZALO_SECRET_KEY; returns 401 on mismatch
- **Idempotent event processing** — UNIQUE(event_name, msg_id) index + INSERT OR IGNORE prevents duplicate event processing
- **Delivery event handling** — `user_received_message`/`user_seen_message` events update messages.status→'delivered' with timestamp and atomically increment campaigns.delivered_count
- **Campaign model update** — delivered_count field added to Campaign struct, included in all SELECT queries
- **get_campaign_messages** — new handler and Tauri command returning per-message status (id, phone, status, error, sent_at, delivered_at)
- **get_webhook_events** — new Tauri command for audit/debug webhook event log
- **start_webhook_server** — Tauri command exposed for manual restart; auto-started on app launch with 2s delay

## Task Commits

Each task was committed atomically:

| Task | Name | Commit | Type |
|------|------|--------|------|
| 1 | Migration, webhook skeleton, hmac deps | `6bbd375` | chore |
| 2 | Webhook server + event handler | `758329b` | feat |
| 3 | Wire webhook, campaign queries, Tauri commands | `0cfdc46` | feat |

**Plan metadata:** (pending)

## Files Created/Modified

### New Files
- `src-tauri/src/db/migrations/003_webhook_unique.sql` - UNIQUE(event_name, msg_id) index for idempotency
- `src-tauri/src/webhook/mod.rs` - Module declarations (models, server, handler)
- `src-tauri/src/webhook/models.rs` - WebhookPayload, EventProcessResult, WebhookEventRow, MessageInfo types
- `src-tauri/src/webhook/server.rs` - Persistent tiny_http server, MAC verification, request handling
- `src-tauri/src/webhook/handler.rs` - Event processing with idempotent DB updates and delivery tracking
- `src-tauri/src/commands/webhook_commands.rs` - Tauri commands for webhook and delivery status

### Modified Files
- `src-tauri/Cargo.toml` - Added hmac, sha2, hex dependencies
- `src-tauri/src/campaigns/models.rs` - Added delivered_count to Campaign struct
- `src-tauri/src/campaigns/handler.rs` - Added delivered_count to SQL queries, added get_campaign_messages
- `src-tauri/src/commands/mod.rs` - Added webhook_commands module declaration
- `src-tauri/src/lib.rs` - Added webhook module, server autostart, 3 new command registrations

## Decisions Made

- **Embedded tiny_http + tokio runtime for async**: The webhook server uses tiny_http (synchronous) running in std::thread. To call async sqlx functions from std threads, a tokio::runtime::Handle is passed to handler threads which use `block_on()`. This avoids blocking the main tokio runtime while enabling async DB access.
- **MAC verification only when key is set**: If ZALO_SECRET_KEY is empty, webhooks are accepted without signature verification (logged warning). This supports development/testing without the key configured.
- **Always return 200 even on failure**: Zalo requires response within 5 seconds. Non-200 responses trigger retries. Failed events are stored with `processed=0` for manual audit.
- **Delivery events update both message and campaign**: Single webhook handler updates messages.status→'delivered', then immediately increments campaigns.delivered_count. This keeps aggregation up-to-date without batch jobs.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed async call in synchronous function**
- **Found during:** Task 2 (webhook server creation)
- **Issue:** Plan code called `.await` on `handler::process_webhook_event()` inside `fn handle_request()` which is not async. Rust does not allow `.await` in synchronous functions.
- **Fix:** Added `tokio::runtime::Runtime` in `start_webhook_server()`, passed `Handle` to handler threads, used `rt.block_on()` to call the async event processor.
- **Files modified:** `src-tauri/src/webhook/server.rs`
- **Verification:** `cargo build` succeeds without async-related errors
- **Committed in:** `758329b` (Task 2 commit)

**2. [Rule 1 - Bug] Fixed Header field type mismatch**
- **Found during:** Task 3 (full build verification)
- **Issue:** `tiny_http::HeaderField::as_str()` returns `&AsciiStr`, not `&str`. Comparison with string required different approach.
- **Fix:** Converted header field to string via `.to_string().to_lowercase()` before comparison.
- **Files modified:** `src-tauri/src/webhook/server.rs`
- **Verification:** `cargo build` succeeds
- **Committed in:** `0cfdc46` (Task 3 commit)

**3. [Rule 3 - Blocking] Fixed moved variable access in lib.rs**
- **Found during:** Task 3 (wiring webhook into app)
- **Issue:** `app_handle3` was already moved into the OAuth manager `block_on` closure, but the webhook server startup code was using it.
- **Fix:** Added `app_handle4 = app.handle().clone()` for the webhook pool extraction.
- **Files modified:** `src-tauri/src/lib.rs`
- **Verification:** `cargo build` succeeds
- **Committed in:** `0cfdc46` (Task 3 commit)

---

**Total deviations:** 3 auto-fixed (2 bugs, 1 blocking)
**Impact on plan:** All auto-fixes necessary for compilation. No scope creep. Async/std-thread interop pattern is now correctly implemented.

## Issues Encountered

None - all issues were auto-fixed via deviation rules during execution. All 125 existing tests continue to pass with no regressions.

## User Setup Required

**External services require manual configuration.** The webhook server runs on localhost:9200. For Zalo to send webhook events, the user needs:
1. Set `ZALO_SECRET_KEY` environment variable (for MAC verification) — same variable already used for OAuth. If already set in `.env`, no additional action needed.
2. Set `ZALO_WEBHOOK_PORT` environment variable (default 9200) — optional, only if 9200 conflicts with another service.
3. Configure a tunnel (ngrok, etc.) or public VPS to forward https://{public-url}/webhook → localhost:9200/webhook.
4. Set the Callback URL in Zalo OA Dashboard → Cấu hình → Callback URL to the public tunnel URL.

See `.planning/phases/05-webhook-delivery-tracking/05-01-USER-SETUP.md` for details.

## Next Phase Readiness

- Webhook backend complete — ready for **Phase 5 Plan 02**: Delivery tracking frontend (CampaignDetail page with per-message status table, CampaignList delivered_count column)
- All Tauri commands ready for frontend consumption: `start_webhook_server`, `get_webhook_events`, `get_campaign_messages`
- Campaign queries include `delivered_count` for dashboard (Phase 6) use

---

*Phase: 05-webhook-delivery-tracking*
*Completed: 2026-05-29*

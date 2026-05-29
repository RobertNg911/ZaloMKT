---
phase: 05-webhook-delivery-tracking
verified: 2026-05-29T16:30:00Z
status: passed
score: 13/13 must-haves verified
gaps: []
---

# Phase 5: Webhook & Delivery Tracking Verification Report

**Phase Goal:** Delivery confirmation events from Zalo are received (via embedded HTTP server or polling mechanism) and per-message status updates from "sent" to "delivered" with timestamps.
**Verified:** 2026-05-29T16:30:00Z
**Status:** PASSED
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Zalo webhook events are received by the embedded HTTP server | ✓ VERIFIED | `server.rs` runs persistent `tiny_http::Server` on port 9200, path `/webhook`. Auto-started on app launch with 2s delay in `lib.rs` lines 96-102. Only accepts `POST /webhook`. |
| 2 | Webhook MAC signature is verified — invalid signatures return 401 | ✓ VERIFIED | `server.rs` lines 98-121: checks `x-zevent-signature` header, calls `verify_mac()` (lines 138-153) using HMAC-SHA256. Returns 401 on mismatch or missing header. |
| 3 | Duplicate webhook events are idempotently handled (INSERT OR IGNORE) | ✓ VERIFIED | Migration `003_webhook_unique.sql` creates UNIQUE(event_name, msg_id) index. `handler.rs` line 21-28: `INSERT OR IGNORE`. Lines 36-43: checks `rows_affected == 0` → skips duplicates. |
| 4 | Valid delivery events update messages.status from 'sent' to 'delivered' with timestamp | ✓ VERIFIED | `handler.rs` lines 52-59: `UPDATE messages SET status = 'delivered', delivered_at = datetime('now') WHERE msg_id = ? AND status != 'delivered'`. |
| 5 | Campaign delivered_count increments atomically on each delivery webhook | ✓ VERIFIED | `handler.rs` lines 73-80: `UPDATE campaigns SET delivered_count = delivered_count + 1 WHERE id = ?`. |
| 6 | If event processing fails, webhook still returns 200 with processed=0 for audit | ✓ VERIFIED | `server.rs` lines 127-133: always returns 200 even on error. Events marked `processed=1` only after successful processing (handler.rs lines 89-96). |
| 7 | Campaign queries include delivered_count in returned data | ✓ VERIFIED | `campaigns/handler.rs` lines 111, 132: both `get_campaign_by_id` and `get_campaign_list` include `c.delivered_count` in SELECT. |
| 8 | User can click a campaign in the history list to see its detail view | ✓ VERIFIED | `CampaignList.tsx` lines 130-135: clickable campaign name triggers `onViewDetail?.(campaign.id)`. `App.tsx` line 71 routes to `campaign_detail` page with `detailCampaignId` state. |
| 9 | Campaign detail shows per-message status: phone, status (queued/sent/delivered/failed), timestamps, error info | ✓ VERIFIED | `CampaignDetail.tsx` line 178 renders `<MessageStatusTable>` with all MessageInfo fields. `MessageStatusTable.tsx` renders phone, StatusBadge, sent_at, delivered_at, error_message columns. |
| 10 | User can sort/filter the per-message table by status to find failures | ✓ VERIFIED | `MessageStatusTable.tsx` lines 46-53: column header sorting (phone, status, sent_at, delivered_at). Lines 96-111: status filter chips (All, Queued, Sent, Delivered, Failed) with count badges. |
| 11 | Campaign list shows delivered_count alongside sent_count and failed_count | ✓ VERIFIED | `CampaignList.tsx` lines 117-119: "Delivered" column header. Lines 151-156: renders `campaign.delivered_count ?? 0` with "/ sent_count" fraction. |
| 12 | Campaign detail page has a back button to return to campaign list | ✓ VERIFIED | `CampaignDetail.tsx` lines 95-100: "Back to Campaigns" button with `ArrowLeft` icon, calls `onBack()` which sets `currentPage("campaigns")` in App.tsx. |
| 13 | Per-message status updates via 2s polling while campaign is in 'sending' state | ✓ VERIFIED | `CampaignDetail.tsx` lines 53-74: `setInterval` 2000ms polling of `getCampaignStatus` + `getCampaignMessages`. Clears interval when status changes from "sending". |

**Score:** 13/13 truths verified

### Required Artifacts

#### Plan 05-01 (Backend)

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src-tauri/src/db/migrations/003_webhook_unique.sql` | UNIQUE index on webhook_events(event_name, msg_id) for idempotency | ✓ VERIFIED | 12 lines, creates UNIQUE index. Precedes by dedup cleanup. |
| `src-tauri/src/webhook/mod.rs` | Module declarations | ✓ VERIFIED | 3 lines, exports models, server, handler modules. |
| `src-tauri/src/webhook/server.rs` | Persistent tiny_http webhook server in background thread | ✓ VERIFIED | 153 lines, port 9200, MAC verification, per-request handler threads, tokio block_on for async DB. |
| `src-tauri/src/webhook/handler.rs` | MAC verification, event processing, idempotent DB updates | ✓ VERIFIED | 103 lines, INSERT OR IGNORE idempotency, delivery event → messages.status + campaigns.delivered_count updates. |
| `src-tauri/src/webhook/models.rs` | WebhookPayload, EventProcessResult, WebhookEventRow, MessageInfo types | ✓ VERIFIED | 46 lines, all 4 types defined with serde/sqlx derives. |
| `src-tauri/src/commands/webhook_commands.rs` | get_webhook_events, start_webhook_server, get_campaign_messages commands | ✓ VERIFIED | 54 lines, 3 Tauri commands with session validation. |
| `src-tauri/src/campaigns/handler.rs` | delivered_count in SQL queries + get_campaign_messages function | ✓ VERIFIED | 523 lines. `delivered_count` in SELECT queries (lines 111, 132). `get_campaign_messages` function (lines 233-249). |
| `src-tauri/src/campaigns/models.rs` | delivered_count field on Campaign struct | ✓ VERIFIED | 94 lines. `pub delivered_count: i64` at line 15. |

#### Plan 05-02 (Frontend)

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/pages/CampaignDetail.tsx` | Campaign detail page with info header and per-message table | ✓ VERIFIED | 184 lines. Back button, campaign header, 4 summary cards, progress bar, MessageStatusTable. |
| `src/components/MessageStatusTable.tsx` | Sortable per-message status table with status badge, phone, timestamps | ✓ VERIFIED | 168 lines. Status filter chips, sortable columns, StatusBadge with icons, count summary. |
| `src/types/campaigns.ts` | DeliveredCount in Campaign type, MessageInfo type | ✓ VERIFIED | 46 lines. `delivered_count: number` in Campaign (line 13). `MessageInfo` interface (lines 20-27). |
| `src/lib/campaigns.ts` | getCampaignMessages API wrapper | ✓ VERIFIED | 32 lines. `getCampaignMessages` function (lines 29-32) calls `get_campaign_messages` Tauri command. |
| `src/components/CampaignList.tsx` | Delivered column, click-to-detail interaction | ✓ VERIFIED | 175 lines. "Delivered" column header + data cell (lines 117-156). Clickable name with onViewDetail (lines 130-135). |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `server.rs` | `handler.rs` | `handler::process_webhook_event()` call | ✓ WIRED | `server.rs` line 125: `rt.block_on(handler::process_webhook_event(&pool, &body_str))` |
| `handler.rs` | `messages` table | `UPDATE messages SET status='delivered' WHERE msg_id=?` | ✓ WIRED | `handler.rs` lines 52-59: SQL UPDATE with `msg_id` binding |
| `handler.rs` | `campaigns` table | `UPDATE campaigns SET delivered_count = delivered_count + 1` | ✓ WIRED | `handler.rs` lines 73-80: atomic increment query with `campaign_id` binding |
| `campaigns/handler.rs` | `messages` table | `SELECT ... FROM messages WHERE campaign_id=?` | ✓ WIRED | `campaigns/handler.rs` lines 237-248: query with `campaign_id` binding |
| `CampaignList.tsx` | `App.tsx` | `onNavigate` with `campaign_detail` page + campaign id | ✓ WIRED | `App.tsx` line 71: `setDetailCampaignId(id); setCurrentPage("campaign_detail")` |
| `CampaignDetail.tsx` | `campaigns.ts` lib | `getCampaignStatus` + `getCampaignMessages` polling | ✓ WIRED | `CampaignDetail.tsx` line 3 imports, line 31-32 Promise.all call, lines 58-63 polling |
| `CampaignDetail.tsx` | `MessageStatusTable.tsx` | Import and props | ✓ WIRED | `CampaignDetail.tsx` line 4 import, line 178 `<MessageStatusTable messages={messages} loading={loadingMessages} />` |

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| DASH-05 | 05-01-PLAN | Delivery webhooks from Zalo are received and processed | ✓ SATISFIED | Webhook server (server.rs) receives POST /webhook, handler.rs validates MAC and processes events. Events stored in webhook_events table with idempotency. |
| DASH-06 | 05-01-PLAN, 05-02-PLAN | Webhook events update per-message delivery status (sent → delivered) | ✓ SATISFIED | handler.rs updates messages.status='delivered' with delivered_at timestamp. CampaignDetail.tsx displays per-message status with polling. CampaignList.tsx shows delivered_count column. |

**Orphaned requirements check:** No orphaned requirements found. All Phase 5 requirements (DASH-05, DASH-06) are claimed by at least one plan.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| None found | — | — | — | All files are substantive, properly wired, and contain no TODOs, FIXMEs, PLACEHOLDERs, console.log-only handlers, or empty return stubs. |

### Human Verification Required

| # | Test | Expected | Why Human |
|---|------|----------|-----------|
| 1 | Launch app and verify webhook server starts | Log shows "Webhook server listening on 127.0.0.1:9200 path /webhook" | Log visibility requires app execution; automated tests don't exercise the full Tauri lifecycle |
| 2 | Send a test POST /webhook with valid MAC signature | Event inserted into webhook_events, corresponding message status updated to 'delivered' | Requires running app with ZALO_SECRET_KEY configured and a test HTTP request |
| 3 | Send duplicate test webhook | Second event silently ignored (processed=0, no message status change) | Requires running app and verifying idempotency behavior |
| 4 | Navigate Campaign List → Campaign Detail | Clicking campaign name navigates to detail page with summary cards and per-message table | UI navigation is visual/interactive; automated tools can't verify UX flow |
| 5 | Verify sort/filter in MessageStatusTable | Clicking column headers sorts; clicking filter chips filters by status | Visual UX behavior requires human inspection of sorting and filtering |
| 6 | Verify Delivered column in Campaign List | Campaign list shows delivered_count / sent_count | Visual verification needed |

### Gap Summary

**No gaps found.** All 13 must-haves are verified:
- Backend: Webhook server running on port 9200, MAC verification, idempotent event processing, delivery status updates, campaign delivered_count tracking, 3 Tauri commands registered, campaign queries updated
- Frontend: CampaignDetail page with 4 summary cards, sortable/filterable MessageStatusTable, CampaignList delivered_count column, clickable campaign names, back navigation, 2s polling during sending state
- Schema: `delivered_at` on messages and `delivered_count` on campaigns already existed in 001_initial.sql; UNIQUE index on webhook_events added via 003_webhook_unique.sql
- All 7 commits confirmed in git log (3 backend commits + 3 frontend commits + 1 docs)
- Dependencies: hmac 0.12, sha2 0.10, hex 0.4 added to Cargo.toml
- Module wiring: `mod webhook` in lib.rs, `pub mod webhook_commands` in commands/mod.rs, 3 commands registered in invoke_handler

---

_Verified: 2026-05-29T16:30:00Z_
_Verifier: OpenCode (gsd-verifier)_

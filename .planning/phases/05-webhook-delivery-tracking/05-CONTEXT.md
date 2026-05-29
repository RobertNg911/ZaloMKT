# Phase 5: Webhook & Delivery Tracking - Context

**Gathered:** 2026-05-29
**Status:** Ready for planning

<domain>
## Phase Boundary

Delivery confirmation events from Zalo are received (via embedded HTTP server) and per-message status updates from "sent" to "delivered" with timestamps. This phase enables delivery tracking visibility — prerequisite for the dashboard (Phase 6).

</domain>

<decisions>
## Implementation Decisions

### Receiving mechanism
- **Embedded HTTP server** using `tiny_http` (already in dependencies, same pattern as OAuth callback server in Phase 1)
- Server listens on a configurable local port, registered as a webhook URL with Zalo OA
- No polling fallback — HTTP server is the only delivery path

### Webhook verification
- **Verify MAC signature** — Compute HMAC-SHA256 of the raw request body using `ZALO_SECRET_KEY`, compare to `x-zevent-signature` header
- **Return 401** on verification failure — reject spoofed events

### Idempotency strategy
- **INSERT OR IGNORE** with unique constraint on `(event_name, msg_id)` in `webhook_events` table
- Insert raw event first; only update `messages` table if the insert succeeded (first occurrence)
- Duplicate webhooks are silently ignored after the first insertion

### Per-message status UX
- **Campaign detail page** with per-message status table — shows phone, status (queued/sent/delivered/failed), timestamps, error info
- Frontend polls every 2s (same interval as current campaign progress polling)
- Existing campaign list cards show `delivered_count` alongside `sent_count` and `failed_count`

### Campaign aggregation
- **Inline on each webhook** — when a webhook updates a message to 'delivered', immediately `UPDATE campaigns SET delivered_count = delivered_count + 1` in the same transaction

### Error handling
- **Log error, return 200** — always respond 200 within 5s per Zalo requirement, even if processing fails
- Failed events marked with `processed = 0` for manual review/investigation
- Log details of the failure for debugging

### OpenCode's Discretion
- Port number and URL path for the webhook server
- Exact MAC verification implementation (HMAC-SHA256 algorithm details)
- Frontend campaign detail page layout and table design
- Polling interval for message status updates (following existing 2s pattern)

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- **`tiny_http` crate** — Already in Cargo.toml, used for OAuth callback server (`oauth_server.rs`). Same pattern applies for webhook receiver
- **`messages` table** — Already has `msg_id`, `status`, `delivered_at` columns. `status` can transition from 'sent' → 'delivered'
- **`webhook_events` table** — Already exists in schema (`001_initial.sql`) with columns: `id`, `event_name`, `payload`, `msg_id`, `received_at`, `processed`
- **`campaigns.delivered_count`** — Already exists in schema as INTEGER DEFAULT 0
- **`reqwest` crate** — Available for any outbound HTTP needs
- **Campaign detail polling pattern** — Frontend already polls `getCampaignStatus` every 2s
- **OAuthManager** — Provides `ensure_valid_token()` for any Zalo API calls
- **invokeCommand<T>()** — Standard wrapper for Tauri commands in `src/lib/api.ts`

### Established Patterns
- **Embedded HTTP server** — `tiny_http` with `start_callback_server` pattern in `zalo/oauth_server.rs`
- **Module structure** — Domain modules with `handler.rs` + `models.rs` + `mod.rs` (see `campaigns/`, `templates/`, `contacts/`)
- **sqlx async SQLite** — `sqlx::query()` for runtime queries, `sqlx::query_as!()` for compile-time checked
- **Background async tasks** — `tokio::spawn` for background processing (send queue pattern)
- **Frontend polling** — 2s interval with `setInterval` + dynamic imports for status updates

### Integration Points
- **New module**: `webhook/` in `src-tauri/src/` — handler, models, mod.rs
- **New command**: `start_webhook_server` (to start/stop the embedded HTTP server)
- **New migration**: 003 to add UNIQUE(event_name, msg_id) constraint on webhook_events
- **Tauri command registration**: Add webhook commands to `lib.rs`
- **Frontend page**: Campaign detail view enhancement or new page for per-message status
- **DB**: Need migration to add unique constraint on webhook_events; no schema changes to messages (already has delivered_at)

</code_context>

<specifics>
## Specific Ideas

- The tiny_http server should run persistently (not accept-and-exit like the OAuth callback server)
- Webhook server should be started on app launch (in `lib.rs` setup) and stopped on app close
- Zalo webhook URL format: `https://{public-url}/webhook` — but since this is a desktop app, need to figure out public URL strategy (tunnel service like ngrok, or configure at Zalo OA level)
- Per-message table in campaign detail should be sortable by status to easily spot failures

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope.

</deferred>

---

*Phase: 05-webhook-delivery-tracking*
*Context gathered: 2026-05-29*

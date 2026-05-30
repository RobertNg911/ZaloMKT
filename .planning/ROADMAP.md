# Roadmap: ZaloMKT

## Overview

ZaloMKT will be built in 7 phases, from Tauri desktop app foundation (scaffold, SQLite, auth, OAuth) through data pipeline (contact import, template integration), the core send engine, delivery tracking, dashboard monitoring, and finally campaign scheduling operations. Each phase delivers a coherent, user-verifiable capability that unblocks the next phase.

**Granularity:** Standard (7 phases)
**Total v1 requirements:** 38
**Coverage:** 38/38 mapped ✓

## Phases

- [x] **Phase 1: Foundation** - Tauri scaffold, SQLite database, internal auth, and Zalo OA OAuth connection
- [x] **Phase 2: Contact Import** - CSV/Excel import with phone validation, dedup, and blacklist
- [x] **Phase 3: Template Integration** - ZBS template fetching, parameter mapping, and preview
- [x] **Phase 4: Send Engine** - Campaign compose, queue-based send, and per-message status tracking
- [ ] **Phase 5: Webhook & Delivery Tracking** - Delivery event processing and per-message status updates
- [x] **Phase 6: Dashboard & Monitoring** - Charts, quota display, quality indicators, and report export (completed 2026-05-30)
- [x] **Phase 7: Scheduling & Campaign Operations** - Time-based scheduling, drafts, cloning, and resend (completed 2026-05-30)

## Phase Details

### Phase 1: Foundation ✅
**Goal**: The Tauri desktop app scaffold is running with SQLite persistence, local user authentication, and Zalo OA OAuth token management — everything else depends on this.
**Depends on**: Nothing (first phase)
**Requirements**: AUTH-01, AUTH-02, AUTH-03, AUTH-04, AUTH-05, SYS-01, SYS-02, SYS-03
**Success Criteria** (what must be TRUE):
   1. ✅ User can launch the app, log in with local credentials, and see the main UI
   2. ✅ User can connect a Zalo OA via OAuth authorization code flow from within the app
   3. ✅ OA access token is encrypted at rest (OS-level via Tauri) and connection status (connected/expired/disconnected) is visible in the UI
   4. ✅ User can manually refresh an expired access token; OAuth auto-refresh cron runs hourly to prevent token expiry
   5. ✅ App minimizes to system tray and continues running background processes; SQLite database is initialized with all schema tables
**Plans**: 2 plans (2 waves) — both complete

Plans:
- [x] 01-foundation-01-PLAN.md — Tauri scaffold, SQLite schema, internal auth (Wave 1)
- [x] 01-foundation-02-PLAN.md — Zalo OA OAuth, system tray, token auto-refresh (Wave 2)

### Phase 2: Contact Import ✅
**Goal**: Users can import phone numbers from CSV or Excel files with automatic validation, normalization, deduplication, and blacklist management — purely local DB operations, no Zalo API calls.
**Depends on**: Phase 1
**Requirements**: CONT-01, CONT-02, CONT-03, CONT-04, CONT-05, CONT-06, CONT-07
**Success Criteria** (what must be TRUE):
    1. ✅ User can upload a CSV or Excel file and see a preview of parsed rows with phone numbers
    2. ✅ Phone numbers are auto-normalized to standard Zalo format regardless of input format (0xxx, 84xxx, +84xxx)
    3. ✅ Duplicate phone numbers within the file and against existing contacts are detected, flagged, and can be removed before import
    4. ✅ User can view, add to, and manage a blacklist; blacklisted numbers are flagged during import and excluded from campaigns
**Plans**: 2 plans (2 waves) — both complete

Plans:
- [x] 02-contact-import-01-PLAN.md — Rust backend: CSV/Excel parsing, phone normalization, dedup, blacklist CRUD, Tauri commands (Wave 1)
- [x] 02-contact-import-02-PLAN.md — React frontend: Contacts page, Import Wizard, Contact Table, Blacklist Panel (Wave 2)

### Phase 3: Template Integration ✅
**Goal**: Users can browse approved ZBS templates fetched from Zalo API and map CSV data columns to template parameters through a visual UI.
**Depends on**: Phase 1 (requires OAuth for Zalo API calls)
**Requirements**: TMPL-01, TMPL-02, TMPL-03, TMPL-04
**Success Criteria** (what must be TRUE):
  1. ✅ User can view the full list of ZBS templates fetched from Zalo API, with name, tag (transaction/CSKH/promotion), status, and params displayed
  2. ✅ User can map CSV column names to template parameter fields via a visual drag-and-drop mapping UI
  3. ✅ User can preview the rendered template with sample data from the first contact row before sending
**Plans**: 2 plans (2 waves) — both complete

Plans:
- [x] 03-template-integration-01-PLAN.md — Rust backend: template sync from Zalo API, DB storage, Tauri commands (Wave 1)
- [x] 03-template-integration-02-PLAN.md — React frontend: Templates page, expandable table, drag-drop mapping, live preview (Wave 2)

### Phase 4: Send Engine ✅
**Goal**: Users can compose and execute campaigns, sending ZBS template messages to a contact list with queue-based reliability, campaign state machine tracking, and clear human-readable error feedback.
**Depends on**: Phase 2 (contacts) + Phase 3 (templates)
**Requirements**: CAMP-01, CAMP-02, CAMP-03, CAMP-04, CAMP-05, CAMP-06
**Success Criteria** (what must be TRUE):
    1. ✅ User can create a campaign (name + template + contact list + parameter mapping) via a compose form
    2. ✅ User sees remaining daily quota and estimated cost before confirming the send
    3. ✅ User can send a campaign immediately; campaign status transitions visibly through draft → sending → completed/partial/failed
    4. ✅ User can view campaign history list with status, date, and sent/failed counts per campaign
    5. ✅ Zalo API error codes are mapped to human-readable messages when a send fails
**Plans**: 2 plans (2 waves) — both complete

Plans:
- [x] 04-send-engine-01-PLAN.md — Rust backend: campaigns module, send queue, error codes, Tauri commands (Wave 1)
- [x] 04-send-engine-02-PLAN.md — React frontend: Campaigns page, composer, history, send dialog (Wave 2)

### Phase 5: Webhook & Delivery Tracking
**Goal**: Delivery confirmation events from Zalo are received (via embedded HTTP server or polling mechanism) and per-message status updates from "sent" to "delivered" with timestamps.
**Depends on**: Phase 4 (needs messages to exist for delivery tracking)
**Requirements**: DASH-05, DASH-06
**Success Criteria** (what must be TRUE):
  1. Delivery events from Zalo are received and stored with idempotency — duplicate events do not double-count deliveries
  2. Per-message delivery status updates from "sent" to "delivered" with timestamp, visible in campaign detail view
**Plans**: 2 plans (2 waves) — 1 complete, 1 remaining

Plans:
- [x] 05-webhook-delivery-tracking-01-PLAN.md — Webhook backend: migration, MAC-verified persistent tiny_http server, idempotent event processing, campaign delivered_count updates, get_campaign_messages command (Wave 1)
- [ ] 05-webhook-delivery-tracking-02-PLAN.md — Delivery tracking frontend: CampaignDetail page with per-message status table (sortable/filterable), CampaignList delivered_count column, detail navigation (Wave 2)

### Phase 6: Dashboard & Monitoring
**Goal**: Users get comprehensive visibility into campaign performance, quota consumption, delivery quality trends, and can export delivery reports as CSV.
**Depends on**: Phase 4 (send data) + Phase 5 (delivery data)
**Requirements**: DASH-01, DASH-02, DASH-03, DASH-04, DASH-07, DASH-08
**Success Criteria** (what must be TRUE):
  1. Dashboard shows total sent, failed, and delivered counts across all campaigns
  2. Campaign list can be filtered by status and date range
  3. Delivery rate chart displays trends over time (via Recharts)
  4. Remaining daily quota is displayed prominently on the dashboard
  5. User can export per-recipient delivery report as CSV
  6. Quality/report rate indicator warns user before sending if yesterday's report rate exceeds threshold
**Plans**: 2 plans (2 waves)

Plans:
- [x] 06-dashboard-monitoring-01-PLAN.md — Dashboard backend: SQL aggregation, CSV export, 7 Tauri commands (Wave 1) ✅
- [ ] 06-dashboard-monitoring-02-PLAN.md — Dashboard frontend: stat cards, Recharts line chart, filter bar, quality banner (Wave 2)

### Phase 7: Scheduling & Campaign Operations ✅
**Goal**: Users can schedule campaigns for future delivery, save draft campaigns, clone existing campaigns, and resend failed messages — the full campaign lifecycle beyond immediate send.
**Depends on**: Phase 4 (send engine)
**Requirements**: CAMP-07, CAMP-08, CAMP-09, CAMP-10, CAMP-11
**Success Criteria** (what must be TRUE):
   1. ✅ User can schedule a campaign for a future date/time with timezone selector (default Asia/Ho_Chi_Minh)
   2. ✅ Scheduled campaigns trigger automatically via background cron scheduler, even when app is minimized to tray
   3. ✅ User can save a partially configured campaign as draft and resume editing later
   4. ✅ User can clone an existing campaign as a new draft, preserving template and parameter configuration
   5. ✅ User can resend failed messages from a campaign, preserving original parameter values
**Plans**: 2 plans (2 waves) — both complete

Plans:
- [x] 07-scheduling-operations-01-PLAN.md — Scheduling backend: models, scheduler, clone/resend/draft handlers, 5 Tauri commands (Wave 1)
- [x] 07-scheduling-operations-02-PLAN.md — Scheduling frontend: schedule toggle, clone/resend dialogs, save/resume drafts (Wave 2)

## Progress

**Execution Order:** Phases execute in numeric order: 1 → 2 → 3 → 4 → 5 → 6 → 7

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Foundation | 2/2 | Complete | 2026-05-28 |
| 2. Contact Import | 2/2 | Complete | 2026-05-29 |
| 3. Template Integration | 2/2 | Complete    | 2026-05-29 |
| 4. Send Engine | 2/2 | Complete    | 2026-05-29 |
| 5. Webhook & Delivery Tracking | 2/2 | Complete | 2026-05-29 |
| 6. Dashboard & Monitoring | 2/2 | Complete   | 2026-05-30 |
| 7. Scheduling & Operations | 2/2 | Complete   | 2026-05-30 |

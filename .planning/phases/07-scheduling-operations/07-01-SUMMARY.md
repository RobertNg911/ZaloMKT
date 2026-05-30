---
phase: 07-scheduling-operations
plan: 01
subsystem: campaigns
tags: [scheduler, clone, resend, draft, campaigns]
requires:
  - phase: 05-webhook-delivery-tracking
    provides: campaign message tracking, scheduler_log table
  - phase: 04-send-engine
    provides: Campaign model, compose_campaign, start_campaign_send, execute_campaign
provides:
  - Campaign struct with scheduled_at/timezone fields
  - Background campaign scheduler (60s interval, auto-triggers due campaigns)
  - Clone campaign handler (copies template, param_mapping, contacts from same date)
  - Resend failed messages handler (creates new campaign with only failed contacts)
  - Save draft / update draft / get drafts / resume draft handlers
  - 5 new Tauri commands (clone_campaign, resend_failed, save_draft, get_drafts, resume_draft)
affects:
  - Phase 07-02 (frontend UI for scheduling, clone, resend, drafts)
  - CampaignDetail (resend button)
  - CampaignList (clone action)
  - Compose form (save draft, schedule)

tech-stack:
  added: []
  patterns:
    - "Background scheduler pattern: tokio::spawn + interval(60s) + query due campaigns"
    - "Dynamic SQL for draft UPDATE with COALESCE for partial fields"
    - "Clone via: load source → copy template/params → re-query contacts from DATE(created_at)"
    - "Resend via: query failed campaign_contacts → deduplicate → create new campaign"
    - "Draft state stored as JSON in campaigns.description column"

key-files:
  created:
    - src-tauri/src/scheduler/campaign_scheduler.rs
    - src-tauri/src/db/migrations/004_scheduling_ops.sql
  modified:
    - src-tauri/src/campaigns/models.rs
    - src-tauri/src/campaigns/handler.rs
    - src-tauri/src/campaigns/queue.rs
    - src-tauri/src/commands/campaigns_commands.rs
    - src-tauri/src/dashboard/handler.rs
    - src-tauri/src/scheduler/mod.rs
    - src-tauri/src/lib.rs

key-decisions:
  - "Used separate `start_campaign_send_internal` function for scheduler (same logic, called from background) instead of modifying `start_campaign_send`"
  - "Draft state stored as JSON in description column (reuses existing field, no migration)"
  - "Campaign scheduler uses 60s interval matching token_refresh pattern"
  - "Scheduler starts 10s after app init (behind token refresh's 5s)"
  - "Clone finds contacts by DATE(created_at) from source campaign_contacts, not by stored date"

patterns-established:
  - "Background scheduler: tokio::spawn + interval + query + log events to scheduler_log"
  - "Draft persistence: JSON blob in description column, COALESCE for partial updates"
  - "Clone: source metadata → new campaign → re-derive contact list → update counts"

requirements-completed: [CAMP-07, CAMP-08, CAMP-09, CAMP-10, CAMP-11]

duration: 31min
completed: 2026-05-30
---

# Phase 7 Plan 01: Scheduling Engine Backend

**Campaign scheduling engine with clone/resend/save-draft operations, background scheduler (60s interval), and 5 new Tauri commands on the Rust backend**

## Performance

- **Duration:** 31 min
- **Started:** 2026-05-30 (approx)
- **Completed:** 2026-05-30
- **Tasks:** 3 (TDD: 2 RED + 2 GREEN + 1 direct = 5 commits)
- **Files modified:** 9

## Accomplishments
- Extended Campaign model with `scheduled_at`/`timezone` fields and 4 new types (CloneCampaignInput, CloneCampaignResult, ResendFailedInput, DraftSaveInput)
- Built background campaign scheduler checking every 60s for due scheduled campaigns with scheduler_log integration
- Implemented clone_campaign handler that copies template, param_mapping, and re-derives contacts from source campaign's contact_list_date
- Implemented resend_failed_messages handler that creates a new campaign with only failed contacts (deduped from campaign_contacts + messages tables)
- Implemented save_draft/get_drafts/resume_draft for partial campaign persistence
- Updated compose_campaign to accept scheduled_at/timezone parameters
- Registered 5 new Tauri commands and wired campaign scheduler startup into lib.rs
- Updated all SELECT queries across handler, queue, and dashboard to include scheduled_at/timezone

## Task Commits

Each task was committed atomically (TDD tasks have separate RED + GREEN commits):

1. **Task 1 (RED): failing tests for scheduling fields and new types** - `3e63633` (test)
2. **Task 1 (GREEN): extend Campaign model with scheduling fields and new types** - `1e26832` (feat)
3. **Task 2 (RED): failing tests for new handler functions** - `906d0f5` (test)
4. **Task 2 (GREEN): add campaign scheduler, clone/resend/save-draft handlers** - `9bbe54e` (feat)
5. **Task 3: add Tauri commands and wire scheduler into app** - `77f559a` (feat)

## Files Created/Modified
- `src-tauri/src/scheduler/campaign_scheduler.rs` - Background scheduler: 60s interval, queries due campaigns, triggers send via start_campaign_send_internal, logs to scheduler_log
- `src-tauri/src/scheduler/mod.rs` - Added `pub mod campaign_scheduler;`
- `src-tauri/src/campaigns/models.rs` - Added scheduled_at/timezone to Campaign + CampaignComposeInput; added CloneCampaignInput, CloneCampaignResult, ResendFailedInput, DraftSaveInput
- `src-tauri/src/campaigns/handler.rs` - Updated compose_campaign INSERT with scheduled_at/timezone; updated get_campaign_by_id/get_campaign_list SELECTs; added start_campaign_send_internal, clone_campaign, resend_failed_messages, save_draft, get_drafts, resume_draft
- `src-tauri/src/campaigns/queue.rs` - Updated execute_campaign SELECT to include scheduled_at/timezone
- `src-tauri/src/commands/campaigns_commands.rs` - Added 5 new commands: clone_campaign, resend_failed, save_draft, get_drafts, resume_draft
- `src-tauri/src/dashboard/handler.rs` - Updated get_filtered_campaigns SELECT to include scheduled_at/timezone
- `src-tauri/src/lib.rs` - Campaign scheduler startup + 5 new command registrations in invoke_handler
- `src-tauri/src/db/migrations/004_scheduling_ops.sql` - No-op migration (columns already exist in initial schema)

## Decisions Made
- Used separate `start_campaign_send_internal` (same logic, called from scheduler) instead of modifying the existing `start_campaign_send`
- Draft state stored as JSON in existing `description` column (no schema migration needed)
- Campaign scheduler uses same pattern as token_refresh: tokio::spawn + interval + log events
- Clone finds contacts by `DATE(created_at)` from source campaign_contacts (re-derives contact list)
- Resend dedupes contacts across campaign_contacts table and messages table via HashSet

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Dashboard handler SELECT missing scheduled_at/timezone**
- **Found during:** Task 2 (running tests)
- **Issue:** Dashboard handler's `get_filtered_campaigns` uses dynamic SQL with `query_as::<_, Campaign>` that requires all Campaign struct fields including the newly added scheduled_at/timezone
- **Fix:** Added `c.scheduled_at, c.timezone,` to the dashboard SQL SELECT
- **Files modified:** src-tauri/src/dashboard/handler.rs
- **Verification:** All 152 tests pass
- **Committed in:** 9bbe54e (Task 2 commit)

**2. [Rule 3 - Blocking] queue.rs SELECT missing scheduled_at/timezone**
- **Found during:** Task 2 (running tests)
- **Issue:** queue.rs `execute_campaign` uses `query_as::<_, Campaign>` that requires all struct fields
- **Fix:** Added `c.scheduled_at, c.timezone,` to the queue.rs SELECT
- **Files modified:** src-tauri/src/campaigns/queue.rs
- **Verification:** All 152 tests pass
- **Committed in:** 9bbe54e (Task 2 commit)

**3. [Rule 3 - Blocking] Test CampaignComposeInput constructions missing new fields**
- **Found during:** Task 1 (GREEN implementation)
- **Issue:** 6 test constructions in handler.rs and 1 in models.rs used old CampaignComposeInput without scheduled_at/timezone
- **Fix:** Added `scheduled_at: None, timezone: None` to all test constructions
- **Files modified:** src-tauri/src/campaigns/handler.rs, src-tauri/src/campaigns/models.rs
- **Verification:** All tests pass
- **Committed in:** 1e26832 (Task 1 commit)

---

**Total deviations:** 3 auto-fixed (all Rule 3 - Blocking)
**Impact on plan:** All auto-fixes were necessary for compilation and correctness when extending the Campaign struct. No scope creep.

## Issues Encountered
- Dashboard handler's `get_filtered_campaigns` uses dynamic SQL with `String::from()` to build queries, then binds to `query_as::<_, Campaign>`. Adding new fields to Campaign struct required updating this SQL too.
- The `start_campaign_send_internal` test needed OAuthManager which requires environment variables - simplified to a compile-time/smoke test instead.
- `resend_failed_messages` test needed a template row first (FK constraint on campaign.template_id) - added template insert.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness
- Backend scheduling/clone/resend/draft API complete
- All 5 new Tauri commands ready for frontend consumption (Phase 07-02)
- Campaign scheduler auto-starts on app launch (10s delay)
- Draft persistence working via description column JSON storage
- Frontend Phase 07-02 can now connect clone_campaign, resend_failed, save_draft, get_drafts, resume_draft commands to UI components

---

*Phase: 07-scheduling-operations*
*Completed: 2026-05-30*

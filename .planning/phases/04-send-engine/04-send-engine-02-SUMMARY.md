---
phase: 04-send-engine
plan: 02
subsystem: ui, frontend
tags: campaigns, compose, send, progress-tracking, react, typescript

requires:
  - phase: 04-send-engine-01
    provides: Campaign backend (5 Tauri commands, campaigns module, error codes, send queue)

provides:
  - Campaigns page with Compose/History tabs (CAMP-01)
  - Campaign compose form: name, template selector, contact list selector, param mapping (CAMP-02)
  - Send confirmation dialog with quota/cost estimate and time window check (CAMP-03, CAMP-04)
  - Campaign history table with sortable columns and status badges (CAMP-05)
  - Campaign progress tracking with 2s polling and progress bar (CAMP-05)
  - Human-readable Vietnamese error display via alert (CAMP-06)
  - Campaigns nav item enabled in sidebar

affects:
  - Phase 5 (webhook/delivery)
  - Phase 6 (dashboard)

tech-stack:
  added: []
  patterns:
    - Page state-routing pattern (App.tsx switch case)
    - Invoke wrapper pattern from templates.ts (dynamic import of auth.getToken)
    - Modal dialog overlay pattern (fixed inset + backdrop)

key-files:
  created:
    - src/types/campaigns.ts - TypeScript types for campaign domain
    - src/lib/campaigns.ts - Frontend invoke wrappers for 5 Tauri commands
    - src/pages/Campaigns.tsx - Main Campaigns page with tabs, progress polling
    - src/components/CampaignComposer.tsx - Campaign compose form
    - src/components/CampaignList.tsx - Campaign history table
    - src/components/CampaignSendDialog.tsx - Send confirmation dialog
  modified:
    - src/App.tsx - Added Campaigns page routing
    - src/components/Layout.tsx - Enabled Campaigns nav item

key-decisions:
  - "Campaign progress tracked via 2s polling interval (matches backend send delay pattern)"
  - "Dynamic import for getCampaignStatus/startSending in poll handler (lazy load for clarity)"
  - "Required param mapping enforced before compose (all non-optional params must be mapped)"
  - "Send button disabled when outside time window (06:00-22:00 UTC+7)"

requirements-completed:
  - CAMP-01
  - CAMP-02
  - CAMP-03
  - CAMP-04
  - CAMP-05
  - CAMP-06

duration: 12min
completed: 2026-05-29
---

# Phase 4 Plan 02: Campaign Frontend Summary

**Campaigns page with compose form (name/template/list/params), send confirmation with quota/cost display, progress polling every 2s, and sortable campaign history table**

## Performance

- **Duration:** 12 min
- **Started:** 2026-05-29
- **Completed:** 2026-05-29
- **Tasks:** 2
- **Files modified:** 8 (6 created, 2 modified)

## Accomplishments

- Campaign TypeScript types (Campaign, CampaignComposeInput, ParamMapping, QuotaInfo, CampaignStatus)
- 5 API invoke wrappers in campaigns.ts (composeCampaign, startSending, getCampaignStatus, getCampaignList, getQuotaInfo)
- CampaignComposer with name input, template selector (from synced templates), contact list selector, and per-parameter column mapping dropdowns
- Campaigns page with Compose/History tabs, send flow (compose -> review -> confirm -> send), and inline progress bar
- CampaignList with sortable columns, status badges (Draft/Sending/Completed/Partial/Failed), and empty state
- CampaignSendDialog modal showing campaign summary, daily quota, estimated cost, remaining quota, time window indicator, and warnings
- 2s polling interval for campaign status during send, auto-refresh on completion
- Campaigns nav item enabled in sidebar, page routing wired in App.tsx

## Task Commits

Each task was committed atomically:

1. **Task 1: Create campaign types, API lib, CampaignComposer, Campaigns page, routing** - `8717305` (feat)
2. **Task 2: Create CampaignList and CampaignSendDialog components** - `dc404f1` (feat)

**Plan metadata:** pending (docs: complete plan)

## Files Created/Modified

- `src/types/campaigns.ts` - Campaign domain types (Campaign, CampaignStatus, CampaignComposeInput, ParamMapping, QuotaInfo)
- `src/lib/campaigns.ts` - 5 frontend invoke wrappers for Tauri backend commands
- `src/pages/Campaigns.tsx` - Main Campaigns page with Compose/History tabs, send flow orchestration, 2s progress polling
- `src/components/CampaignComposer.tsx` - Compose form: name, template selector, contact list selector, param mapping dropdowns
- `src/components/CampaignList.tsx` - Sortable campaign history table with status badges, sent/failed counts, empty state
- `src/components/CampaignSendDialog.tsx` - Send confirmation modal with quota info, time window check, warnings, confirm/cancel
- `src/App.tsx` - Added `case "campaigns"` routing and Campaigns import
- `src/components/Layout.tsx` - Removed `disabled: true` + `disabledTooltip` from Campaigns nav item

## Decisions Made

- **Campaign progress via 2s polling** - Backend sends run in tokio::spawn background task; frontend polls `getCampaignStatus` every 2s, matching the backend's per-message 200ms delay granularity
- **Dynamic imports for polled functions** - `getCampaignStatus` and `startSending` are dynamically imported in the poll handler/callback to avoid eager import cycles and keep the pattern explicit
- **Required param enforcement** - Compose button is disabled until all non-optional template params have a mapped column. Optional params can be left unmapped
- **Time window blocks send** - Send button in dialog is disabled when outside 06:00-22:00 UTC+7, with a visible amber warning explaining the restriction
- **Errors as alert()** - Zalo API errors (which already return Vietnamese messages from the backend) are displayed via `alert()` for simplicity; no toast system yet

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- **Minor TypeScript strict check**: The `disabled` prop on the Send button used `quotaInfo && !quotaInfo.within_time_window` which evaluates to `boolean | null` (not assignable to `boolean | undefined`). Fixed by using `quotaInfo !== null && !quotaInfo.within_time_window`.
- **Removed unused QuotaInfo import**: `QuotaInfo` was imported but not used in Campaigns.tsx (it's used in CampaignSendDialog). Removed to satisfy `noUnusedLocals`.
- **Removed onShowQuota prop**: Declared in the plan's CampaignComposerProps interface but never used. Removed to satisfy strict TypeScript.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Campaign frontend complete: compose form, send confirmation, progress tracking, history
- Ready for Phase 5 (webhook/delivery) and Phase 6 (dashboard) which can consume campaign data
- Campaign backend commands are already wired - frontend just needs the Tauri app running to test

---

*Phase: 04-send-engine*
*Completed: 2026-05-29*

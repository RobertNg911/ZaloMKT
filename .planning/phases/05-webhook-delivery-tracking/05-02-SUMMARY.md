---
phase: 05-webhook-delivery-tracking
plan: 02
subsystem: ui
tags: [campaign-detail, message-status, delivery-tracking, react, typescript]
requires:
  - phase: 05-01
    provides: webhook backend, campaign delivered_count tracking, get_campaign_messages command
provides:
  - CampaignDetail page with per-message delivery status table
  - MessageStatusTable component with sort/filter by status
  - CampaignList delivered_count column
  - App routing for campaign detail navigation
affects: [06-dashboard]
tech-stack:
  added: []
  patterns: [state-based page routing with detail view, message status filter chips, 2s polling for sending state]
key-files:
  created:
    - src/pages/CampaignDetail.tsx
    - src/components/MessageStatusTable.tsx
  modified:
    - src/types/campaigns.ts
    - src/lib/campaigns.ts
    - src/components/CampaignList.tsx
    - src/pages/Campaigns.tsx
    - src/App.tsx
    - src/components/Layout.tsx
key-decisions:
  - "Separate CampaignDetail page instead of modal — per-message table can be very long, full page provides better scrolling/sorting/filtering UX"
  - "4 summary cards (Total/Sent/Delivered/Failed) in CampaignDetail for at-a-glance campaign health"
  - "onViewDetail lifted to App.tsx following existing state-based routing pattern"
requirements-completed: [DASH-06]
duration: 2min
completed: 2026-05-29
---

# Phase 5 Plan 2: Campaign Detail with Per-Message Delivery Tracking

**CampaignDetail page with sortable per-message status table, delivered_count column in CampaignList, and App routing for campaign detail navigation.**

## Performance

- **Duration:** 2 min
- **Started:** 2026-05-29T16:13:44Z
- **Completed:** 2026-05-29T16:16:31Z
- **Tasks:** 3
- **Files modified:** 8

## Accomplishments

- Added `delivered_count` to Campaign type and `MessageInfo` interface with phone, status (queued/sent/delivered/failed), timestamps, and error info
- Created `getCampaignMessages` API wrapper for fetching per-message data
- Built `MessageStatusTable` component with sortable columns (phone, status, sent_at, delivered_at), filter chips with count badges, status badges with icons
- Created `CampaignDetail` page with campaign info header, 4 summary cards (Total/Sent/Delivered/Failed), progress bar for active campaigns, and 2s polling during sending state
- Added `Delivered` column to CampaignList showing `delivered_count / sent_count`
- Made campaign names clickable to navigate to CampaignDetail
- Wired `campaign_detail` page into App.tsx routing with `detailCampaignId` state management

## Task Commits

Each task was committed atomically:

1. **task 1: Update types and API lib for delivery tracking** - `123d3a8` (feat)
2. **task 2: Create CampaignDetail page with MessageStatusTable** - `c904d8d` (feat)
3. **task 3: Wire CampaignDetail into app routing and update CampaignList** - `c1c9cde` (feat)

**Plan metadata:** `bedefd1` (docs: complete plan)

## Files Created/Modified

- `src/types/campaigns.ts` - Added delivered_count to Campaign, new MessageInfo interface
- `src/lib/campaigns.ts` - Added getCampaignMessages API wrapper
- `src/components/MessageStatusTable.tsx` - Created sortable/filterable per-message status table
- `src/pages/CampaignDetail.tsx` - Created campaign detail page with summary cards + message table
- `src/components/CampaignList.tsx` - Added Delivered column, clickable campaign names with onViewDetail
- `src/pages/Campaigns.tsx` - Added onViewDetail prop passthrough
- `src/App.tsx` - Added CampaignDetail import, detailCampaignId state, campaign_detail route
- `src/components/Layout.tsx` - Added campaign_detail to Page type

## Decisions Made

- **Separate page over modal**: The per-message table can have hundreds/thousands of rows; a full page provides better scrolling, sorting, filtering, and back-navigation UX than a modal dialog.
- **Summary cards**: Four cards (Total/Sent/Delivered/Failed) at the top of CampaignDetail give at-a-glance campaign health before scrolling into the per-message table.
- **State-based routing**: Followed existing pattern — `onViewDetail` callback lifts navigation to App.tsx which switches pages, keeping the component tree flat without React Router.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None - all three tasks passed TypeScript strict compilation on first attempt.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Campaign detail with per-message delivery tracking is complete
- Ready for Phase 6 (Dashboard) which will link to campaign details and aggregate delivery metrics
- Campaign list now shows delivered_count, enabling dashboard cards to reference delivery rates

## Self-Check: PASSED

- All 8 files verified on disk
- All 3 commits confirmed in git log
- TypeScript strict compilation passes with no errors
- Total deviations: 0

---

*Phase: 05-webhook-delivery-tracking*
*Completed: 2026-05-29*

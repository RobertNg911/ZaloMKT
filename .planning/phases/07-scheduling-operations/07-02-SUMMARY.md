---
phase: 07-scheduling-operations
plan: 02
subsystem: frontend-scheduling
requires:
  - 07-01-backend-scheduling
affects:
  - src/types/campaigns.ts
  - src/lib/campaigns.ts
  - src/components/CampaignComposer.tsx
  - src/components/CampaignSendDialog.tsx
  - src/components/CampaignList.tsx
  - src/pages/Campaigns.tsx
  - src/pages/CampaignDetail.tsx
tags: [scheduling, clone, resend, drafts, frontend, react]
tech-stack:
  added:
    - "Lucide icons: Clock, Copy, RefreshCw, Edit, Save"
  patterns:
    - "Inline modals for clone/resend dialogs"
    - "Dynamic imports for Tauri API calls"
key-files:
  created: []
  modified:
    - src/types/campaigns.ts
    - src/lib/campaigns.ts
    - src/components/CampaignComposer.tsx
    - src/components/CampaignSendDialog.tsx
    - src/components/CampaignList.tsx
    - src/pages/Campaigns.tsx
    - src/pages/CampaignDetail.tsx
metrics:
  duration: 8 min
  completed: "2026-05-30T18:30:00Z"
  tasks: 3
decisions: []
---

# Phase 07 Plan 02: Scheduling UI Frontend Summary

**Scheduling UI, clone/resend operations, and draft management on the React frontend.** Extended CampaignComposer with schedule toggle (date/time/timezone pickers), save/resume drafts, clone dialog, resend failed dialog, and Scheduled status badge in CampaignList. Completed in 8 minutes across 3 tasks.

## Task Results

| # | Name | Status | Key Changes |
|---|------|--------|-------------|
| 1 | Add frontend types and API wrappers | ✅ | Updated Campaign + CampaignComposeInput with `scheduled_at`/`timezone`, added 5 new types, 5 new API wrappers |
| 2 | Add scheduling UI to CampaignComposer, SendDialog, Campaigns | ✅ | Send Now/Schedule Later toggle, date/time/timezone pickers, Save Draft button, scheduling info in send dialog, draft resume |
| 3 | Add clone/resend/draft-resume actions | ✅ | Scheduled badge in CampaignList, Clone/Resume action buttons, Clone dialog, Resend Failed button + dialog, draft resume via restore form state |

## Deviations from Plan

**None — plan executed exactly as written.**

## Files Modified

### src/types/campaigns.ts
- Added `scheduled_at: string | null` and `timezone: string | null` to `Campaign` and `CampaignComposeInput`
- Added `CloneCampaignInput`, `CloneCampaignResult`, `ResendFailedInput`, `DraftSaveInput`, `DraftResumeData` types

### src/lib/campaigns.ts
- Added 5 API wrapper functions: `cloneCampaign`, `resendFailed`, `saveDraft`, `getDrafts`, `resumeDraft`
- All follow the existing `invokeCommand` + dynamic auth import pattern

### src/components/CampaignComposer.tsx
- Added send mode toggle ("Send Now" / "Schedule for Later") with radio-style buttons
- Schedule mode shows date input, time input, timezone selector (default: Asia/Ho_Chi_Minh)
- Builds `scheduled_at` ISO string and passes `timezone` on compose
- Validates: scheduled time must be in the future, warns about time window (06:00-22:00)
- Added "Save as Draft" button with 3-second confirmation toast
- Added `onSaveDraft` callback prop and `initialData` prop for draft resume
- Draft resume populates all form fields from saved state with blue info banner

### src/components/CampaignSendDialog.tsx
- Added `scheduledAt` and `timezone` props
- Shows "Scheduled for: [date] [time] ([timezone])" row when scheduled
- Changes dialog title to "Schedule Campaign" and confirm button to "Schedule Send"
- Time window warning only blocks send for immediate sends (not scheduled)

### src/components/CampaignList.tsx
- Added `onClone` and `onResumeDraft` props
- Shows "Scheduled" amber badge with `Clock` icon and date for scheduled campaigns
- Added Actions column with Clone/Resume buttons using `Copy` and `Edit` icons
- Clone button appears on non-draft campaigns (completed/partial/failed/scheduled)
- Resume button appears on draft campaigns (status=draft, no scheduled_at)

### src/pages/Campaigns.tsx
- Added `handleSaveDraft` handler with dynamic import of `saveDraft`
- Added clone dialog state, `handleClone` and `handleConfirmClone` handlers
- Added `handleResumeDraft` handler that calls `resumeDraft`, creates `DraftSaveInput`, switches to compose tab
- Inline clone dialog modal with campaign name input, loading state, success feedback
- Passes `onClone` and `onResumeDraft` to CampaignList, `initialData` to CampaignComposer

### src/pages/CampaignDetail.tsx
- Added "Resend Failed (N)" button when `failed_count > 0` with `RefreshCw` icon
- Added resend confirmation dialog with inline modal, campaign name input, loading state
- Handlers: `handleResendFailed` sets default name, `handleConfirmResend` calls `resendFailed`
- Success alert shows contact count for resend

## Verification

- `npx tsc --noEmit --strict` — ✅ 0 errors
- CampaignComposer has schedule toggle with date/time/timezone pickers — ✅
- CampaignSendDialog shows scheduling info and "Schedule Send" button — ✅
- CampaignList shows "Scheduled" amber badge for scheduled campaigns — ✅
- CampaignList shows Clone/Resume action buttons — ✅
- CampaignDetail shows Resend Failed button when failed_count > 0 — ✅
- Save Draft and Resume Draft workflow — ✅
- Clone dialog creates new campaign with "(Copy)" suffix — ✅
- All existing UI patterns preserved — ✅

## Self-Check

- [x] All 8 modified files exist on disk
- [x] 3 commits created (one per task)
- [x] 0 TypeScript errors
- [x] All plan success criteria addressed

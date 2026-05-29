# Phase 6: Dashboard & Monitoring - Context

**Gathered:** 2026-05-29
**Status:** Ready for planning

<domain>
## Phase Boundary

Users get comprehensive visibility into campaign performance, quota consumption, delivery quality trends, and can export delivery reports as CSV. The dashboard replaces the current placeholder cards with real metrics, charts, and an interactive campaign list. This phase does not include scheduling (Phase 7) or multi-OA management (out of scope).

</domain>

<decisions>
## Implementation Decisions

### Dashboard layout & hierarchy
- **Summary stat cards in a horizontal row** at the top of the dashboard page
- Six stat cards in this order: **Delivery Rate → Total Sent → Delivered → Failed → Quota Remaining → Total Campaigns**
- **Simple number + label only** — no sparklines or delta badges. Clean and minimal.
- Cards show the metric value and label, nothing else

### Chart design
- **Line chart** using Recharts for delivery rate over time (DASH-03)
- **Default time range: Last 7 days**, with preset toggle buttons: **7d / 30d / All**
- **Single data series**: delivery rate line only — no dual axis or multiple series
- Chart placed below stat cards, above the campaign list on the dashboard page

### Campaign list filtering
- **Inline horizontal filter bar** above the campaign history table on the Dashboard page
- Filter controls:
  - **Multi-select chip bar** for status (All / Draft / Sending / Completed / Partial / Failed) — matches existing StatusBadge colors
  - **Date range picker** with preset options
  - **Search by campaign name** — text input
  - **Filter by template** — dropdown
- All filters are visible by default (not collapsible)

### Quota & quality indicators
- **Quota displayed as a stat card** in the top row: progress bar + text showing used/remaining numbers
- **Quality/report rate warning** as a **dismissible banner** at the top of the dashboard
- Warning banner reappears next day if still above threshold
- Banner is prominent — user must actively dismiss it

### CSV export behavior
- **Export button** next to the filter bar, above the campaign list
- **Dropdown button** with two options: "Export Summary CSV" / "Export Detail CSV"
- **Summary CSV**: one row per campaign — name, status, sent, delivered, failed, delivery rate, created date
- **Detail CSV**: one row per message — campaign, phone, status, sent_at, delivered_at, error message
- **Export scope**: currently filtered campaigns (respects active filters)

### OpenCode's Discretion
- Exact stat card component implementation (shadcn Card pattern with large text)
- Chart color scheme and tooltip design
- Filter bar exact layout and spacing
- Recharts version and import approach
- CSV file naming convention
- Progress bar styling for quota card
- Warning banner design (icon, color, text)

</decisions>

<specifics>
## Specific Ideas

- Stat cards should be scannable at a glance — big numbers, subtle label
- Delivery rate card should show percentage (e.g. "94.2%"), not a raw count
- Quota card shows progress bar filling as quota is consumed — colors shift green → amber → red as remaining drops below 50% → 20%
- Status chip colors should match existing CampaignList StatusBadge: green (completed), amber (partial), red (failed), blue (sending), gray (draft)
- Export CSV naming: `zalomkt-campaigns-{date}.csv` and `zalomkt-messages-{date}.csv`

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- **`Campaign` type** (`src/types/campaigns.ts`) — Has sent_count, failed_count, delivered_count, status, created_at, completed_at — all fields needed for stat cards
- **`QuotaInfo` type** (`src/types/campaigns.ts`) — Has daily_quota, remaining, estimated_cost — reusable for quota stat card
- **`CampaignList` component** (`src/components/CampaignList.tsx`) — Sortable table with StatusBadge pattern — reuse + enhance for dashboard campaign list
- **`StatusBadge` pattern** (`src/components/CampaignList.tsx` lines 12-28) — Colored badge per campaign status — reuse for filter chips and table
- **Card component** (`src/components/ui/card.tsx`) — Base component for stat cards
- **Button variants** (`src/components/ui/button.tsx`) — For filter bar and export button
- **invokeCommand pattern** (`src/lib/api.ts`) — Standard Tauri command wrapper
- **getCampaignList** command (`src/lib/campaigns.ts`) — Already returns all campaigns with metrics
- **OAuthStatusBadge** (`src/components/OAuthStatus.tsx`) — Already in top-right of dashboard
- **Page union type** (`src/components/Layout.tsx`) — "dashboard" already wired
- **Campaign detail page** (`src/pages/CampaignDetail.tsx`) — Has per-message MessageStatusTable with sort/filter

### Established Patterns
- **State-based routing** — No React Router, Page union type in App.tsx (already has "dashboard")
- **shadcn/ui copy-paste model** — Add chart components locally (Recharts), no framework lock-in
- **Tailwind CSS v4 CSS-first** — CSS variables for theming, utility classes throughout
- **Tauri commands** — Thin wrappers in `commands/`, business logic in domain modules, registered in `lib.rs`
- **sqlx async SQLite** — For new dashboard aggregation queries (campaign stats, delivery trends)
- **Frontend polling** — 2s interval pattern (used in campaign status polling) — could be used for auto-refresh on dashboard
- **Vietnamese locale** — `vi-VN` date formatting used in CampaignList

### Integration Points
- **New Recharts dependency** — Add `recharts` to package.json (not currently present)
- **New Tauri commands needed**: `get_dashboard_stats` (aggregated totals), `get_delivery_trend` (daily delivery rates for chart), `export_campaigns_csv`, `export_messages_csv`
- **New Rust module**: `dashboard/` in `src-tauri/src/` — handler, models, mod.rs
- **Frontend page update**: Replace placeholder `src/pages/Dashboard.tsx` content with real stats + chart + filterable list
- **Campaign list filtering**: Either enhance existing `getCampaignList` to support filters, or add new filtered query
- **DB**: No schema changes needed — existing `campaigns` and `messages` tables have all required fields
- **Message detail CSV** needs per-message data — already available via `getCampaignMessages` command

</code_context>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope.

</deferred>

---

*Phase: 06-dashboard-monitoring*
*Context gathered: 2026-05-29*

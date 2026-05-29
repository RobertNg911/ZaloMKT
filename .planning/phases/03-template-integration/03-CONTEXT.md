# Phase 3: Template Integration - Context

**Gathered:** 2026-05-29
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can browse approved ZBS templates fetched from Zalo API, map CSV data columns to template parameters through a visual UI, and preview the rendered template with sample data. Templates page is standalone (sidebar nav). Mapping is per-campaign — no preset saving in this phase.

</domain>

<decisions>
## Implementation Decisions

### Template list layout
- **Table rows layout** — not card grid. Table with expandable rows (click row to expand details below).
- **Info shown** — name, tag (transaction/CSKH/promotion), status, params displayed inline at a glance.
- **Filtering** — Tag tabs at top (All / Transaction / CSKH / Promotion). Same tab pattern as Contacts page.
- **Selection** — Expandable table rows. Row click expands inline below that row showing params + mapping controls.

### Parameter mapping UX
- **Interaction** — Drag-and-drop columns onto template param slots. Visual, direct manipulation.
- **Layout** — Two-column: left side shows template params with mapping controls, right side shows preview.
- **Required params** — All params required for preview to work (both required and optional must be mapped).
- **Type hints** — Show Zalo param descriptions alongside each param in the mapping UI (e.g., "customer_name: Tên khách hàng").

### Template preview
- **Location** — Right side panel alongside mapping area. Live preview updates as user maps params.
- **Content** — Both rendered template text with sample data AND a param-to-value binding table.
- **Sample data** — First contact row from the selected data source (auto-pick, predictable).
- **Timing** — Live re-render as each column is dragged to a param. Instant feedback.

### Data source for mapping samples
- **Source** — Recently imported contacts (Phase 2 data). User picks from their imported contact lists.
- **Mapping persistence** — Per-campaign only. No saved presets in Phase 3 — just preview and verify.
- **Page integration** — Standalone Templates page in sidebar nav. Enable the existing disabled nav item ("Coming in Phase 3"). Add `"templates"` to App.tsx page switch.

### OpenCode's Discretion
- Exact table component implementation (build a reusable DataTable or hand-roll)
- Drag-and-drop library selection (@dnd-kit preferred over react-dnd — modern, maintained, tree-shakeable)
- Side panel implementation (animated slide-in vs static column)
- Exact column detection heuristics for auto-mapping
- Tag tab styling and badge colors
- Preview panel transition/animation

</decisions>

<specifics>
## Specific Ideas

- Table with expandable rows should feel like a data table — clean column headers, sortable, scannable
- Drag-and-drop should have visual feedback: column being dragged shows a ghost/preview, drop zone highlights on hover
- Preview side panel should feel like a companion, not a popup — stays open as user interacts with mapping
- "First contact row" means the first row from the most recently imported contact list
- Tag tabs should use the same tag values from Zalo: "transaction", "cskh" (chăm sóc khách hàng), "promotion"

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets
- **Card component** (`src/components/ui/card.tsx`) — could be used in template detail area
- **Button variants** (`src/components/ui/button.tsx`) — for action buttons (sync, preview, etc.)
- **Layout component** (`src/components/Layout.tsx`) — sidebar nav with `"templates"` item already exists (disabled with "Coming in Phase 3")
- **Invoke pattern** (`src/lib/api.ts`) — `invokeCommand<T>()` wrapper for Tauri commands
- **ZaloApiClient** (`src-tauri/src/zalo/api_client.rs`) — already built with token injection + 401 retry. Can be extended with template API methods.
- **`templates` table** — already exists in DB schema (`001_initial.sql`) with all columns: `id`, `zalo_template_id`, `name`, `tag`, `template_type`, `params`, `preview_url`, `status`, `is_uid_template`, `created_at`
- **`Page` type** — already includes `"templates"` string
- **Lucide icons** — FileText, CheckCircle, XCircle, etc. available

### Established Patterns
- **State-based routing** — No React Router; add `"templates"` to App.tsx page switch (already has the union type)
- **shadcn/ui copy-paste model** — Need to add Select, Table, Dialog components locally
- **Tailwind CSS v4 CSS-first** — Use CSS variables for theming, utility classes throughout
- **Rust commands** — Thin wrappers in `commands/`, business logic in domain modules, registered in `lib.rs`
- **sqlx async SQLite** — `sqlx::query_as!()` for compile-time checked template queries
- **Module-level auth token** — `getToken()` from `src/lib/auth.ts` passed to all Tauri commands

### Integration Points
- **Rust dependencies to add**: `reqwest` already exists (Zalo API calls); may need to check if template endpoint needs different client config
- **New commands**: `fetch_and_sync_templates` (from Zalo API), `get_templates` (from local DB), `get_imported_lists` (for data source)
- **Frontend page**: Enable `Templates.tsx` page, wire into App.tsx page switch
- **Sidebar**: Remove `disabled: true` + change tooltip on Templates nav item
- **DB**: `templates` table already exists — may need a `last_synced_at` column or sync metadata

</code_context>

<deferred>
## Deferred Ideas

- Saved template mapping presets — belongs in a future phase (or as Phase 4 enhancement)
- Template filtering by more than tag (search, date, etc.) — Phase 4 if needed
- Template creation/editing UI — explicitly out of scope per PROJECT.md; templates must be pre-approved via Zalo's interface
- Multi-template campaign support — future

</deferred>

---

*Phase: 03-template-integration*
*Context gathered: 2026-05-29*

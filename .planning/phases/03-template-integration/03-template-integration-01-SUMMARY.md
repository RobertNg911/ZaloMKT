---
phase: 03-template-integration
plan: 01
subsystem: templates
tags: [rust, tauri, sqlx, zalo-api, templates]

requires:
  - phase: 01-foundation
    provides: session-based auth, OAuth manager, ZaloApiClient pattern
  - phase: 02-contact-import
    provides: contacts table with imported data, DB migration pattern

provides:
  - Template sync module (models, Zalo API fetch, DB upsert)
  - Template query handler with tag filtering
  - Contact list query by import batch
  - sync_metadata table for tracking sync timestamps
  - Three Tauri commands: sync_templates, get_templates, get_contact_lists

affects:
  - 03-template-integration-02 (frontend templates page)
  - 04-send-engine (template selection for campaigns)

tech-stack:
  added: [reqwest, serde_json (already present - no new deps)]
  patterns:
    - sqlx::query_as with TemplateRow for compile-time checked queries
    - INSERT OR IGNORE for upsert (same pattern as contacts)
    - Token error retry (same 401/-201 pattern as api_client.rs)
    - Session validation in commands (same pattern as contacts_commands)

key-files:
  created:
    - src-tauri/src/templates/mod.rs
    - src-tauri/src/templates/models.rs
    - src-tauri/src/templates/sync.rs
    - src-tauri/src/templates/handler.rs
    - src-tauri/src/commands/templates_commands.rs
    - src-tauri/src/db/migrations/002_sync_metadata.sql
  modified:
    - src-tauri/src/lib.rs
    - src-tauri/src/commands/mod.rs

key-decisions:
  - "INSERT OR IGNORE for template sync (keeps existing rows unchanged on re-sync)"
  - "sync_metadata key-value table for tracking last_synced_at instead of adding column to templates table"
  - "Contact lists grouped by DATE(created_at) since imported contacts share batch timestamps"

patterns-established:
  - "Template module follows contacts module structure: models, sync, handler split"
  - "Function pattern for Zalo API calls with token error (-201) auto-retry"
  - "Local struct definitions for SQL query results (ListGroup, SampleContact) to avoid polluting models.rs"

requirements-completed: [TMPL-01, TMPL-02]

# Metrics
duration: 24 min
completed: 2026-05-29
---

# Phase 3: Template Integration - Plan 01 Summary

**Rust backend for ZBS template sync (Zalo API fetch, SQLite upsert, tag-filtered queries)**

## Performance

- **Duration:** 24 min
- **Started:** 2026-05-29T06:40:00Z
- **Completed:** 2026-05-29T07:04:00Z
- **Tasks:** 2
- **Files modified:** 6 created, 2 modified

## Accomplishments

- Template module (models, sync, handler) with full test suite (26 tests)
- Zalo API template fetch with token error (-201) retry, same pattern as api_client.rs
- DB upsert with INSERT OR IGNORE — when re-syncing, existing templates are preserved
- Template query with optional tag filtering and params JSON parsing for frontend
- Contact list query grouped by import batch date with sample first-row data
- 002_sync_metadata.sql migration for tracking last_synced_at timestamp
- Three Tauri commands registered: sync_templates, get_templates, get_contact_lists
- All 90 tests pass (64 existing + 26 new)

## Task Commits

Each task was committed atomically:

1. **task 1 (TDD RED): add failing tests for template module** - `d82e1a5` (test)
2. **task 1 (TDD GREEN): implement template module with sync and query** - `a4477a0` (feat)
3. **task 2: create Tauri commands and wire into app** - `f90d2f4` (feat)

**Plan metadata:** `pending`

## Files Created/Modified

- `src-tauri/src/templates/mod.rs` - Module declarations for models, sync, handler
- `src-tauri/src/templates/models.rs` - Template, TemplateParam, ZaloTemplateItem, ContactListInfo, SyncResult types
- `src-tauri/src/templates/sync.rs` - Zalo API fetch with retry + DB upsert logic
- `src-tauri/src/templates/handler.rs` - Query logic: get_templates (tag filter), get_contact_lists, sync_and_get_templates
- `src-tauri/src/commands/templates_commands.rs` - Tauri commands wrapping handler functions
- `src-tauri/src/db/migrations/002_sync_metadata.sql` - Key-value sync_metadata table
- `src-tauri/src/lib.rs` - Added mod templates + 3 command registrations
- `src-tauri/src/commands/mod.rs` - Added pub mod templates_commands

## Decisions Made

- **INSERT OR IGNORE sync**: When re-syncing templates from Zalo, existing rows are preserved. This prevents overwriting user modifications and matches the contract import pattern.
- **sync_metadata as key-value table**: Separate table tracks last_synced_at instead of adding a column to the templates table. Cleaner separation of concerns and avoids migration complexity on the existing table.
- **Contact list grouping by DATE(created_at)**: Imported contacts share batch timestamps, so grouping by date portion naturally groups by import batch without needing an explicit batch/import_id column.
- **No new Rust dependencies**: reqwest and serde_json are already in Cargo.toml from Phase 1 — template module uses only existing dependencies.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- TDD RED phase had nested tokio Runtime in test helpers (insert_test_template created a new Runtime inside a block_on). Fixed by making the helper async and using .await within the existing Runtime.
- ZaloTemplateParamResponse needed Serialize derive for serde_json::to_string() call in sync.rs (for params JSON serialization). Added #[derive(Serialize)].

## Next Phase Readiness

- Backend data foundation ready for Plan 02 (frontend templates page)
- sync_templates, get_templates, get_contact_lists commands available for React frontend
- Plan 02 can build the Templates page UI, tag filter tabs, parameter mapping, and preview panel

## Self-Check: PASSED

All files verified on disk (6 created, 2 modified). All 3 commits confirmed in git history.

---

*Phase: 03-template-integration*
*Completed: 2026-05-29*

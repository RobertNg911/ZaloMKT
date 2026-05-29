# Phase 2: Contact Import - Context

**Gathered:** 2026-05-29
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can import phone numbers from CSV or Excel files with automatic validation, normalization, deduplication, and blacklist management — purely local DB operations, no Zalo API calls.

</domain>

<decisions>
## Implementation Decisions

### Import flow UX
- **Wizard-based flow** — Step-by-step: 1) Select file, 2) Preview parsed rows, 3) Resolve duplicates, 4) Confirm import
- **Entry point** — Import button on a dedicated Contacts page (already wired in sidebar nav, disabled)
- **Post-import** — Show summary (X imported, Y skipped, Z duplicates), then transition to contact list filtered to new entries
- **Processing model** — Blocking (stay on page during import). <1K contacts processes in seconds, no need for background handling
- **File picker** — Use Tauri's native file dialog for CSV/Excel file selection

### Column detection
- **Auto-detect by header** — Scan first row for known headers (phone, số điện thoại, name, tên, etc.), auto-map to DB columns. User can manually override if detection is wrong
- **Phone required, name optional** — Phone is the primary key. Name is nice-to-have
- **Extra columns** — All unrecognized columns stored as `custom_fields` JSON in the contacts table (no schema changes needed)
- **No compound field parsing** — Users provide clean columns; no auto-splitting of "Name - Phone" formats

### Duplicate resolution
- **Existing DB duplicates** — Auto-skip, report count in import summary
- **Intra-file duplicates** — Keep first occurrence, skip rest, report in summary
- **Matching** — Exact match only on normalized phone number. No fuzzy matching
- **Preview indicators** — Preview step shows per-row status: "New", "Duplicate (DB)", "Duplicate (file)", "Blacklisted" — user sees what will happen before clicking Import

### Blacklist management
- **Location** — Tab on Contacts page ("All Contacts" / "Blacklist")
- **Adding numbers** — Manual entry (type phone + reason) + bulk import from CSV
- **Preview flagging** — Blacklisted contacts show "Blacklisted" badge in import preview
- **Un-blacklisting** — Supported with one click. Reason is visible in the blacklist table
- **Enforcement** — Phase 2 adds the flag in DB and import checks; enforcement before send is in Phase 4

### OpenCode's Discretion
- Exact UI layout for wizard steps (stepper vs sequential pages)
- Progress indicator during import
- Preview table design (sort, column show/hide)
- Blacklist CSV import format
- Error display for malformed files
- Phone normalization algorithm (84xxx/0xxx/+84xxx → standard)

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- **Button, Card, Input** — shadcn/ui components available for the import wizard and blacklist UI
- **Layout component** — Sidebar with "Contacts" nav entry already exists (disabled with "Coming in Phase 2" tooltip)
- **Layout.Page type** — Already includes "contacts" — just needs to be wired up
- **invokeCommand<T>()** — Standardized invoke wrapper in src/lib/api.ts
- **cn() utility** — Class merging for Tailwind CSS
- **Lucide icons** — Already available in dependencies

### Established Patterns
- **State-based routing** — No React Router; add "contacts" to the Page union type and switch case in App.tsx
- **shadcn/ui copy-paste model** — Add new components as local copies, no framework dependency
- **Tailwind CSS v4 CSS-first** — Use @tailwindcss/vite plugin, CSS variables for theming
- **Rust commands** — Thin wrappers in `commands/` call handler functions, registered in `lib.rs`
- **sqlx async SQLite** — Compile-time checked queries via `sqlx::query!()` or runtime queries via `sqlx::query()`

### Integration Points
- **Rust dependencies to add**: `csv` crate (CSV parsing), `calamine` crate (Excel .xlsx parsing)
- **New commands**: `import_csv`, `import_excel`, `get_contacts`, `get_blacklist`, `add_to_blacklist`, `remove_from_blacklist`, `preview_import`
- **Frontend page**: Add `Contacts.tsx` page component, wire into `App.tsx` page switch
- **DB**: `contacts` table already has all columns needed (phone, name, custom_fields, is_blacklisted, blacklist_reason, UNIQUE(phone))

</code_context>

<specifics>
## Specific Ideas

- Wizard should feel guided but not slow — auto-detect as much as possible so user only clicks "Next" to confirm
- Preview table should be usable: sortable columns, visible row status indicators

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope.

</deferred>

---

*Phase: 02-contact-import*
*Context gathered: 2026-05-29*

---
phase: 02-contact-import
plan: 02
type: execute
wave: 2
depends_on:
  - 02-contact-import-01
files_modified:
  - src/App.tsx
  - src/pages/Contacts.tsx
  - src/components/ImportWizard.tsx
  - src/components/ContactTable.tsx
  - src/components/BlacklistPanel.tsx
  - src/components/Layout.tsx
  - src/pages/Dashboard.tsx
autonomous: true
requirements:
  - CONT-01
  - CONT-02
  - CONT-03
  - CONT-04
  - CONT-05
  - CONT-06
  - CONT-07
user_setup: []
must_haves:
  truths:
    - "User can navigate to Contacts page via sidebar"
    - "User can click Import and select CSV/Excel file via native file dialog"
    - "File preview shows parsed headers, rows, and per-row status indicators"
    - "User can see duplicate, blacklisted, and invalid rows flagged before import"
    - "User can confirm import and see summary (X imported, Y skipped, Z duplicates)"
    - "After import, contact list refreshes to show new entries"
    - "User can switch to Blacklist tab and view all blacklisted contacts"
    - "User can add phone numbers to blacklist manually with reason"
    - "User can remove phone numbers from blacklist with one click"
    - "User can bulk import blacklist from CSV"
  artifacts:
    - path: "src/pages/Contacts.tsx"
      provides: "Main contacts page with All Contacts / Blacklist tabs"
      min_lines: 40
    - path: "src/components/ImportWizard.tsx"
      provides: "Step-by-step import wizard with file selection, preview, and confirm"
      min_lines: 120
    - path: "src/components/ContactTable.tsx"
      provides: "Searchable, sortable contact list table"
      min_lines: 80
    - path: "src/components/BlacklistPanel.tsx"
      provides: "Blacklist management UI with add/remove/bulk-import"
      min_lines: 80
    - path: "src/App.tsx"
      provides: "Contacts page wired into page routing with state"
      min_lines: 10
    - path: "src/components/Layout.tsx"
      provides: "Contacts nav item enabled"
      min_lines: 5
  key_links:
    - from: "src/components/ImportWizard.tsx"
      to: "src/lib/contacts.ts"
      via: "Calls previewImport() and confirmImport()"
      pattern: "previewImport|confirmImport"
    - from: "src/components/ContactTable.tsx"
      to: "src/lib/contacts.ts"
      via: "Calls getContacts()"
      pattern: "getContacts"
    - from: "src/components/BlacklistPanel.tsx"
      to: "src/lib/contacts.ts"
      via: "Calls getBlacklist(), addToBlacklist(), removeFromBlacklist(), importBlacklistCsv()"
      pattern: "getBlacklist|addToBlacklist|removeFromBlacklist"
    - from: "src/pages/Contacts.tsx"
      to: "src/App.tsx"
      via: "Rendered in App.tsx state-based switch"
      pattern: "contacts"
    - from: "src/components/ImportWizard.tsx"
      to: "@tauri-apps/plugin-dialog"
      via: "open() dialog for file selection"
      pattern: "plugin-dialog"
---

<objective>
Build the React frontend for contact import: Contacts page with tabbed layout, step-by-step import wizard with native file dialog and preview, contact list with search, and blacklist management panel.

**Purpose:** This is the user-facing UI for Phase 2. Users interact with the Rust backend commands (from Plan 01) through these components. The wizard guides users through: Select file → Preview → Confirm.

**Output:** Contacts page with Import Wizard, Contact Table, and Blacklist Panel — all wired to backend commands.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/PROJECT.md
@.planning/ROADMAP.md
@.planning/STATE.md
@.planning/phases/02-contact-import/02-CONTEXT.md
@.planning/phases/02-contact-import/02-contact-import-01-PLAN.md

**Wizard steps (from CONTEXT.md):**
1. Select file — Tauri native file dialog for CSV/Excel, filters for .csv/.xlsx/.xls
2. Preview parsed rows — Table with per-row status: New, Duplicate (DB), Duplicate (file), Blacklisted, Invalid
3. Confirm import — Shows summary, user clicks Import → result summary

**Page structure (from CONTEXT.md):**
- Contacts page with tab navigation: "All Contacts" / "Blacklist"
- Import button on Contacts page
- Post-import: summary card, then transition to contact list filtered to new entries

<interfaces>
**From Plan 01 (src/lib/contacts.ts):**
```typescript
export async function previewImport(filePath: string, fileName: string): Promise<PreviewData>;
export async function confirmImport(filePath: string, fileName: string, options: ImportOptions): Promise<ImportResult>;
export async function getContacts(search?: string, page?: number): Promise<[ContactRow[], number]>;
export async function getBlacklist(): Promise<BlacklistEntry[]>;
export async function addToBlacklist(phone: string, reason?: string): Promise<void>;
export async function removeFromBlacklist(phone: string): Promise<void>;
export async function importBlacklistCsv(filePath: string): Promise<ImportResult>;
```

**From Plan 01 (src/types/contacts.ts):**
```typescript
export type RowStatus = 'New' | 'DuplicateDb' | 'DuplicateFile' | 'Blacklisted' | 'Invalid';
export interface PreviewData { headers: string[]; rows: PreviewRow[]; stats: PreviewStats; file_name: string; ... }
export interface PreviewRow { row_number: number; values: string[]; phone?: string; name?: string; status: RowStatus; ... }
export interface PreviewStats { total: number; new: number; duplicate_db: number; duplicate_file: number; blacklisted: number; invalid: number; }
export interface ImportOptions { skip_duplicates: boolean; skip_blacklisted: boolean; phone_column?: string; name_column?: string; }
export interface ImportResult { imported: number; skipped_duplicates: number; skipped_blacklisted: number; invalid: number; errors: string[]; }
export interface ContactRow { id: number; phone: string; name?: string; is_blacklisted: boolean; ... }
export interface BlacklistEntry { id: number; phone: string; name?: string; reason?: string; created_at: string; }
```

**Existing Layout patterns:**
```typescript
// Page type from Layout.tsx — add "contacts"
export type Page = "dashboard" | "campaigns" | "contacts" | "templates" | "settings";

// App.tsx routing pattern:
const renderPage = () => {
  switch (currentPage) {
    case "settings": return <Settings user={user} />;
    case "contacts": return <Contacts user={user} />;  // Add this
    case "dashboard":
    default: return <Dashboard user={user} onNavigate={setCurrentPage} />;
  }
};
```

**Existing invoke wrapper:**
```typescript
import { invokeCommand } from "../lib/api";
// Pattern: invokeCommand<T>("command_name", { arg1, arg2 })
```
</interfaces>

**Key decisions from CONTEXT.md:**
- Wizard-based flow (4 steps: Select → Preview → Confirm → Done)
- Import button on Contacts page
- Auto-detect as much as possible, user just clicks Next
- Preview table should be sortable with row status indicators
- Post-import: show summary then transition to contact list
- Blacklist is a tab on Contacts page
- Manual entry + bulk import from CSV for blacklist
- Un-blacklist with one click
- File dialog uses @tauri-apps/plugin-dialog (Tauri native dialog)

**New npm dependency:**
- `@tauri-apps/plugin-dialog` — for native file selection dialog
</actions>

<tasks>

<task type="auto">
  <name>task 1: Create Contacts page with Import Wizard and Contact Table</name>
  <files>
    src/pages/Contacts.tsx,
    src/components/ImportWizard.tsx,
    src/components/ContactTable.tsx,
    src/lib/contacts.ts,
    src/types/contacts.ts
  </files>
  <action>
    Create the main Contacts page with the import wizard and contact list table.

    **1. npm dependency — Install dialog plugin:**
    ```bash
    npm install @tauri-apps/plugin-dialog
    cd src-tauri && cargo add tauri-plugin-dialog && cd ..
    ```
    Then register the plugin in `src-tauri/src/lib.rs`:
    ```rust
    .plugin(tauri_plugin_dialog::init())
    ```

    **2. src/pages/Contacts.tsx:**
    ```tsx
    import { useState } from "react";
    import type { UserInfo } from "../types/auth";
    import { ImportWizard } from "../components/ImportWizard";
    import { ContactTable } from "../components/ContactTable";
    import { BlacklistPanel } from "../components/BlacklistPanel";

    type ContactsTab = "all" | "blacklist";

    interface ContactsProps {
      user: UserInfo;
    }

    export default function Contacts({ user }: ContactsProps) {
      const [activeTab, setActiveTab] = useState<ContactsTab>("all");
      const [showImport, setShowImport] = useState(false);
      const [importResult, setImportResult] = useState<{ imported: number; skipped: number; } | null>(null);

      const handleImportComplete = (imported: number, skipped: number) => {
        setShowImport(false);
        setImportResult({ imported, skipped });
        // Auto-hide summary after 5 seconds
        setTimeout(() => setImportResult(null), 5000);
      };

      return (
        <div className="space-y-6">
          {/* Header */}
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-3xl font-bold tracking-tight">Contacts</h1>
              <p className="text-muted-foreground">
                Manage your contact list and blacklist
              </p>
            </div>
            {!showImport && activeTab === "all" && (
              <button
                onClick={() => setShowImport(true)}
                className="inline-flex items-center justify-center rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
              >
                Import Contacts
              </button>
            )}
            {showImport && (
              <button
                onClick={() => setShowImport(false)}
                className="inline-flex items-center justify-center rounded-md border border-input px-4 py-2 text-sm font-medium hover:bg-accent transition-colors"
              >
                Back to List
              </button>
            )}
          </div>

          {/* Import result toast */}
          {importResult && (
            <div className="rounded-lg border border-green-200 bg-green-50 p-4 text-sm text-green-800">
              Import complete: <strong>{importResult.imported}</strong> imported,{" "}
              <strong>{importResult.skipped}</strong> skipped
            </div>
          )}

          {/* Tab navigation */}
          <div className="flex border-b">
            <button
              onClick={() => { setActiveTab("all"); setShowImport(false); }}
              className={`px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
                activeTab === "all" && !showImport
                  ? "border-primary text-primary"
                  : "border-transparent text-muted-foreground hover:text-foreground"
              }`}
            >
              All Contacts
            </button>
            <button
              onClick={() => { setActiveTab("blacklist"); setShowImport(false); }}
              className={`px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
                activeTab === "blacklist"
                  ? "border-primary text-primary"
                  : "border-transparent text-muted-foreground hover:text-foreground"
              }`}
            >
              Blacklist
            </button>
          </div>

          {/* Content */}
          {showImport ? (
            <ImportWizard onComplete={handleImportComplete} />
          ) : activeTab === "all" ? (
            <ContactTable />
          ) : (
            <BlacklistPanel />
          )}
        </div>
      );
    }
    ```

    **3. src/components/ImportWizard.tsx:**
    ```tsx
    import { useState } from "react";
    import { open } from "@tauri-apps/plugin-dialog";
    import { previewImport, confirmImport } from "../lib/contacts";
    import type { PreviewData, RowStatus } from "../types/contacts";

    interface ImportWizardProps {
      onComplete: (imported: number, skipped: number) => void;
    }

    type WizardStep = "select" | "preview" | "importing" | "done";

    const statusBadge: Record<RowStatus, { label: string; className: string }> = {
      New: { label: "New", className: "bg-green-100 text-green-700" },
      DuplicateDb: { label: "Duplicate (DB)", className: "bg-yellow-100 text-yellow-700" },
      DuplicateFile: { label: "Duplicate (file)", className: "bg-orange-100 text-orange-700" },
      Blacklisted: { label: "Blacklisted", className: "bg-red-100 text-red-700" },
      Invalid: { label: "Invalid", className: "bg-gray-100 text-gray-500" },
    };

    export function ImportWizard({ onComplete }: ImportWizardProps) {
      const [step, setStep] = useState<WizardStep>("select");
      const [preview, setPreview] = useState<PreviewData | null>(null);
      const [filePath, setFilePath] = useState<string>("");
      const [error, setError] = useState<string>("");
      const [skipDuplicates, setSkipDuplicates] = useState(true);
      const [skipBlacklisted, setSkipBlacklisted] = useState(true);

      const handleSelectFile = async () => {
        try {
          setError("");
          const selected = await open({
            multiple: false,
            directory: false,
            filters: [{
              name: "Contact Files",
              extensions: ["csv", "xlsx", "xls"]
            }]
          });

          if (!selected) return; // User cancelled

          setFilePath(selected);
          setStep("preview");

          // Extract file name from path
          const fileName = selected.split(/[\\/]/).pop() || selected;

          // Load preview
          const data = await previewImport(selected, fileName);
          setPreview(data);
        } catch (err) {
          setError(`Failed to load file: ${err}`);
          setStep("select");
        }
      };

      const handleConfirmImport = async () => {
        try {
          setStep("importing");
          setError("");

          const fileName = filePath.split(/[\\/]/).pop() || filePath;
          const result = await confirmImport(filePath, fileName, {
            skip_duplicates: skipDuplicates,
            skip_blacklisted: skipBlacklisted,
          });

          setStep("done");
          onComplete(result.imported, result.skipped_duplicates + result.skipped_blacklisted);
        } catch (err) {
          setError(`Import failed: ${err}`);
          setStep("preview");
        }
      };

      const handleReselect = () => {
        setStep("select");
        setPreview(null);
        setFilePath("");
        setError("");
      };

      return (
        <div className="rounded-lg border bg-card p-6">
          {/* Step indicator */}
          <div className="mb-6 flex items-center gap-2 text-sm">
            <span className={step === "select" ? "font-semibold text-primary" : "text-muted-foreground"}>
              1. Select File
            </span>
            <span className="text-muted-foreground">→</span>
            <span className={step === "preview" ? "font-semibold text-primary" : "text-muted-foreground"}>
              2. Preview
            </span>
            <span className="text-muted-foreground">→</span>
            <span className={step === "importing" || step === "done" ? "font-semibold text-primary" : "text-muted-foreground"}>
              3. Import
            </span>
          </div>

          {/* Step 1: Select file */}
          {step === "select" && (
            <div className="space-y-4">
              <h3 className="text-lg font-semibold">Select Contact File</h3>
              <p className="text-sm text-muted-foreground">
                Choose a CSV or Excel (.xlsx, .xls) file containing your contacts.
                The first row should contain column headers.
              </p>

              {error && (
                <div className="rounded-md bg-red-50 p-3 text-sm text-red-700">
                  {error}
                </div>
              )}

              <button
                onClick={handleSelectFile}
                className="inline-flex items-center justify-center rounded-md bg-primary px-6 py-3 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
              >
                Browse Files
              </button>
            </div>
          )}

          {/* Step 2: Preview */}
          {step === "preview" && preview && (
            <div className="space-y-4">
              <div className="flex items-center justify-between">
                <h3 className="text-lg font-semibold">Preview: {preview.file_name}</h3>
                <button
                  onClick={handleReselect}
                  className="text-sm text-muted-foreground hover:text-foreground"
                >
                  Choose different file
                </button>
              </div>

              {/* Detected columns */}
              <div className="flex gap-4 text-sm">
                {preview.detected_phone_column && (
                  <div>
                    <span className="text-muted-foreground">Phone column:</span>{" "}
                    <span className="font-medium">{preview.detected_phone_column}</span>
                  </div>
                )}
                {preview.detected_name_column && (
                  <div>
                    <span className="text-muted-foreground">Name column:</span>{" "}
                    <span className="font-medium">{preview.detected_name_column}</span>
                  </div>
                )}
              </div>

              {/* Stats summary */}
              <div className="grid grid-cols-5 gap-3">
                <div className="rounded-md bg-green-50 p-3 text-center">
                  <div className="text-2xl font-bold text-green-700">{preview.stats.new}</div>
                  <div className="text-xs text-green-600">New</div>
                </div>
                <div className="rounded-md bg-yellow-50 p-3 text-center">
                  <div className="text-2xl font-bold text-yellow-700">{preview.stats.duplicate_db + preview.stats.duplicate_file}</div>
                  <div className="text-xs text-yellow-600">Duplicates</div>
                </div>
                <div className="rounded-md bg-red-50 p-3 text-center">
                  <div className="text-2xl font-bold text-red-700">{preview.stats.blacklisted}</div>
                  <div className="text-xs text-red-600">Blacklisted</div>
                </div>
                <div className="rounded-md bg-gray-50 p-3 text-center">
                  <div className="text-2xl font-bold text-gray-500">{preview.stats.invalid}</div>
                  <div className="text-xs text-gray-500">Invalid</div>
                </div>
                <div className="rounded-md bg-blue-50 p-3 text-center">
                  <div className="text-2xl font-bold text-blue-700">{preview.stats.total}</div>
                  <div className="text-xs text-blue-600">Total</div>
                </div>
              </div>

              {/* Options */}
              <div className="flex items-center gap-6 rounded-md border bg-muted/30 p-3">
                <label className="flex items-center gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={skipDuplicates}
                    onChange={(e) => setSkipDuplicates(e.target.checked)}
                    className="rounded"
                  />
                  Skip duplicates
                </label>
                <label className="flex items-center gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={skipBlacklisted}
                    onChange={(e) => setSkipBlacklisted(e.target.checked)}
                    className="rounded"
                  />
                  Skip blacklisted
                </label>
              </div>

              {/* Error display */}
              {error && (
                <div className="rounded-md bg-red-50 p-3 text-sm text-red-700">
                  {error}
                </div>
              )}

              {/* Preview table (first 20 rows) */}
              <div className="max-h-80 overflow-auto rounded-md border">
                <table className="w-full text-sm">
                  <thead className="sticky top-0 bg-muted">
                    <tr>
                      <th className="px-3 py-2 text-left font-medium">#</th>
                      {preview.headers.slice(0, 5).map((h, i) => (
                        <th key={i} className="px-3 py-2 text-left font-medium">{h}</th>
                      ))}
                      <th className="px-3 py-2 text-left font-medium">Status</th>
                    </tr>
                  </thead>
                  <tbody>
                    {preview.rows.slice(0, 50).map((row) => (
                      <tr key={row.row_number} className="border-t hover:bg-muted/50">
                        <td className="px-3 py-1.5 text-muted-foreground">{row.row_number}</td>
                        {row.values.slice(0, 5).map((val, i) => (
                          <td key={i} className="max-w-[200px] truncate px-3 py-1.5">{val || "—"}</td>
                        ))}
                        <td className="px-3 py-1.5">
                          <span className={`inline-block rounded px-2 py-0.5 text-xs font-medium ${statusBadge[row.status]?.className || ""}`}>
                            {statusBadge[row.status]?.label || row.status}
                          </span>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                {preview.rows.length > 50 && (
                  <div className="p-3 text-center text-sm text-muted-foreground">
                    Showing first 50 of {preview.rows.length} rows
                  </div>
                )}
              </div>

              {/* Actions */}
              <div className="flex justify-end gap-3">
                <button
                  onClick={handleReselect}
                  className="rounded-md border border-input px-4 py-2 text-sm font-medium hover:bg-accent transition-colors"
                >
                  Cancel
                </button>
                <button
                  onClick={handleConfirmImport}
                  className="rounded-md bg-primary px-6 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
                >
                  Import {preview.stats.new} Contacts
                </button>
              </div>
            </div>
          )}

          {/* Step 3: Importing */}
          {step === "importing" && (
            <div className="flex flex-col items-center justify-center py-12">
              <div className="mb-4 h-8 w-8 animate-spin rounded-full border-4 border-primary border-t-transparent" />
              <p className="text-muted-foreground">Importing contacts...</p>
            </div>
          )}

          {/* Step 4: Done */}
          {step === "done" && (
            <div className="py-8 text-center">
              <div className="mx-auto mb-4 flex h-12 w-12 items-center justify-center rounded-full bg-green-100">
                <svg className="h-6 w-6 text-green-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                </svg>
              </div>
              <h3 className="text-lg font-semibold">Import Complete</h3>
              <p className="mt-1 text-sm text-muted-foreground">
                Your contacts have been imported successfully.
              </p>
            </div>
          )}
        </div>
      );
    }
    ```

    **4. src/components/ContactTable.tsx:**
    ```tsx
    import { useState, useEffect, useCallback } from "react";
    import { getContacts } from "../lib/contacts";
    import type { ContactRow } from "../types/contacts";
    import { Search } from "lucide-react";

    export function ContactTable() {
      const [contacts, setContacts] = useState<ContactRow[]>([]);
      const [total, setTotal] = useState(0);
      const [page, setPage] = useState(1);
      const [search, setSearch] = useState("");
      const [loading, setLoading] = useState(true);
      const pageSize = 50;

      const loadContacts = useCallback(async () => {
        setLoading(true);
        try {
          const [rows, count] = await getContacts(search || undefined, page);
          setContacts(rows);
          setTotal(count);
        } catch (err) {
          console.error("Failed to load contacts:", err);
        } finally {
          setLoading(false);
        }
      }, [search, page]);

      useEffect(() => {
        loadContacts();
      }, [loadContacts]);

      const totalPages = Math.ceil(total / pageSize);

      return (
        <div className="space-y-4">
          {/* Search */}
          <div className="relative">
            <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
            <input
              type="text"
              placeholder="Search by phone or name..."
              value={search}
              onChange={(e) => { setSearch(e.target.value); setPage(1); }}
              className="w-full rounded-md border border-input bg-background pl-10 pr-4 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            />
          </div>

          {/* Table */}
          <div className="rounded-md border">
            <table className="w-full text-sm">
              <thead className="bg-muted">
                <tr>
                  <th className="px-4 py-3 text-left font-medium">Phone</th>
                  <th className="px-4 py-3 text-left font-medium">Name</th>
                  <th className="px-4 py-3 text-left font-medium">Imported</th>
                </tr>
              </thead>
              <tbody>
                {loading ? (
                  <tr>
                    <td colSpan={3} className="px-4 py-8 text-center text-muted-foreground">
                      Loading...
                    </td>
                  </tr>
                ) : contacts.length === 0 ? (
                  <tr>
                    <td colSpan={3} className="px-4 py-8 text-center text-muted-foreground">
                      {search ? "No contacts match your search." : "No contacts yet. Import some to get started."}
                    </td>
                  </tr>
                ) : (
                  contacts.map((contact) => (
                    <tr key={contact.id} className="border-t hover:bg-muted/50">
                      <td className="px-4 py-3 font-medium">{contact.phone}</td>
                      <td className="px-4 py-3 text-muted-foreground">{contact.name || "—"}</td>
                      <td className="px-4 py-3 text-muted-foreground">{contact.created_at}</td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>

          {/* Pagination */}
          {totalPages > 1 && (
            <div className="flex items-center justify-between text-sm">
              <span className="text-muted-foreground">
                Showing page {page} of {totalPages} ({total} total)
              </span>
              <div className="flex gap-2">
                <button
                  disabled={page <= 1}
                  onClick={() => setPage(page - 1)}
                  className="rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  Previous
                </button>
                <button
                  disabled={page >= totalPages}
                  onClick={() => setPage(page + 1)}
                  className="rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  Next
                </button>
              </div>
            </div>
          )}
        </div>
      );
    }
    ```

    **Why this approach:** The shadcn/ui copy-paste model means we use raw HTML elements with Tailwind classes rather than importing Table/Input/etc. components directly. The wizard step pattern gives users clear guidance without being slow — auto-detection means most users only click Next twice.

    The `@tauri-apps/plugin-dialog` provides a native OS file dialog. The `open()` function returns the file path (or null if cancelled). We then pass that path to the Rust `preview_import` command for parsing. This keeps the frontend responsible for UI feedback (loading, preview rendering) while the backend handles data processing.

    Make sure to register the dialog plugin in lib.rs:
    ```rust
    .plugin(tauri_plugin_dialog::init())
    ```
    And add the capability in capabilities/default.json per the Plan 01 backend instructions.
  </action>
  <verify>
    <automated>npx tsc --noEmit 2>&1 | Select-String -Pattern "error" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - Contacts page renders with "All Contacts" and "Blacklist" tabs
    - Import button shows on All Contacts tab
    - Clicking Import opens native file dialog (CSV/XLSX filters)
    - Preview shows headers, rows with status badges, and stats summary
    - User can toggle skip-duplicates/skip-blacklisted options
    - Confirm import triggers backend and shows done state
    - Contact table shows imported contacts with search and pagination
    - TypeScript compiles without errors
  </done>
</task>

<task type="auto">
  <name>task 2: Create Blacklist panel, wire Contacts page into App routing, enable sidebar nav</name>
  <files>
    src/components/BlacklistPanel.tsx,
    src/App.tsx,
    src/components/Layout.tsx,
    src/pages/Dashboard.tsx
  </files>
  <action>
    Build the BlacklistPanel component and wire everything together.

    **1. src/components/BlacklistPanel.tsx:**
    ```tsx
    import { useState, useEffect, useCallback } from "react";
    import { open } from "@tauri-apps/plugin-dialog";
    import { getBlacklist, addToBlacklist, removeFromBlacklist, importBlacklistCsv } from "../lib/contacts";
    import type { BlacklistEntry } from "../types/contacts";
    import { Plus, Trash2, Upload } from "lucide-react";

    export function BlacklistPanel() {
      const [entries, setEntries] = useState<BlacklistEntry[]>([]);
      const [loading, setLoading] = useState(true);
      const [showAddForm, setShowAddForm] = useState(false);
      const [newPhone, setNewPhone] = useState("");
      const [newReason, setNewReason] = useState("");
      const [error, setError] = useState("");

      const loadBlacklist = useCallback(async () => {
        setLoading(true);
        try {
          const data = await getBlacklist();
          setEntries(data);
        } catch (err) {
          console.error("Failed to load blacklist:", err);
        } finally {
          setLoading(false);
        }
      }, []);

      useEffect(() => {
        loadBlacklist();
      }, [loadBlacklist]);

      const handleAdd = async () => {
        if (!newPhone.trim()) return;
        setError("");
        try {
          await addToBlacklist(newPhone.trim(), newReason.trim() || undefined);
          setNewPhone("");
          setNewReason("");
          setShowAddForm(false);
          loadBlacklist();
        } catch (err) {
          setError(`Failed to add: ${err}`);
        }
      };

      const handleRemove = async (phone: string) => {
        try {
          await removeFromBlacklist(phone);
          loadBlacklist();
        } catch (err) {
          setError(`Failed to remove: ${err}`);
        }
      };

      const handleBulkImport = async () => {
        try {
          const selected = await open({
            multiple: false,
            directory: false,
            filters: [{ name: "CSV Files", extensions: ["csv"] }]
          });
          if (!selected) return;
          await importBlacklistCsv(selected);
          loadBlacklist();
        } catch (err) {
          setError(`Bulk import failed: ${err}`);
        }
      };

      return (
        <div className="space-y-4">
          {/* Actions bar */}
          <div className="flex items-center justify-between">
            <p className="text-sm text-muted-foreground">
              {entries.length} blacklisted number{entries.length !== 1 ? "s" : ""}
            </p>
            <div className="flex gap-2">
              <button
                onClick={() => setShowAddForm(!showAddForm)}
                className="inline-flex items-center gap-1.5 rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent transition-colors"
              >
                <Plus className="h-4 w-4" />
                Add Number
              </button>
              <button
                onClick={handleBulkImport}
                className="inline-flex items-center gap-1.5 rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent transition-colors"
              >
                <Upload className="h-4 w-4" />
                Import CSV
              </button>
            </div>
          </div>

          {/* Error */}
          {error && (
            <div className="rounded-md bg-red-50 p-3 text-sm text-red-700">
              {error}
            </div>
          )}

          {/* Add form */}
          {showAddForm && (
            <div className="rounded-md border p-4 space-y-3">
              <h4 className="font-medium text-sm">Add to Blacklist</h4>
              <input
                type="text"
                placeholder="Phone number (e.g., 0912345678)"
                value={newPhone}
                onChange={(e) => setNewPhone(e.target.value)}
                className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              />
              <input
                type="text"
                placeholder="Reason (optional)"
                value={newReason}
                onChange={(e) => setNewReason(e.target.value)}
                className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              />
              <div className="flex justify-end gap-2">
                <button
                  onClick={() => { setShowAddForm(false); setNewPhone(""); setNewReason(""); }}
                  className="rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent transition-colors"
                >
                  Cancel
                </button>
                <button
                  onClick={handleAdd}
                  disabled={!newPhone.trim()}
                  className="rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50 transition-colors"
                >
                  Add to Blacklist
                </button>
              </div>
            </div>
          )}

          {/* Blacklist table */}
          <div className="rounded-md border">
            <table className="w-full text-sm">
              <thead className="bg-muted">
                <tr>
                  <th className="px-4 py-3 text-left font-medium">Phone</th>
                  <th className="px-4 py-3 text-left font-medium">Name</th>
                  <th className="px-4 py-3 text-left font-medium">Reason</th>
                  <th className="px-4 py-3 text-left font-medium">Added</th>
                  <th className="px-4 py-3 text-right font-medium">Actions</th>
                </tr>
              </thead>
              <tbody>
                {loading ? (
                  <tr>
                    <td colSpan={5} className="px-4 py-8 text-center text-muted-foreground">
                      Loading...
                    </td>
                  </tr>
                ) : entries.length === 0 ? (
                  <tr>
                    <td colSpan={5} className="px-4 py-8 text-center text-muted-foreground">
                      No blacklisted numbers. Add one or import from CSV.
                    </td>
                  </tr>
                ) : (
                  entries.map((entry) => (
                    <tr key={entry.id} className="border-t hover:bg-muted/50">
                      <td className="px-4 py-3 font-medium">{entry.phone}</td>
                      <td className="px-4 py-3 text-muted-foreground">{entry.name || "—"}</td>
                      <td className="px-4 py-3 text-muted-foreground">{entry.reason || "—"}</td>
                      <td className="px-4 py-3 text-muted-foreground">{entry.created_at}</td>
                      <td className="px-4 py-3 text-right">
                        <button
                          onClick={() => handleRemove(entry.phone)}
                          className="inline-flex items-center gap-1 text-sm text-red-600 hover:text-red-800 transition-colors"
                          title="Remove from blacklist"
                        >
                          <Trash2 className="h-4 w-4" />
                          Remove
                        </button>
                      </td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>
      );
    }
    ```

    **2. src/App.tsx — Wire in Contacts page:**
    Add the import and case:
    ```typescript
    import Contacts from "./pages/Contacts";

    // In renderPage():
    case "contacts":
      return <Contacts user={user} />;
    ```

    **3. src/components/Layout.tsx — Enable Contacts nav item:**
    Change the Contacts nav item from `disabled: true` to `disabled: false` (remove the `disabled` and `disabledTooltip` properties):
    ```tsx
    {
      label: "Contacts",
      icon: <Users className="h-5 w-5" />,
      page: "contacts",
    },
    ```

    **4. src/pages/Dashboard.tsx — Update placeholder badge:**
    (No change needed — the "Coming in Phase 2" badge on the Contacts placeholder card will remain since it's static text. Optional: update to link to contacts page.)

    **Why this wiring:** The Layout `Page` type already includes `"contacts"` — we just need to remove the `disabled: true` flag to enable it. The App.tsx switch-case handles routing. The Dashboard card is static placeholder text and doesn't need updating.
  </action>
  <verify>
    <automated>npx tsc --noEmit 2>&1 | Select-String -Pattern "error" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - BlacklistPanel renders with empty state, add form, and bulk import
    - Manual add with phone + reason works
    - One-click remove works with confirmation
    - Bulk import CSV button opens file dialog
    - Contacts nav item is enabled (no longer grayed out)
    - Clicking Contacts navigates to Contacts page
    - TypeScript compiles without errors
  </done>
</task>

</tasks>

<verification>
1. `npx tsc --noEmit` compiles without errors
2. `cd src-tauri && cargo build` succeeds with dialog plugin
3. Contacts sidebar nav item is clickable (no longer disabled)
4. Import button opens native file dialog
5. Preview step shows parsed data correctly after file selection
6. Confirm import triggers backend and shows import summary
7. Blacklist tab shows entries with add/remove/bulk-import
8. Contact list shows imported contacts with search/pagination
</verification>

<success_criteria>
- [ ] Contacts page accessible from sidebar navigation
- [ ] Import wizard guides user through Select → Preview → Confirm flow
- [ ] Native file dialog opens with CSV/XLSX filter
- [ ] Preview table shows per-row status badges
- [ ] Import confirmation shows result summary
- [ ] Blacklist tab shows all blacklisted entries
- [ ] Manual add and bulk CSV import of blacklist works
- [ ] One-click remove from blacklist works
- [ ] Contact table is searchable with pagination
- [ ] All TypeScript compiles clean
</success_criteria>

<output>
After completion, create `.planning/phases/02-contact-import/02-contact-import-02-SUMMARY.md`
</output>

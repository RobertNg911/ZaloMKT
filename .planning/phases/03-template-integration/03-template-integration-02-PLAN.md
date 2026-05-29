---
phase: 03-template-integration
plan: 02
type: execute
wave: 2
depends_on:
  - 03-template-integration-01
files_modified:
  - src/App.tsx
  - src/components/Layout.tsx
  - package.json
files_created:
  - src/types/templates.ts
  - src/lib/templates.ts
  - src/pages/Templates.tsx
  - src/components/TemplateTable.tsx
  - src/components/ParameterMapping.tsx
  - src/components/TemplatePreview.tsx
autonomous: false
requirements:
  - TMPL-01
  - TMPL-02
  - TMPL-03
  - TMPL-04
user_setup: []

must_haves:
  truths:
    - "User can navigate to Templates page and see synced templates in a table"
    - "User can filter templates by tag (All / Transaction / CSKH / Promotion)"
    - "User can click a template row to expand and see parameter details below"
    - "User can select a contact list as data source for sample data"
    - "User can drag column header names onto template parameter slots"
    - "User can see live rendered preview of the template with mapped sample data"
    - "User can trigger manual sync of templates from Zalo API"
    - "Sync status (last synced time + count) is displayed in the UI"
  artifacts:
    - path: "src/types/templates.ts"
      provides: "TypeScript types: Template, TemplateParam, ContactListInfo, SyncResult"
    - path: "src/lib/templates.ts"
      provides: "Frontend invoke wrappers: getTemplates, syncTemplates, getContactLists"
      exports: ["getTemplates", "syncTemplates", "getContactLists"]
    - path: "src/pages/Templates.tsx"
      provides: "Main Templates page with sync button, tag filters, and split-pane layout"
    - path: "src/components/TemplateTable.tsx"
      provides: "Expandable table with tag tabs, row expand to show params"
    - path: "src/components/ParameterMapping.tsx"
      provides: "Drag-and-drop column-to-param mapping with @dnd-kit"
    - path: "src/components/TemplatePreview.tsx"
      provides: "Live preview panel with rendered template text + param binding table"
    - path: "src/App.tsx"
      provides: "Page routing case for 'templates'"
      contains: "case \"templates\""
    - path: "src/components/Layout.tsx"
      provides: "Templates nav item enabled (disabled: false removed)"
      contains: "page: \"templates\""
  key_links:
    - from: "src/pages/Templates.tsx"
      to: "src/components/TemplateTable.tsx"
      via: "Import and render with selectedTemplate state"
    - from: "src/pages/Templates.tsx"
      to: "src/components/ParameterMapping.tsx"
      via: "Pass selected template params, contact lists, and onMap callback"
    - from: "src/pages/Templates.tsx"
      to: "src/components/TemplatePreview.tsx"
      via: "Pass mapped params + sample data for live render"
    - from: "src/pages/Templates.tsx"
      to: "src/lib/templates.ts"
      via: "Import invoke functions for sync and query"
    - from: "src/components/ParameterMapping.tsx"
      to: "src/components/TemplatePreview.tsx"
      via: "mappedParams state updates on drag-drop"
---

<objective>
Create React frontend for template browsing, parameter mapping, and preview.

**Purpose:** Build the Templates page where users can view ZBS templates, map imported contact columns to template parameters via drag-and-drop, and preview the rendered result with live sample data.

**Output:** Templates page with expandable table, @dnd-kit drag-and-drop mapping, and live preview panel.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/phases/03-template-integration/03-CONTEXT.md

<interfaces>
From src/pages/Contacts.tsx (page pattern):
```tsx
export default function Contacts({ user: _user }: ContactsProps) {
  const [activeTab, setActiveTab] = useState<ContactsTab>("all");
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-3xl font-bold tracking-tight">Templates</h1>
        <button ...>Sync Templates</button>
      </div>
      {/* Tag tabs */}
      <div className="flex border-b">
        <button onClick={() => setActiveTab("all")} className="...">All</button>
        ...
      </div>
    </div>
  );
}
```

From src/components/Layout.tsx (nav item pattern):
```tsx
{
  label: "Templates",
  icon: <FileText className="h-5 w-5" />,
  page: "templates",
  disabled: true,
  disabledTooltip: "Coming in Phase 3",
},
```

From src/types/contacts.ts (TS type pattern):
```typescript
export interface ContactRow {
  id: number;
  phone: string;
  name?: string;
  ...
}
```

From src/lib/contacts.ts (invoke wrapper pattern):
```typescript
export async function getContacts(search?: string, page?: number): Promise<[ContactRow[], number]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<[ContactRow[], number]>("get_contacts", { token, search, page });
}
```

Tauri command signatures (from Plan 01):
- `get_templates(token, tag?) -> Vec<Template>`
- `sync_templates(token) -> (Vec<Template>, SyncResult)`
- `get_contact_lists(token) -> Vec<ContactListInfo>`
</interfaces>
</context>

<tasks>

<task type="auto">
  <name>task 1: create template types, frontend lib, and Templates page with expandable table</name>
  <files>
    src/types/templates.ts,
    src/lib/templates.ts,
    src/pages/Templates.tsx,
    src/components/TemplateTable.tsx,
    src/App.tsx,
    src/components/Layout.tsx
  </files>
  <action>
    **Step 1: Create src/types/templates.ts**
    ```typescript
    export interface TemplateParam {
      name: string;
      param_type?: string;
      desc?: string;
      optional?: boolean;
    }

    export interface Template {
      id: number;
      zalo_template_id: string;
      name: string;
      tag?: 'transaction' | 'cskh' | 'promotion';
      template_type?: string;
      params: TemplateParam[];
      preview_url?: string;
      status?: string;
      is_uid_template?: boolean;
      created_at: string;
    }

    export interface SyncResult {
      templates_count: number;
      synced_at: string;
    }

    export interface ContactListInfo {
      name: string;
      contacts_count: number;
      sample_row: string[];
      headers: string[];
    }
    ```

    **Step 2: Create src/lib/templates.ts**
    Follow the pattern from `src/lib/contacts.ts`:
    ```typescript
    import { invokeCommand } from "./api";
    import type { Template, SyncResult, ContactListInfo } from "../types/templates";

    export async function getTemplates(tag?: string): Promise<Template[]> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<Template[]>("get_templates", { token, tag });
    }

    export async function syncTemplates(): Promise<[Template[], SyncResult]> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<[Template[], SyncResult]>("sync_templates", { token });
    }

    export async function getContactLists(): Promise<ContactListInfo[]> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<ContactListInfo[]>("get_contact_lists", { token });
    }
    ```

    **Step 3: Create src/components/TemplateTable.tsx**
    Build an expandable table component that:
    - Accepts `templates: Template[]` and `onSelectTemplate: (t: Template) => void` props
    - Renders a table with columns: Name, Tag, Status, Params count
    - Each row is clickable — clicking expands an inline detail row below (using `<tr><td colSpan={4}>...</td></tr>` pattern)
    - Expanded row shows:
      - Template metadata (type, preview URL if exists, created date)
      - Parameter list: each param shown with name, type hint badge, description, and optional indicator
      - "Select for Mapping" button that calls `onSelectTemplate`
    - Uses shadcn/ui styling (border, hover states, text-muted-foreground for meta text)
    - Tag column shows a colored badge: blue for "transaction", green for "cskh", orange for "promotion"
    - No additional npm dependencies — pure React + Tailwind + Lucide icons (ChevronDown, ChevronRight, FileText, CheckCircle, XCircle)
    - Sortable by name (default ascending)
    - Empty state: "No templates found. Sync with Zalo API to get started."

    **Step 4: Create src/pages/Templates.tsx**
    Main Templates page following the Contacts page pattern:

    ```tsx
    import { useState, useEffect, useCallback } from "react";
    import type { UserInfo } from "../types/auth";
    import type { Template, ContactListInfo, SyncResult } from "../types/templates";
    import { getTemplates, syncTemplates, getContactLists } from "../lib/templates";
    import { TemplateTable } from "../components/TemplateTable";
    import { ParameterMapping } from "../components/ParameterMapping";
    import { TemplatePreview } from "../components/TemplatePreview";
    import { RefreshCw, FileText } from "lucide-react";

    interface TemplatesProps { user: UserInfo; }

    export default function Templates({ user: _user }: TemplatesProps) {
      const [templates, setTemplates] = useState<Template[]>([]);
      const [filteredTemplates, setFilteredTemplates] = useState<Template[]>([]);
      const [activeTag, setActiveTag] = useState<string>("all");
      const [selectedTemplate, setSelectedTemplate] = useState<Template | null>(null);
      const [contactLists, setContactLists] = useState<ContactListInfo[]>([]);
      const [selectedList, setSelectedList] = useState<string | null>(null);
      const [mappedParams, setMappedParams] = useState<Record<string, string>>({});
      const [syncing, setSyncing] = useState(false);
      const [syncResult, setSyncResult] = useState<SyncResult | null>(null);
      const [loading, setLoading] = useState(true);

      // Tags from CONTEXT.md: All, Transaction, CSKH, Promotion
      const tags = ["all", "transaction", "cskh", "promotion"];

      const loadTemplates = useCallback(async () => {
        try {
          const data = await getTemplates();
          setTemplates(data);
        } catch (e) {
          console.error("Failed to load templates", e);
        }
      }, []);

      const loadContactLists = useCallback(async () => {
        try {
          const lists = await getContactLists();
          setContactLists(lists);
          if (lists.length > 0) setSelectedList(lists[0].name);
        } catch (e) {
          console.error("Failed to load contact lists", e);
        }
      }, []);

      useEffect(() => {
        Promise.all([loadTemplates(), loadContactLists()]).finally(() => setLoading(false));
      }, [loadTemplates, loadContactLists]);

      // Filter by active tag
      useEffect(() => {
        if (activeTag === "all") {
          setFilteredTemplates(templates);
        } else {
          setFilteredTemplates(templates.filter(t => t.tag === activeTag));
        }
      }, [templates, activeTag]);

      const handleSync = async () => {
        setSyncing(true);
        try {
          const [newTemplates, result] = await syncTemplates();
          setTemplates(newTemplates);
          setSyncResult(result);
          setTimeout(() => setSyncResult(null), 5000);
        } catch (e) {
          console.error("Sync failed", e);
        }
        setSyncing(false);
      };

      const handleSelectTemplate = (t: Template) => {
        setSelectedTemplate(t);
        setMappedParams({}); // Reset mapping when new template selected
      };

      const handleMapParam = (paramName: string, columnName: string) => {
        setMappedParams(prev => ({ ...prev, [paramName]: columnName }));
      };

      // Get sample data from selected contact list
      const currentSampleData = selectedList
        ? contactLists.find(l => l.name === selectedList)
        : null;

      return (
        <div className="space-y-6">
          {/* Header */}
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-3xl font-bold tracking-tight">Templates</h1>
              <p className="text-muted-foreground">
                Browse ZBS templates, map parameters, and preview before sending
              </p>
            </div>
            <button onClick={handleSync} disabled={syncing}
              className="inline-flex items-center gap-2 rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors disabled:opacity-50">
              <RefreshCw className={`h-4 w-4 ${syncing ? "animate-spin" : ""}`} />
              {syncing ? "Syncing..." : "Sync Templates"}
            </button>
          </div>

          {/* Sync result toast */}
          {syncResult && (
            <div className="rounded-lg border border-green-200 bg-green-50 p-4 text-sm text-green-800">
              Synced <strong>{syncResult.templates_count}</strong> templates — {new Date(syncResult.synced_at).toLocaleString()}
            </div>
          )}

          {loading ? (
            <div className="text-center text-muted-foreground py-12">Loading templates...</div>
          ) : (
            <>
              {/* Two-column layout for mapping */}
              <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                {/* Left: Template list + table */}
                <div className="lg:col-span-2 space-y-4">
                  {/* Tag tabs */}
                  <div className="flex border-b">
                    {tags.map(tag => (
                      <button key={tag}
                        onClick={() => setActiveTag(tag)}
                        className={`px-4 py-2 text-sm font-medium border-b-2 transition-colors capitalize ${
                          activeTag === tag
                            ? "border-primary text-primary"
                            : "border-transparent text-muted-foreground hover:text-foreground"
                        }`}
                      >
                        {tag === "all" ? "All" : tag}
                      </button>
                    ))}
                  </div>

                  {/* Template table */}
                  <TemplateTable
                    templates={filteredTemplates}
                    selectedTemplateId={selectedTemplate?.id ?? null}
                    onSelectTemplate={handleSelectTemplate}
                  />
                </div>

                {/* Right: Preview panel (shown when template selected) */}
                <div className="lg:col-span-1">
                  {selectedTemplate ? (
                    <TemplatePreview
                      template={selectedTemplate}
                      mappedParams={mappedParams}
                      sampleData={currentSampleData}
                    />
                  ) : (
                    <div className="rounded-lg border border-dashed p-8 text-center text-muted-foreground">
                      <FileText className="h-12 w-12 mx-auto mb-2 opacity-50" />
                      <p>Select a template to preview</p>
                    </div>
                  )}
                </div>
              </div>

              {/* Parameter mapping area (shown when template + contact list selected) */}
              {selectedTemplate && contactLists.length > 0 && (
                <ParameterMapping
                  template={selectedTemplate}
                  contactLists={contactLists}
                  selectedList={selectedList}
                  onSelectList={setSelectedList}
                  mappedParams={mappedParams}
                  onMapParam={handleMapParam}
                />
              )}

              {selectedTemplate && contactLists.length === 0 && (
                <div className="rounded-lg border border-amber-200 bg-amber-50 p-4 text-sm text-amber-800">
                  No contacts imported yet. Import contacts first (Contacts page) to use sample data for preview.
                </div>
              )}
            </>
          )}
        </div>
      );
    }
    ```

    **Step 5: Wire into routing**
    - **src/App.tsx**:
      - Add `import Templates from "./pages/Templates";`
      - Add case `"templates": return <Templates user={user} />;` in `renderPage()` switch
    - **src/components/Layout.tsx**:
      - Change the Templates nav item: remove `disabled: true` and `disabledTooltip: "Coming in Phase 3"` — set `disabled: false` (or just remove the disabled property)
  </action>
  <verify>
    <automated>npx tsc --noEmit 2>&1 | findstr /v "TS" | findstr "error"</automated>
  </verify>
  <done>
    `npx tsc --noEmit` passes with no errors. Templates page renders with table, tag tabs, and sync button. Navigation works between pages.
  </done>
</task>

<task type="auto">
  <name>task 2: create drag-and-drop parameter mapping and live preview panel</name>
  <files>
    src/components/ParameterMapping.tsx,
    src/components/TemplatePreview.tsx,
    package.json
  </files>
  <action>
    **Step 1: Install @dnd-kit**
    ```bash
    npm install @dnd-kit/core @dnd-kit/sortable @dnd-kit/utilities
    ```
    Using `@dnd-kit` (per CONTEXT.md discretion: preferred over react-dnd — modern, maintained, tree-shakeable).

    **Step 2: Create src/components/ParameterMapping.tsx**
    Two-panel drag-and-drop mapping component:

    ```tsx
    import { useState } from "react";
    import { DndContext, DragOverlay, useDraggable, useDroppable } from "@dnd-kit/core";
    import type { DragEndEvent, DragStartEvent } from "@dnd-kit/core";
    import type { Template, TemplateParam, ContactListInfo } from "../types/templates";
    import { ArrowRight, X } from "lucide-react";

    interface ParameterMappingProps {
      template: Template;
      contactLists: ContactListInfo[];
      selectedList: string | null;
      onSelectList: (name: string) => void;
      mappedParams: Record<string, string>;
      onMapParam: (paramName: string, columnName: string) => void;
    }

    // Draggable column chip
    function DraggableColumn({ name, isMapped }: { name: string; isMapped: boolean }) {
      const { attributes, listeners, setNodeRef, transform, isDragging } = useDraggable({ id: `col-${name}` });
      const style = transform ? {
        transform: `translate(${transform.x}px, ${transform.y}px)`,
        opacity: isDragging ? 0.5 : 1,
      } : undefined;

      return (
        <div ref={setNodeRef} {...listeners} {...attributes}
          className={`inline-flex items-center gap-1 px-3 py-1.5 rounded-md text-sm cursor-grab active:cursor-grabbing border transition-colors ${
            isMapped
              ? "bg-green-50 border-green-300 text-green-700 line-through opacity-60"
              : "bg-background border-input hover:border-primary hover:bg-accent"
          }`}
          style={style}
        >
          {name}
        </div>
      );
    }

    // Droppable param slot
    function ParamSlot({ param, mappedColumn, onClear, isMatched }: {
      param: TemplateParam;
      mappedColumn: string | null;
      onClear: () => void;
      isMatched: boolean;
    }) {
      const { isOver, setNodeRef } = useDroppable({ id: `param-${param.name}` });
      return (
        <div ref={setNodeRef}
          className={`flex items-center gap-3 p-3 rounded-lg border-2 transition-colors ${
            isOver ? "border-primary bg-primary/5" : mappedColumn ? "border-green-300 bg-green-50/50" : "border-dashed border-muted-foreground/30"
          }`}
        >
          <div className="flex-1 min-w-0">
            <div className="text-sm font-medium">{param.name}</div>
            {param.desc && <div className="text-xs text-muted-foreground truncate">{param.desc}</div>}
            <div className="flex gap-2 mt-1">
              {param.param_type && (
                <span className="text-[10px] bg-muted px-1.5 py-0.5 rounded text-muted-foreground">{param.param_type}</span>
              )}
              {!param.optional && (
                <span className="text-[10px] bg-red-50 text-red-600 px-1.5 py-0.5 rounded">Required</span>
              )}
            </div>
          </div>
          <div className="flex items-center gap-2">
            {mappedColumn ? (
              <>
                <span className="text-sm font-medium text-green-700">{mappedColumn}</span>
                {isMatched && <span className="text-[10px] bg-green-100 text-green-700 px-1.5 rounded">Auto</span>}
                <button onClick={onClear} className="p-1 hover:bg-muted rounded">
                  <X className="h-3 w-3 text-muted-foreground" />
                </button>
              </>
            ) : (
              <span className="text-xs text-muted-foreground">Drop column here</span>
            )}
          </div>
        </div>
      );
    }

    export function ParameterMapping({
      template, contactLists, selectedList, onSelectList, mappedParams, onMapParam
    }: ParameterMappingProps) {
      const [activeDragId, setActiveDragId] = useState<string | null>(null);
      const currentList = contactLists.find(l => l.name === selectedList);
      const headers = currentList?.headers ?? [];

      // Auto-mapping heuristic: try to match column names to param names (case-insensitive)
      const autoMappings: Record<string, string> = {};
      if (currentList) {
        for (const param of template.params) {
          const match = headers.find(h => h.toLowerCase() === param.name.toLowerCase());
          if (match) autoMappings[param.name] = match;
        }
      }

      // Pre-fill auto-mappings on list change
      // (handled by parent via mappedParams state reset — we just show suggestions)

      const handleDragEnd = (event: DragEndEvent) => {
        setActiveDragId(null);
        const { active, over } = event;
        if (!over || !active) return;

        const columnName = String(active.id).replace("col-", "");
        const paramName = String(over.id).replace("param-", "");

        // Verify param exists in template
        if (template.params.some(p => p.name === paramName) && headers.includes(columnName)) {
          onMapParam(paramName, columnName);
        }
      };

      const handleDragStart = (event: DragStartEvent) => {
        setActiveDragId(String(event.active.id));
      };

      const isColumnMapped = (col: string) => Object.values(mappedParams).includes(col);

      return (
        <div className="space-y-4 rounded-lg border p-6">
          <div className="flex items-center justify-between">
            <h3 className="text-lg font-semibold">Parameter Mapping</h3>
            {/* Contact list selector */}
            <select
              value={selectedList ?? ""}
              onChange={e => onSelectList(e.target.value)}
              className="rounded-md border border-input bg-background px-3 py-1.5 text-sm"
            >
              {contactLists.map(list => (
                <option key={list.name} value={list.name}>
                  {list.name} ({list.contacts_count} contacts)
                </option>
              ))}
            </select>
          </div>

          {currentList ? (
            <DndContext onDragStart={handleDragStart} onDragEnd={handleDragEnd}>
              <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
                {/* Left: Available columns (draggable) */}
                <div>
                  <h4 className="text-sm font-medium text-muted-foreground mb-3">Available Columns</h4>
                  <div className="flex flex-wrap gap-2">
                    {headers.map(h => (
                      <DraggableColumn key={h} name={h} isMapped={isColumnMapped(h)} />
                    ))}
                  </div>
                  <p className="text-xs text-muted-foreground mt-2">
                    Drag a column name onto a parameter slot below to map it
                  </p>
                </div>

                {/* Right: Template params (droppable) */}
                <div>
                  <h4 className="text-sm font-medium text-muted-foreground mb-3">Template Parameters</h4>
                  <div className="space-y-2">
                    {template.params.map(param => (
                      <ParamSlot
                        key={param.name}
                        param={param}
                        mappedColumn={mappedParams[param.name] ?? null}
                        isMatched={(autoMappings[param.name] === mappedParams[param.name]) && !!autoMappings[param.name]}
                        onClear={() => onMapParam(param.name, "")}
                      />
                    ))}
                  </div>
                </div>
              </div>

              <DragOverlay>
                {activeDragId && activeDragId.startsWith("col-") ? (
                  <div className="inline-flex items-center gap-1 px-3 py-1.5 rounded-md text-sm bg-primary text-primary-foreground shadow-lg">
                    {activeDragId.replace("col-", "")}
                  </div>
                ) : null}
              </DragOverlay>
            </DndContext>
          ) : (
            <p className="text-sm text-muted-foreground">Select a contact list above to see available columns</p>
          )}

          {/* Mapping summary */}
          <div className="border-t pt-4 mt-4">
            <div className="flex items-center justify-between text-sm">
              <span className="text-muted-foreground">
                {Object.keys(mappedParams).filter(k => mappedParams[k]).length} / {template.params.length} parameters mapped
              </span>
              <span className="text-xs text-muted-foreground">
                {template.params.length === 0 ? "No parameters needed" :
                 Object.keys(mappedParams).filter(k => mappedParams[k]).length === template.params.length ? "All mapped ✓" :
                 `${template.params.length - Object.keys(mappedParams).filter(k => mappedParams[k]).length} remaining`}
              </span>
            </div>
          </div>
        </div>
      );
    }
    ```

    **Step 3: Create src/components/TemplatePreview.tsx**
    Right-side live preview panel:

    ```tsx
    import type { Template, ContactListInfo } from "../types/templates";
    import { Card, CardContent, CardHeader, CardTitle } from "./ui/card";
    import { FileText } from "lucide-react";

    interface TemplatePreviewProps {
      template: Template;
      mappedParams: Record<string, string>;
      sampleData: ContactListInfo | null | undefined;
    }

    export function TemplatePreview({ template, mappedParams, sampleData }: TemplatePreviewProps) {
      const allMapped = template.params.length > 0 && template.params.every(p => mappedParams[p.name]);

      // Build preview text: substitute param names with sample values
      const getSampleValue = (paramName: string): string => {
        if (!sampleData) return `{{${paramName}}}`;
        const columnName = mappedParams[paramName];
        if (!columnName) return `{{${paramName}}}`;
        const colIndex = sampleData.headers.indexOf(columnName);
        if (colIndex === -1 || colIndex >= sampleData.sample_row.length) return `{{${paramName}}}`;
        return sampleData.sample_row[colIndex] || `{{${paramName}}}`;
      };

      const RenderedPreview = () => {
        if (template.params.length === 0) {
          return <p className="text-sm text-muted-foreground italic">No parameters — static template</p>;
        }
        if (!allMapped) {
          return (
            <div className="space-y-2">
              {template.params.map(p => (
                <span key={p.name} className="inline-block bg-muted px-2 py-0.5 rounded text-sm text-muted-foreground mr-1">
                  {`{{${p.name}}}`}
                </span>
              ))}
              <p className="text-xs text-muted-foreground mt-2">Map all parameters to see rendered preview</p>
            </div>
          );
        }
        return (
          <p className="text-sm">
            {template.params.map((p, i) => (
              <span key={p.name}>
                {i > 0 && <span> </span>}
                <span className="bg-green-100 text-green-800 px-1.5 py-0.5 rounded text-sm font-medium">
                  {getSampleValue(p.name)}
                </span>
              </span>
            ))}
          </p>
        );
      };

      return (
        <Card>
          <CardHeader className="pb-3">
            <div className="flex items-center gap-2">
              <FileText className="h-5 w-5 text-muted-foreground" />
              <CardTitle className="text-lg">{template.name}</CardTitle>
            </div>
            {template.tag && (
              <span className={`inline-block text-[10px] px-2 py-0.5 rounded-full font-medium ${
                template.tag === "transaction" ? "bg-blue-100 text-blue-700" :
                template.tag === "cskh" ? "bg-green-100 text-green-700" :
                "bg-orange-100 text-orange-700"
              }`}>
                {template.tag}
              </span>
            )}
          </CardHeader>
          <CardContent className="space-y-4">
            {/* Rendered template preview */}
            <div>
              <h4 className="text-xs font-medium text-muted-foreground uppercase tracking-wide mb-2">Rendered Preview</h4>
              <div className="rounded-lg bg-muted/50 p-4 min-h-[60px]">
                <RenderedPreview />
              </div>
            </div>

            {/* Param-to-value binding table */}
            <div>
              <h4 className="text-xs font-medium text-muted-foreground uppercase tracking-wide mb-2">Parameter Bindings</h4>
              <div className="overflow-hidden rounded-lg border">
                <table className="w-full text-sm">
                  <thead>
                    <tr className="bg-muted/50">
                      <th className="text-left px-3 py-2 font-medium text-muted-foreground text-xs">Parameter</th>
                      <th className="text-left px-3 py-2 font-medium text-muted-foreground text-xs">Mapped Column</th>
                      <th className="text-left px-3 py-2 font-medium text-muted-foreground text-xs">Sample Value</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y">
                    {template.params.map(p => (
                      <tr key={p.name} className={mappedParams[p.name] ? "" : "opacity-50"}>
                        <td className="px-3 py-2">
                          <span className="font-medium">{p.name}</span>
                          {p.desc && <span className="text-xs text-muted-foreground ml-1">({p.desc})</span>}
                        </td>
                        <td className="px-3 py-2">
                          {mappedParams[p.name] ? (
                            <span className="text-green-700">{mappedParams[p.name]}</span>
                          ) : (
                            <span className="text-muted-foreground italic">Not mapped</span>
                          )}
                        </td>
                        <td className="px-3 py-2 text-muted-foreground">
                          {getSampleValue(p.name)}
                        </td>
                      </tr>
                    ))}
                    {template.params.length === 0 && (
                      <tr>
                        <td colSpan={3} className="px-3 py-4 text-center text-muted-foreground text-xs">
                          No parameters in this template
                        </td>
                      </tr>
                    )}
                  </tbody>
                </table>
              </div>
            </div>

            {/* Sample data source info */}
            {sampleData && (
              <div className="text-xs text-muted-foreground border-t pt-3">
                Sample data from: <span className="font-medium">{sampleData.name}</span> ({sampleData.contacts_count} contacts)
              </div>
            )}
          </CardContent>
        </Card>
      );
    }
    ```

    **Step 4: Update Templates.tsx to pass props to ParameterMapping and TemplatePreview**
    The Templates.tsx from Task 1 already imports and renders these components. Ensure:
    - `ParameterMapping` receives correct props
    - `TemplatePreview` receives correct props
    - The layout is responsive (3-col on lg, stacked on mobile as specified)
  </action>
  <verify>
    <automated>npx tsc --noEmit 2>&1</automated>
  </verify>
  <done>
    `npx tsc --noEmit` passes. Drag-and-drop works with visual feedback. Preview panel updates live. Auto-mapping suggests column matches.
  </done>
</task>

</tasks>

<verification>
1. `npx tsc --noEmit` passes with no errors
2. `npm list @dnd-kit/core` shows installed package
3. All TypeScript imports are clean (no unused variables, no implicit any)
4. Templates page navigates correctly from sidebar
5. Template table renders with data, expandable rows, and tag filtering
6. Parameter mapping has working drag-and-drop with visual feedback
7. Preview panel shows both rendered text and binding table
8. Empty states handled: no templates, no contacts, no parameters
</verification>

<success_criteria>
- TypeScript compiles cleanly
- @dnd-kit package installed
- Templates page fully functional: browse, filter, map params via drag-drop, live preview
- All user decisions from CONTEXT.md implemented (table layout, expandable rows, tag tabs, drag-and-drop, two-column mapping, live preview with rendered text + binding table)
- Sidebar navigation enabled for Templates
- Empty and loading states handled gracefully
</success_criteria>

<output>
After completion, create `.planning/phases/03-template-integration/03-template-integration-02-SUMMARY.md`
</output>

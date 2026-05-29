---
phase: 04-send-engine
plan: 02
type: execute
wave: 2
depends_on:
  - 04-send-engine-01
files_modified:
  - src/App.tsx
  - src/components/Layout.tsx
files_created:
  - src/types/campaigns.ts
  - src/lib/campaigns.ts
  - src/pages/Campaigns.tsx
  - src/components/CampaignComposer.tsx
  - src/components/CampaignList.tsx
  - src/components/CampaignSendDialog.tsx
autonomous: false
requirements:
  - CAMP-01
  - CAMP-02
  - CAMP-03
  - CAMP-04
  - CAMP-05
  - CAMP-06
user_setup: []

must_haves:
  truths:
    - "User can navigate to Campaigns page and see campaign history list"
    - "User can create a new campaign via compose form (name + template + contact list + param mapping)"
    - "User sees daily quota and estimated cost before confirming send"
    - "User can start a campaign send from the compose form"
    - "Campaign progress updates every 2s while sending (status badge, sent/failed counts update)"
    - "Campaign history table shows status, date, sent/failed counts for each campaign"
    - "Error messages from Zalo API show as human-readable Vietnamese text"
    - "Send confirmation dialog warns before starting send"
  artifacts:
    - path: "src/types/campaigns.ts"
      provides: "TypeScript types: Campaign, CampaignStatus, CampaignComposeInput, ParamMapping, QuotaInfo"
    - path: "src/lib/campaigns.ts"
      provides: "Frontend invoke wrappers: composeCampaign, startSending, getCampaignStatus, getCampaignList, getQuotaInfo"
      exports: ["composeCampaign", "startSending", "getCampaignStatus", "getCampaignList", "getQuotaInfo"]
    - path: "src/pages/Campaigns.tsx"
      provides: "Main Campaigns page with composer (tab) and history (tab), progress tracking"
    - path: "src/components/CampaignComposer.tsx"
      provides: "Campaign compose form: name, template selector, contact list selector, param mapping dropdowns"
    - path: "src/components/CampaignList.tsx"
      provides: "Campaign history table with status badges, date, sent/failed counts"
    - path: "src/components/CampaignSendDialog.tsx"
      provides: "Send confirmation dialog with quota display + progress bar during send"
    - path: "src/App.tsx"
      provides: "Page routing case for 'campaigns'"
      contains: "case \"campaigns\""
    - path: "src/components/Layout.tsx"
      provides: "Campaigns nav item enabled (disabled removed)"
      contains: "page: \"campaigns\""
  key_links:
    - from: "src/pages/Campaigns.tsx"
      to: "src/components/CampaignComposer.tsx"
      via: "Import and render with templates + contact lists + create callback"
    - from: "src/pages/Campaigns.tsx"
      to: "src/components/CampaignList.tsx"
      via: "Import and render campaign list with status/date/counts"
    - from: "src/pages/Campaigns.tsx"
      to: "src/components/CampaignSendDialog.tsx"
      via: "Open dialog on compose completion with quota info + onConfirm callback"
    - from: "src/pages/Campaigns.tsx"
      to: "src/lib/campaigns.ts"
      via: "Import invoke functions for API calls"
    - from: "src/pages/Campaigns.tsx"
      to: "src/lib/templates.ts"
      via: "Import getTemplates and getContactLists for form selectors"
---

<objective>
Create React frontend for campaign compose, sending, and history tracking.

**Purpose:** Build the Campaigns page where users can compose new campaigns (name + template + contact list + parameter mapping), view quota/cost estimates, confirm sends, and track progress in real-time. Also provides campaign history with status badges and results counts.

**Output:** Campaigns page with composer form, campaign history table, send confirmation dialog with progress tracking.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/phases/04-send-engine/04-RESEARCH.md
@.planning/phases/04-send-engine/04-VALIDATION.md

<interfaces>
From src/types/templates.ts (existing template types for form selectors):
```typescript
export interface Template {
  id: number;
  zalo_template_id: string;
  name: string;
  tag?: 'transaction' | 'cskh' | 'promotion';
  params: TemplateParam[];
  preview_url?: string;
  status?: string;
  created_at: string;
}

export interface TemplateParam {
  name: string;
  param_type?: string;
  desc?: string;
  optional?: boolean;
}

export interface ContactListInfo {
  name: string;
  contacts_count: number;
  sample_row: string[];
  headers: string[];
}
```

From src/lib/templates.ts (existing API for form data):
```typescript
export async function getTemplates(tag?: string): Promise<Template[]>;
export async function getContactLists(): Promise<ContactListInfo[]>;
```

From src/pages/Templates.tsx (page pattern with tabs):
```tsx
export default function Templates({ user: _user }: TemplatesProps) {
  const [activeTag, setActiveTag] = useState<string>("all");
  const [loading, setLoading] = useState(true);
  // ... standard pattern
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-3xl font-bold tracking-tight">Campaigns</h1>
      </div>
    </div>
  );
}
```

From src/components/Layout.tsx (existing nav item to enable):
```tsx
{
  label: "Campaigns",
  icon: <Send className="h-5 w-5" />,
  page: "campaigns",
  disabled: true,
  disabledTooltip: "Coming in Phase 4",
},
```

From src/App.tsx (page routing to extend):
```tsx
import Templates from "./pages/Templates";
// Add: import Campaigns from "./pages/Campaigns";

const renderPage = () => {
  switch (currentPage) {
    case "campaigns": return <Campaigns user={user} />;  // ADD
    case "templates": return <Templates user={user} />;
    ...
  }
};
```

Tauri command signatures (from Plan 01):
- `compose_campaign(token, input: CampaignComposeInput) -> Campaign`
- `start_sending(token, campaign_id: number) -> ()`
- `get_campaign_status(token, campaign_id: number) -> Campaign`
- `get_campaign_list(token) -> Campaign[]`
- `get_quota_info(token, template_id: number, contact_count: number) -> QuotaInfo`
</interfaces>
</context>

<tasks>

<task type="auto">
  <name>task 1: create campaign types, API lib, and Campaigns page with compose form</name>
  <files>
    src/types/campaigns.ts,
    src/lib/campaigns.ts,
    src/pages/Campaigns.tsx,
    src/components/CampaignComposer.tsx,
    src/App.tsx,
    src/components/Layout.tsx
  </files>
  <action>
    **Step 1: Create src/types/campaigns.ts**

    ```typescript
    export type CampaignStatus = 'draft' | 'sending' | 'completed' | 'partial' | 'failed';

    export interface Campaign {
      id: number;
      name: string;
      status: CampaignStatus;
      template_id: number | null;
      template_name: string;
      contact_list_name: string;
      total_contacts: number;
      sent_count: number;
      failed_count: number;
      started_at: string | null;
      completed_at: string | null;
      created_at: string;
      updated_at: string;
    }

    export interface CampaignComposeInput {
      name: string;
      template_id: number;
      contact_list_date: string;
      param_mapping: ParamMapping[];
    }

    export interface ParamMapping {
      param_name: string;
      column_name: string;
    }

    export interface QuotaInfo {
      daily_quota: number;
      remaining: number | null;
      estimated_cost: number;
      within_time_window: boolean;
    }
    ```

    **Step 2: Create src/lib/campaigns.ts**

    Follow the pattern from `src/lib/templates.ts`:
    ```typescript
    import { invokeCommand } from "./api";
    import type { Campaign, CampaignComposeInput, QuotaInfo } from "../types/campaigns";

    export async function composeCampaign(input: CampaignComposeInput): Promise<Campaign> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<Campaign>("compose_campaign", { token, input });
    }

    export async function startSending(campaignId: number): Promise<void> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<void>("start_sending", { token, campaign_id: campaignId });
    }

    export async function getCampaignStatus(campaignId: number): Promise<Campaign> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<Campaign>("get_campaign_status", { token, campaign_id: campaignId });
    }

    export async function getCampaignList(): Promise<Campaign[]> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<Campaign[]>("get_campaign_list", { token });
    }

    export async function getQuotaInfo(templateId: number, contactCount: number): Promise<QuotaInfo> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<QuotaInfo>("get_quota_info", { token, template_id: templateId, contact_count: contactCount });
    }
    ```

    **Step 3: Create src/components/CampaignComposer.tsx**

    Compose form component with fields for name, template selection, contact list selection, and param mapping:

    ```tsx
    import { useState, useEffect } from "react";
    import type { Template, ContactListInfo } from "../types/templates";
    import type { CampaignComposeInput, ParamMapping, QuotaInfo } from "../types/campaigns";
    import { getTemplates, getContactLists } from "../lib/templates";
    import { getQuotaInfo } from "../lib/campaigns";
    import { Send, Info, Clock } from "lucide-react";

    interface CampaignComposerProps {
      onCompose: (input: CampaignComposeInput) => void;
      onShowQuota?: (quota: QuotaInfo) => void;
    }

    export function CampaignComposer({ onCompose, onShowQuota }: CampaignComposerProps) {
      const [name, setName] = useState("");
      const [selectedTemplateId, setSelectedTemplateId] = useState<number | null>(null);
      const [selectedTemplate, setSelectedTemplate] = useState<Template | null>(null);
      const [selectedListDate, setSelectedListDate] = useState<string>("");
      const [templates, setTemplates] = useState<Template[]>([]);
      const [contactLists, setContactLists] = useState<ContactListInfo[]>([]);
      const [paramMapping, setParamMapping] = useState<ParamMapping[]>([]);
      const [loading, setLoading] = useState(true);

      useEffect(() => {
        Promise.all([
          getTemplates(),
          getContactLists(),
        ]).then(([tmpls, lists]) => {
          setTemplates(tmpls);
          setContactLists(lists);
          // Initialize param mapping when template selected below
        }).finally(() => setLoading(false));
      }, []);

      // When template changes, initialize param mapping with empty values
      const handleTemplateChange = (templateId: number) => {
        setSelectedTemplateId(templateId);
        const tmpl = templates.find(t => t.id === templateId) || null;
        setSelectedTemplate(tmpl);
        if (tmpl) {
          setParamMapping(
            tmpl.params.map(p => ({ param_name: p.name, column_name: "" }))
          );
        } else {
          setParamMapping([]);
        }
      };

      const handleMappingChange = (paramName: string, columnName: string) => {
        setParamMapping(prev =>
          prev.map(m => m.param_name === paramName ? { ...m, column_name: columnName } : m)
        );
      };

      const activeList = contactLists.find(l => l.name === selectedListDate || `Import ${l.name}` === selectedListDate);

      const allRequiredMapped = selectedTemplate
        ? selectedTemplate.params
            .filter(p => !p.optional)
            .every(p => paramMapping.find(m => m.param_name === p.name)?.column_name)
        : false;

      const canCompose = name.trim() && selectedTemplateId !== null && selectedListDate && allRequiredMapped;

      const handleCompose = () => {
        if (!canCompose || !selectedTemplateId) return;
        const input: CampaignComposeInput = {
          name: name.trim(),
          template_id: selectedTemplateId,
          contact_list_date: selectedListDate,
          param_mapping: paramMapping.filter(m => m.column_name),
        };
        onCompose(input);
      };

      // Get headers from selected contact list
      const availableColumns = activeList?.headers || [];

      if (loading) {
        return <div className="text-center text-muted-foreground py-8">Loading...</div>;
      }

      return (
        <div className="space-y-6 rounded-lg border p-6">
          <h2 className="text-xl font-semibold">New Campaign</h2>

          {/* Campaign Name */}
          <div>
            <label className="text-sm font-medium mb-1.5 block">Campaign Name</label>
            <input
              type="text"
              value={name}
              onChange={e => setName(e.target.value)}
              placeholder="e.g., June 2026 Promotion"
              className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            />
          </div>

          {/* Template Selector */}
          <div>
            <label className="text-sm font-medium mb-1.5 block">ZBS Template</label>
            <select
              value={selectedTemplateId ?? ""}
              onChange={e => handleTemplateChange(Number(e.target.value))}
              className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
            >
              <option value="">Select a template...</option>
              {templates.map(t => (
                <option key={t.id} value={t.id}>
                  {t.name} ({t.tag || "no tag"})
                </option>
              ))}
            </select>
            {templates.length === 0 && (
              <p className="text-xs text-amber-600 mt-1">
                No templates available. Go to Templates page and sync with Zalo API first.
              </p>
            )}
          </div>

          {/* Contact List Selector */}
          <div>
            <label className="text-sm font-medium mb-1.5 block">Contact List</label>
            <select
              value={selectedListDate}
              onChange={e => setSelectedListDate(e.target.value)}
              className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
            >
              <option value="">Select a contact list...</option>
              {contactLists.map(list => (
                <option key={list.name} value={list.name}>
                  {list.name} ({list.contacts_count} contacts)
                </option>
              ))}
            </select>
            {contactLists.length === 0 && (
              <p className="text-xs text-amber-600 mt-1">
                No contacts imported yet. Import contacts from the Contacts page first.
              </p>
            )}
          </div>

          {/* Available Columns (from selected list) */}
          {activeList && (
            <div className="text-xs text-muted-foreground">
              Available columns: <span className="font-medium">{activeList.headers.join(", ")}</span>
            </div>
          )}

          {/* Parameter Mapping (shown when template + contact list selected) */}
          {selectedTemplate && activeList && selectedTemplate.params.length > 0 && (
            <div>
              <label className="text-sm font-medium mb-2 block">Parameter Mapping</label>
              <div className="space-y-2">
                {selectedTemplate.params.map(param => {
                  const currentMapping = paramMapping.find(m => m.param_name === param.name);
                  const isMapped = currentMapping?.column_name ? true : false;
                  return (
                    <div key={param.name} className="flex items-center gap-3 p-2 rounded-md border bg-muted/30">
                      <div className="flex-1 min-w-0">
                        <div className="text-sm font-medium">{param.name}</div>
                        <div className="flex gap-2 items-center">
                          {param.desc && <span className="text-xs text-muted-foreground">{param.desc}</span>}
                          {!param.optional && (
                            <span className="text-[10px] bg-red-50 text-red-600 px-1.5 py-0.5 rounded">Required</span>
                          )}
                        </div>
                      </div>
                      <select
                        value={currentMapping?.column_name || ""}
                        onChange={e => handleMappingChange(param.name, e.target.value)}
                        className={`rounded-md border px-2 py-1.5 text-sm ${isMapped ? "border-green-300 bg-green-50" : ""}`}
                      >
                        <option value="">-- select column --</option>
                        {availableColumns.map(col => (
                          <option key={col} value={col}>{col}</option>
                        ))}
                      </select>
                    </div>
                  );
                })}
              </div>
              <p className="text-xs text-muted-foreground mt-2">
                {paramMapping.filter(m => m.column_name).length} / {selectedTemplate.params.length} parameters mapped
                {paramMapping.filter(m => m.column_name).length === selectedTemplate.params.length && " ✓"}
              </p>
            </div>
          )}

          {selectedTemplate && selectedTemplate.params.length === 0 && (
            <div className="text-sm text-muted-foreground bg-muted/30 rounded-md p-3">
              This template has no parameters. No mapping needed.
            </div>
          )}

          {/* Empty states */}
          {selectedTemplate && !activeList && selectedListDate && (
            <p className="text-sm text-amber-600">Selected list not found. Please re-select.</p>
          )}

          {/* Compose button */}
          <div className="flex items-center justify-between pt-2 border-t">
            <div className="text-xs text-muted-foreground">
              {!name.trim() && "Enter a campaign name"}
              {name.trim() && !selectedTemplateId && "Select a template"}
              {name.trim() && selectedTemplateId && !selectedListDate && "Select a contact list"}
              {name.trim() && selectedTemplateId && selectedListDate && !allRequiredMapped && "Map all required parameters"}
            </div>
            <button
              onClick={handleCompose}
              disabled={!canCompose}
              className="inline-flex items-center gap-2 rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors disabled:opacity-50"
            >
              <Send className="h-4 w-4" />
              Review &amp; Send
            </button>
          </div>
        </div>
      );
    }
    ```

    **Step 4: Create src/pages/Campaigns.tsx**

    Main Campaigns page with tabs for "Compose" and "History", integrating all campaign components:

    ```tsx
    import { useState, useEffect, useCallback } from "react";
    import type { UserInfo } from "../types/auth";
    import type { Campaign, CampaignComposeInput, QuotaInfo } from "../types/campaigns";
    import { composeCampaign, getCampaignList } from "../lib/campaigns";
    import { CampaignComposer } from "../components/CampaignComposer";
    import { CampaignList } from "../components/CampaignList";
    import { CampaignSendDialog } from "../components/CampaignSendDialog";
    import { Send, History, Loader2 } from "lucide-react";

    interface CampaignsProps { user: UserInfo; }

    type Tab = "compose" | "history";

    export default function Campaigns({ user: _user }: CampaignsProps) {
      const [activeTab, setActiveTab] = useState<Tab>("compose");
      const [campaigns, setCampaigns] = useState<Campaign[]>([]);
      const [loading, setLoading] = useState(true);

      // Send dialog state
      const [showSendDialog, setShowSendDialog] = useState(false);
      const [pendingInput, setPendingInput] = useState<CampaignComposeInput | null>(null);
      const [pendingCampaign, setPendingCampaign] = useState<Campaign | null>(null);
      const [sending, setSending] = useState(false);
      const [sendingCampaignId, setSendingCampaignId] = useState<number | null>(null);

      const loadCampaigns = useCallback(async () => {
        try {
          const list = await getCampaignList();
          setCampaigns(list);
        } catch (e) {
          console.error("Failed to load campaigns", e);
        }
      }, []);

      useEffect(() => {
        loadCampaigns().finally(() => setLoading(false));
      }, [loadCampaigns]);

      // Poll campaign status while sending
      useEffect(() => {
        if (!sending || !sendingCampaignId) return;

        const interval = setInterval(async () => {
          try {
            const { getCampaignStatus } = await import("../lib/campaigns");
            const updated = await getCampaignStatus(sendingCampaignId);
            setPendingCampaign(updated);

            // Check if campaign is no longer 'sending'
            if (updated.status !== "sending") {
              setSending(false);
              setSendingCampaignId(null);
              // Refresh list to show updated statuses
              loadCampaigns();
            }
          } catch (e) {
            console.error("Poll failed", e);
          }
        }, 2000);

        return () => clearInterval(interval);
      }, [sending, sendingCampaignId, loadCampaigns]);

      const handleCompose = async (input: CampaignComposeInput) => {
        try {
          const campaign = await composeCampaign(input);
          setPendingInput(input);
          setPendingCampaign(campaign);
          setShowSendDialog(true);
        } catch (e) {
          console.error("Compose failed", e);
          // Show error — could be template missing, no contacts, etc.
          alert(String(e));
        }
      };

      const handleConfirmSend = async () => {
        if (!pendingCampaign) return;
        setSending(true);
        setShowSendDialog(false);
        try {
          const { startSending } = await import("../lib/campaigns");
          await startSending(pendingCampaign.id);
          setSendingCampaignId(pendingCampaign.id);
          // Polling is handled by the useEffect above
        } catch (e) {
          setSending(false);
          alert(String(e));
        }
      };

      const handleCancelSend = () => {
        setShowSendDialog(false);
        setPendingInput(null);
        setPendingCampaign(null);
      };

      const refreshList = () => {
        loadCampaigns();
      };

      return (
        <div className="space-y-6">
          {/* Header */}
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-3xl font-bold tracking-tight">Campaigns</h1>
              <p className="text-muted-foreground">
                Compose and send ZBS template messages to your contact lists
              </p>
            </div>
            {sending && pendingCampaign && (
              <div className="flex items-center gap-2 text-sm text-blue-600 bg-blue-50 px-3 py-1.5 rounded-md">
                <Loader2 className="h-4 w-4 animate-spin" />
                Sending: {pendingCampaign.sent_count + pendingCampaign.failed_count} / {pendingCampaign.total_contacts}
              </div>
            )}
          </div>

          {/* Tab bar */}
          <div className="flex border-b">
            <button
              onClick={() => setActiveTab("compose")}
              className={`flex items-center gap-2 px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
                activeTab === "compose"
                  ? "border-primary text-primary"
                  : "border-transparent text-muted-foreground hover:text-foreground"
              }`}
            >
              <Send className="h-4 w-4" />
              Compose
            </button>
            <button
              onClick={() => { setActiveTab("history"); refreshList(); }}
              className={`flex items-center gap-2 px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
                activeTab === "history"
                  ? "border-primary text-primary"
                  : "border-transparent text-muted-foreground hover:text-foreground"
              }`}
            >
              <History className="h-4 w-4" />
              History
            </button>
          </div>

          {/* Tab content */}
          {activeTab === "compose" ? (
            <CampaignComposer onCompose={handleCompose} />
          ) : (
            loading ? (
              <div className="text-center text-muted-foreground py-12">Loading campaigns...</div>
            ) : (
              <CampaignList campaigns={campaigns} onRefresh={refreshList} />
            )
          )}

          {/* Send confirmation dialog */}
          {showSendDialog && pendingCampaign && pendingInput && (
            <CampaignSendDialog
              campaign={pendingCampaign}
              input={pendingInput}
              onConfirm={handleConfirmSend}
              onCancel={handleCancelSend}
            />
          )}

          {/* Sending progress inline */}
          {sending && pendingCampaign && sendingCampaignId && (
            <div className="rounded-lg border border-blue-200 bg-blue-50 p-4 space-y-2">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <Loader2 className="h-4 w-4 animate-spin text-blue-600" />
                  <span className="font-medium text-blue-800">{pendingCampaign.name}</span>
                </div>
                <span className="text-sm text-blue-600">
                  {pendingCampaign.sent_count} sent / {pendingCampaign.failed_count} failed
                </span>
              </div>
              {/* Progress bar */}
              <div className="h-2 rounded-full bg-blue-200 overflow-hidden">
                <div
                  className="h-full rounded-full bg-blue-600 transition-all duration-500"
                  style={{
                    width: pendingCampaign.total_contacts > 0
                      ? `${((pendingCampaign.sent_count + pendingCampaign.failed_count) / pendingCampaign.total_contacts) * 100}%`
                      : "0%",
                  }}
                />
              </div>
              <div className="text-xs text-blue-600">
                {pendingCampaign.sent_count + pendingCampaign.failed_count} of {pendingCampaign.total_contacts} processed
                — status updates every 2s
              </div>
            </div>
          )}
        </div>
      );
    }
    ```

    **Step 5: Wire into routing**

    **src/App.tsx:**
    - Add `import Campaigns from "./pages/Campaigns";` (after Templates import)
    - Add `case "campaigns": return <Campaigns user={user} />;` in `renderPage()` switch (before the default case)

    **src/components/Layout.tsx:**
    - Remove `disabled: true` and `disabledTooltip: "Coming in Phase 4"` from the Campaigns nav item
    - The nav item already has `page: "campaigns"` which matches the Page type union
  </action>
  <verify>
    <automated>npx tsc --noEmit 2>&1 | findstr /v "TS" | findstr "error"</automated>
  </verify>
  <done>
    `npx tsc --noEmit` passes with no errors. Campaigns page renders with Compose tab showing form and History tab showing empty state. Navigation switches between Compose/History. Campaigns nav item is enabled in sidebar.
  </done>
</task>

<task type="auto">
  <name>task 2: create CampaignList and CampaignSendDialog components</name>
  <files>
    src/components/CampaignList.tsx,
    src/components/CampaignSendDialog.tsx
  </files>
  <action>
    **Step 1: Create src/components/CampaignList.tsx**

    Campaign history table with status badges, dates, and send/fail counts:

    ```tsx
    import { useState } from "react";
    import type { Campaign, CampaignStatus } from "../types/campaigns";
    import { RefreshCw, Send, CheckCircle, AlertTriangle, XCircle, Clock } from "lucide-react";

    interface CampaignListProps {
      campaigns: Campaign[];
      onRefresh: () => void;
    }

    // Status badge config
    const statusConfig: Record<CampaignStatus, { label: string; color: string; icon: typeof Clock }> = {
      draft: { label: "Draft", color: "bg-gray-100 text-gray-700 border-gray-200", icon: Clock },
      sending: { label: "Sending", color: "bg-blue-100 text-blue-700 border-blue-200", icon: Send },
      completed: { label: "Completed", color: "bg-green-100 text-green-700 border-green-200", icon: CheckCircle },
      partial: { label: "Partial", color: "bg-amber-100 text-amber-700 border-amber-200", icon: AlertTriangle },
      failed: { label: "Failed", color: "bg-red-100 text-red-700 border-red-200", icon: XCircle },
    };

    function StatusBadge({ status }: { status: CampaignStatus }) {
      const config = statusConfig[status] || statusConfig.failed;
      const Icon = config.icon;
      return (
        <span className={`inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium border ${config.color}`}>
          <Icon className="h-3 w-3" />
          {config.label}
        </span>
      );
    }

    function formatDate(dateStr: string | null): string {
      if (!dateStr) return "-";
      try {
        return new Date(dateStr).toLocaleDateString("vi-VN", {
          year: "numeric", month: "2-digit", day: "2-digit",
          hour: "2-digit", minute: "2-digit",
        });
      } catch {
        return dateStr;
      }
    }

    export function CampaignList({ campaigns, onRefresh }: CampaignListProps) {
      const [sortField, setSortField] = useState<"created_at" | "name" | "status">("created_at");
      const [sortDir, setSortDir] = useState<"asc" | "desc">("desc");

      const handleSort = (field: "created_at" | "name" | "status") => {
        if (sortField === field) {
          setSortDir(prev => prev === "asc" ? "desc" : "asc");
        } else {
          setSortField(field);
          setSortDir("desc");
        }
      };

      const sorted = [...campaigns].sort((a, b) => {
        let cmp = 0;
        if (sortField === "created_at") {
          cmp = (a.created_at || "").localeCompare(b.created_at || "");
        } else if (sortField === "name") {
          cmp = a.name.localeCompare(b.name);
        } else if (sortField === "status") {
          cmp = a.status.localeCompare(b.status);
        }
        return sortDir === "asc" ? cmp : -cmp;
      });

      const SortHeader = ({ field, children }: { field: "created_at" | "name" | "status"; children: React.ReactNode }) => (
        <th
          className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider cursor-pointer hover:text-foreground"
          onClick={() => handleSort(field)}
        >
          {children}
          {sortField === field && (
            <span className="ml-1">{sortDir === "asc" ? "▲" : "▼"}</span>
          )}
        </th>
      );

      if (campaigns.length === 0) {
        return (
          <div className="text-center py-12 border rounded-lg">
            <Send className="h-12 w-12 mx-auto mb-3 text-muted-foreground opacity-50" />
            <h3 className="text-lg font-medium text-muted-foreground mb-1">No campaigns yet</h3>
            <p className="text-sm text-muted-foreground mb-4">
              Create your first campaign using the Compose tab above.
            </p>
          </div>
        );
      }

      return (
        <div className="space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="text-lg font-semibold">Campaign History</h2>
            <button
              onClick={onRefresh}
              className="inline-flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              Refresh
            </button>
          </div>

          <div className="overflow-hidden rounded-lg border">
            <table className="w-full text-sm">
              <thead className="bg-muted/50">
                <tr>
                  <SortHeader field="name">Name</SortHeader>
                  <SortHeader field="status">Status</SortHeader>
                  <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider">
                    Contacts
                  </th>
                  <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider">
                    Sent / Failed
                  </th>
                  <SortHeader field="created_at">Created</th>
                  <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider">
                    Completed
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y">
                {sorted.map(campaign => (
                  <tr key={campaign.id} className="hover:bg-muted/30 transition-colors">
                    <td className="px-4 py-3">
                      <div className="font-medium">{campaign.name}</div>
                      <div className="text-xs text-muted-foreground">{campaign.template_name}</div>
                    </td>
                    <td className="px-4 py-3">
                      <StatusBadge status={campaign.status} />
                    </td>
                    <td className="px-4 py-3 text-muted-foreground">
                      {campaign.total_contacts}
                    </td>
                    <td className="px-4 py-3">
                      <div className="flex items-center gap-3">
                        <span className="text-green-600 font-medium">{campaign.sent_count}</span>
                        <span className="text-muted-foreground">/</span>
                        <span className="text-red-600 font-medium">{campaign.failed_count}</span>
                      </div>
                    </td>
                    <td className="px-4 py-3 text-muted-foreground text-xs">
                      {formatDate(campaign.created_at)}
                    </td>
                    <td className="px-4 py-3 text-muted-foreground text-xs">
                      {formatDate(campaign.completed_at)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="text-xs text-muted-foreground">
            {campaigns.length} campaign{campaigns.length !== 1 ? "s" : ""} total
            &nbsp;·&nbsp; Click column headers to sort
          </div>
        </div>
      );
    }
    ```

    **Step 2: Create src/components/CampaignSendDialog.tsx**

    Modal dialog showing quota/cost estimate before confirming send, then transitions to progress view:

    ```tsx
    import { useState, useEffect } from "react";
    import type { Campaign, CampaignComposeInput, QuotaInfo } from "../types/campaigns";
    import { getQuotaInfo } from "../lib/campaigns";
    import { Send, X, Loader2, AlertTriangle, Clock, BarChart3 } from "lucide-react";

    interface CampaignSendDialogProps {
      campaign: Campaign;
      input: CampaignComposeInput;
      onConfirm: () => void;
      onCancel: () => void;
    }

    export function CampaignSendDialog({ campaign, input, onConfirm, onCancel }: CampaignSendDialogProps) {
      const [quotaInfo, setQuotaInfo] = useState<QuotaInfo | null>(null);
      const [loadingQuota, setLoadingQuota] = useState(true);
      const [confirming, setConfirming] = useState(false);

      useEffect(() => {
        getQuotaInfo(input.template_id, campaign.total_contacts)
          .then(info => {
            setQuotaInfo(info);
          })
          .catch(e => {
            console.error("Failed to load quota info", e);
          })
          .finally(() => setLoadingQuota(false));
      }, [input.template_id, campaign.total_contacts]);

      const handleConfirm = () => {
        setConfirming(true);
        onConfirm();
      };

      // Close dialog on backdrop click
      const handleBackdropClick = (e: React.MouseEvent) => {
        if (e.target === e.currentTarget && !confirming) {
          onCancel();
        }
      };

      return (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
          onClick={handleBackdropClick}
        >
          <div className="w-full max-w-lg rounded-xl border bg-white shadow-2xl p-6 space-y-5">
            {/* Header */}
            <div className="flex items-center justify-between">
              <h2 className="text-xl font-semibold">Send Campaign</h2>
              {!confirming && (
                <button onClick={onCancel} className="p-1 hover:bg-muted rounded-md">
                  <X className="h-5 w-5 text-muted-foreground" />
                </button>
              )}
            </div>

            {/* Campaign summary */}
            <div className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-muted-foreground">Campaign</span>
                <span className="font-medium">{campaign.name}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Template</span>
                <span>{campaign.template_name}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Contact list</span>
                <span>{input.contact_list_date}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Recipients</span>
                <span className="font-medium">{campaign.total_contacts}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Mapped params</span>
                <span>{input.param_mapping.length} of {campaign.total_contacts > 0 ? "all" : "0"}</span>
              </div>
            </div>

            {/* Quota info section */}
            <div className="rounded-lg border p-4 space-y-3">
              <div className="flex items-center gap-2 font-medium">
                <BarChart3 className="h-4 w-4 text-muted-foreground" />
                Quota &amp; Cost Estimate
              </div>

              {loadingQuota ? (
                <div className="flex items-center gap-2 text-sm text-muted-foreground">
                  <Loader2 className="h-3 w-3 animate-spin" />
                  Loading quota info...
                </div>
              ) : quotaInfo ? (
                <div className="space-y-2 text-sm">
                  <div className="flex justify-between">
                    <span className="text-muted-foreground">Daily quota</span>
                    <span>{quotaInfo.daily_quota.toLocaleString()} messages</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-muted-foreground">Estimated cost</span>
                    <span className="font-medium">{quotaInfo.estimated_cost.toLocaleString()} messages</span>
                  </div>
                  {quotaInfo.remaining !== null && (
                    <div className="flex justify-between">
                      <span className="text-muted-foreground">Remaining today</span>
                      <span className={quotaInfo.remaining < quotaInfo.estimated_cost ? "text-amber-600 font-medium" : "text-green-600"}>
                        {quotaInfo.remaining.toLocaleString()}
                      </span>
                    </div>
                  )}

                  {/* Time window indicator */}
                  <div className={`flex items-center gap-1.5 pt-2 border-t text-xs ${
                    quotaInfo.within_time_window ? "text-green-600" : "text-amber-600"
                  }`}>
                    <Clock className="h-3 w-3" />
                    {quotaInfo.within_time_window
                      ? "Within allowed send time (06:00-22:00 UTC+7) ✓"
                      : "Outside allowed send time (06:00-22:00 UTC+7). Sending may fail."
                    }
                  </div>
                </div>
              ) : (
                <p className="text-sm text-amber-600">Could not load quota info. Sending may still proceed.</p>
              )}
            </div>

            {/* Time window warning */}
            {quotaInfo && !quotaInfo.within_time_window && (
              <div className="flex items-start gap-2 rounded-lg border border-amber-200 bg-amber-50 p-3 text-sm text-amber-800">
                <AlertTriangle className="h-4 w-4 mt-0.5 shrink-0" />
                <div>
                  <strong>Time window warning:</strong> Zalo only allows sending template messages between
                  06:00-22:00 (UTC+7). Campaigns started outside this window will fail.
                </div>
              </div>
            )}

            {/* Daily quota warning */}
            {quotaInfo && quotaInfo.remaining !== null && quotaInfo.remaining < quotaInfo.estimated_cost && (
              <div className="flex items-start gap-2 rounded-lg border border-red-200 bg-red-50 p-3 text-sm text-red-800">
                <AlertTriangle className="h-4 w-4 mt-0.5 shrink-0" />
                <div>
                  <strong>Daily quota warning:</strong> Estimated cost ({quotaInfo.estimated_cost}) exceeds
                  remaining quota ({quotaInfo.remaining}). Some messages may not be sent.
                </div>
              </div>
            )}

            {/* Actions */}
            <div className="flex items-center justify-end gap-3 pt-2">
              <button
                onClick={onCancel}
                disabled={confirming}
                className="rounded-md border border-input bg-background px-4 py-2 text-sm font-medium hover:bg-accent transition-colors disabled:opacity-50"
              >
                Cancel
              </button>
              <button
                onClick={handleConfirm}
                disabled={confirming || (quotaInfo && !quotaInfo.within_time_window)}
                className="inline-flex items-center gap-2 rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors disabled:opacity-50"
              >
                {confirming ? (
                  <>
                    <Loader2 className="h-4 w-4 animate-spin" />
                    Starting...
                  </>
                ) : (
                  <>
                    <Send className="h-4 w-4" />
                    Send Now
                  </>
                )}
              </button>
            </div>
          </div>
        </div>
      );
    }
    ```

    The dialog uses a modal overlay pattern (fixed position, centered card, backdrop click to cancel when not confirming).
  </action>
  <verify>
    <automated>npx tsc --noEmit 2>&1</automated>
  </verify>
  <done>
    `npx tsc --noEmit` passes with no errors. CampaignList renders table with status badges, sortable columns, and empty state. CampaignSendDialog renders modal with quota info, time window check, and confirm/cancel actions.
  </done>
</task>

</tasks>

<verification>
1. `npx tsc --noEmit` passes with no errors
2. All TypeScript imports are clean (no unused variables, no implicit any)
3. Campaigns page navigates correctly from sidebar
4. Compose tab shows form with template selector, contact list selector, param mapping
5. History tab shows campaign table with status badges, dates, sent/failed counts
6. Send confirmation dialog shows quota/cost estimate before confirming
7. Time window warning appears if outside 06:00-22:00 UTC+7
8. After confirming send, progress bar updates every 2s while campaign is sending
9. Campaign status transitions correctly: draft → sending → completed/partial/failed
10. Empty states handled: no templates, no contacts, no campaigns
</verification>

<success_criteria>
- TypeScript compiles cleanly
- Campaigns page fully functional: compose form, campaign history, send confirmation
- Campaign nav item enabled in sidebar
- Send progress tracked via 2s polling with progress bar
- Quota info and time window check displayed before send
- Error messages available for Zalo API errors (displayed via alert on failure)
- Empty and loading states handled gracefully
</success_criteria>

<output>
After completion, create `.planning/phases/04-send-engine/04-send-engine-02-SUMMARY.md`
</output>

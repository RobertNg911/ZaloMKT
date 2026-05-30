import { useState, useEffect } from "react";
import type { Template, ContactListInfo } from "../types/templates";
import type { CampaignComposeInput, ParamMapping } from "../types/campaigns";
import { getTemplates, getContactLists } from "../lib/templates";
import { Send } from "lucide-react";

interface CampaignComposerProps {
  onCompose: (input: CampaignComposeInput) => void;
}

export function CampaignComposer({ onCompose }: CampaignComposerProps) {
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

  const activeList = contactLists.find(l => l.name === selectedListDate);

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
      scheduled_at: null,
      timezone: null,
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
            {paramMapping.filter(m => m.column_name).length === selectedTemplate.params.length && " \u2713"}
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

import { useState, useEffect } from "react";
import type { Template, ContactListInfo } from "../types/templates";
import type { CampaignComposeInput, ParamMapping, DraftSaveInput } from "../types/campaigns";
import { getTemplates, getContactLists } from "../lib/templates";
import { Send, Save, Clock } from "lucide-react";

interface CampaignComposerProps {
  onCompose: (input: CampaignComposeInput) => void;
  onSaveDraft?: (input: DraftSaveInput) => void;
  initialData?: DraftSaveInput | null;
}

const timezoneOptions = [
  { value: "Asia/Ho_Chi_Minh", label: "Asia/Ho_Chi_Minh (UTC+7)" },
  { value: "Asia/Bangkok", label: "Asia/Bangkok (UTC+7)" },
  { value: "Asia/Singapore", label: "Asia/Singapore (UTC+8)" },
  { value: "Asia/Tokyo", label: "Asia/Tokyo (UTC+9)" },
  { value: "Asia/Seoul", label: "Asia/Seoul (UTC+9)" },
  { value: "UTC", label: "UTC (UTC+0)" },
];

export function CampaignComposer({ onCompose, onSaveDraft, initialData }: CampaignComposerProps) {
  const [name, setName] = useState("");
  const [selectedTemplateId, setSelectedTemplateId] = useState<number | null>(null);
  const [selectedTemplate, setSelectedTemplate] = useState<Template | null>(null);
  const [selectedListDate, setSelectedListDate] = useState<string>("");
  const [templates, setTemplates] = useState<Template[]>([]);
  const [contactLists, setContactLists] = useState<ContactListInfo[]>([]);
  const [paramMapping, setParamMapping] = useState<ParamMapping[]>([]);
  const [loading, setLoading] = useState(true);

  // Scheduling state
  const [sendMode, setSendMode] = useState<"now" | "schedule">("now");
  const [selectedDate, setSelectedDate] = useState("");
  const [selectedTime, setSelectedTime] = useState("08:00");
  const [selectedTimezone, setSelectedTimezone] = useState("Asia/Ho_Chi_Minh");

  // Draft state
  const [draftSaved, setDraftSaved] = useState(false);
  const [isDraftResume, setIsDraftResume] = useState(false);

  useEffect(() => {
    Promise.all([
      getTemplates(),
      getContactLists(),
    ]).then(([tmpls, lists]) => {
      setTemplates(tmpls);
      setContactLists(lists);
    }).finally(() => setLoading(false));
  }, []);

  // Apply initial data for draft resume
  useEffect(() => {
    if (initialData) {
      setName(initialData.name || "");
      if (initialData.template_id) {
        setSelectedTemplateId(initialData.template_id);
        const tmpl = templates.find(t => t.id === initialData.template_id) || null;
        setSelectedTemplate(tmpl);
        if (tmpl && initialData.param_mapping) {
          setParamMapping(initialData.param_mapping);
        } else if (tmpl) {
          setParamMapping(
            tmpl.params.map(p => ({ param_name: p.name, column_name: "" }))
          );
        }
      }
      if (initialData.contact_list_date) {
        setSelectedListDate(initialData.contact_list_date);
      }
      if (initialData.scheduled_at) {
        setSendMode("schedule");
        try {
          const dt = new Date(initialData.scheduled_at);
          setSelectedDate(dt.toISOString().split("T")[0]);
          setSelectedTime(dt.toTimeString().split(":").slice(0, 2).join(":"));
        } catch {
          // ignore parse errors
        }
      }
      if (initialData.timezone) {
        setSelectedTimezone(initialData.timezone);
      }
      setIsDraftResume(true);
    }
  }, [initialData, templates]);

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

  // Scheduling validation
  const now = new Date();
  const scheduledDateTime = sendMode === "schedule" && selectedDate && selectedTime
    ? new Date(`${selectedDate}T${selectedTime}:00`)
    : null;
  const isPastSchedule = scheduledDateTime !== null && scheduledDateTime <= now;
  const scheduleWarning = scheduledDateTime && !isPastSchedule
    ? (scheduledDateTime.getHours() < 6 || scheduledDateTime.getHours() >= 22
      ? "Scheduled time is outside send window (06:00-22:00 UTC+7)"
      : null)
    : null;

  const canCompose = name.trim() && selectedTemplateId !== null && selectedListDate && allRequiredMapped
    && (sendMode === "now" || (!isPastSchedule && scheduledDateTime !== null));

  const handleCompose = () => {
    if (!canCompose || !selectedTemplateId) return;
    const scheduledAt = sendMode === "schedule" && selectedDate && selectedTime
      ? `${selectedDate}T${selectedTime}:00`
      : null;
    const input: CampaignComposeInput = {
      name: name.trim(),
      template_id: selectedTemplateId,
      contact_list_date: selectedListDate,
      param_mapping: paramMapping.filter(m => m.column_name),
      scheduled_at: scheduledAt,
      timezone: sendMode === "schedule" ? selectedTimezone : null,
    };
    onCompose(input);
  };

  const handleSaveDraft = () => {
    if (!onSaveDraft) return;
    const draftInput: DraftSaveInput = {
      name: name.trim() || null,
      template_id: selectedTemplateId,
      contact_list_date: selectedListDate || null,
      param_mapping: paramMapping.filter(m => m.column_name).length > 0 ? paramMapping.filter(m => m.column_name) : null,
      scheduled_at: sendMode === "schedule" && selectedDate && selectedTime
        ? `${selectedDate}T${selectedTime}:00`
        : null,
      timezone: sendMode === "schedule" ? selectedTimezone : null,
    };
    onSaveDraft(draftInput);
    setDraftSaved(true);
    setTimeout(() => setDraftSaved(false), 3000);
  };

  // Get headers from selected contact list
  const availableColumns = activeList?.headers || [];

  if (loading) {
    return <div className="text-center text-muted-foreground py-8">Loading...</div>;
  }

  return (
    <div className="space-y-6 rounded-lg border p-6">
      <h2 className="text-xl font-semibold">
        {isDraftResume ? `Resuming draft: ${initialData?.name || ""}` : "New Campaign"}
      </h2>

      {isDraftResume && (
        <div className="rounded-md bg-blue-50 border border-blue-200 p-3 text-sm text-blue-700">
          Resuming draft: {initialData?.name || "Unnamed campaign"}. All saved fields have been restored.
        </div>
      )}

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

      {/* Send mode toggle */}
      <div>
        <label className="text-sm font-medium mb-1.5 block">Send Mode</label>
        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => setSendMode("now")}
            className={`flex items-center gap-2 px-4 py-2 text-sm font-medium rounded-md border transition-colors ${
              sendMode === "now"
                ? "bg-primary text-primary-foreground border-primary"
                : "bg-background text-muted-foreground border-input hover:bg-accent"
            }`}
          >
            <Send className="h-4 w-4" />
            Send Now
          </button>
          <button
            type="button"
            onClick={() => setSendMode("schedule")}
            className={`flex items-center gap-2 px-4 py-2 text-sm font-medium rounded-md border transition-colors ${
              sendMode === "schedule"
                ? "bg-primary text-primary-foreground border-primary"
                : "bg-background text-muted-foreground border-input hover:bg-accent"
            }`}
          >
            <Clock className="h-4 w-4" />
            Schedule for Later
          </button>
        </div>
      </div>

      {/* Scheduling fields */}
      {sendMode === "schedule" && (
        <div className="grid grid-cols-3 gap-4">
          <div>
            <label className="text-sm font-medium mb-1.5 block">Date</label>
            <input
              type="date"
              value={selectedDate}
              onChange={e => setSelectedDate(e.target.value)}
              className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
            />
          </div>
          <div>
            <label className="text-sm font-medium mb-1.5 block">Time</label>
            <input
              type="time"
              value={selectedTime}
              onChange={e => setSelectedTime(e.target.value)}
              className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
            />
          </div>
          <div>
            <label className="text-sm font-medium mb-1.5 block">Timezone</label>
            <select
              value={selectedTimezone}
              onChange={e => setSelectedTimezone(e.target.value)}
              className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
            >
              {timezoneOptions.map(tz => (
                <option key={tz.value} value={tz.value}>{tz.label}</option>
              ))}
            </select>
          </div>
          {/* Validation messages */}
          {isPastSchedule && (
            <div className="col-span-3 text-xs text-red-600">
              Scheduled time must be in the future
            </div>
          )}
          {scheduleWarning && (
            <div className="col-span-3 text-xs text-amber-600">
              {scheduleWarning}
            </div>
          )}
        </div>
      )}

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
          {name.trim() && selectedTemplateId && selectedListDate && allRequiredMapped && sendMode === "schedule" && !selectedDate && "Select a date"}
          {name.trim() && selectedTemplateId && selectedListDate && allRequiredMapped && sendMode === "schedule" && !selectedTime && "Select a time"}
        </div>
        <div className="flex items-center gap-2">
          {onSaveDraft && (
            <div className="relative">
              <button
                onClick={handleSaveDraft}
                className="inline-flex items-center gap-2 rounded-md border border-input bg-background px-4 py-2 text-sm font-medium hover:bg-accent transition-colors"
              >
                <Save className="h-4 w-4" />
                Save as Draft
              </button>
              {draftSaved && (
                <span className="absolute -top-8 right-0 text-xs text-green-600 bg-green-50 border border-green-200 px-2 py-1 rounded whitespace-nowrap">
                  Draft saved!
                </span>
              )}
            </div>
          )}
          <button
            onClick={handleCompose}
            disabled={!canCompose}
            className="inline-flex items-center gap-2 rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors disabled:opacity-50"
          >
            <Send className="h-4 w-4" />
            {sendMode === "schedule" ? "Review &amp; Schedule" : "Review &amp; Send"}
          </button>
        </div>
      </div>
    </div>
  );
}

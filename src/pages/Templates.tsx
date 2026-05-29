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

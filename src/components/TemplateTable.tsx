import { useState, useMemo, Fragment } from "react";
import type { Template, TemplateParam } from "../types/templates";
import { ChevronDown, ChevronRight, FileText } from "lucide-react";

interface TemplateTableProps {
  templates: Template[];
  selectedTemplateId: number | null;
  onSelectTemplate: (t: Template) => void;
}

const tagColors: Record<string, string> = {
  transaction: "bg-blue-100 text-blue-700",
  cskh: "bg-green-100 text-green-700",
  promotion: "bg-orange-100 text-orange-700",
};

export function TemplateTable({ templates, selectedTemplateId, onSelectTemplate }: TemplateTableProps) {
  const [expandedId, setExpandedId] = useState<number | null>(null);
  const [sortAsc, setSortAsc] = useState(true);

  const sorted = useMemo(() => {
    return [...templates].sort((a, b) =>
      sortAsc ? a.name.localeCompare(b.name) : b.name.localeCompare(a.name)
    );
  }, [templates, sortAsc]);

  const toggleExpand = (id: number) => {
    setExpandedId(expandedId === id ? null : id);
  };

  if (templates.length === 0) {
    return (
      <div className="rounded-lg border border-dashed p-12 text-center">
        <FileText className="h-12 w-12 mx-auto mb-2 text-muted-foreground/50" />
        <p className="text-muted-foreground">
          No templates found. Sync with Zalo API to get started.
        </p>
      </div>
    );
  }

  return (
    <div className="rounded-lg border overflow-hidden">
      <table className="w-full text-sm">
        <thead>
          <tr className="bg-muted/50 border-b">
            <th className="w-8 px-3 py-2"></th>
            <th
              className="text-left px-3 py-2 font-medium text-muted-foreground cursor-pointer hover:text-foreground"
              onClick={() => setSortAsc(!sortAsc)}
            >
              Name {sortAsc ? "↑" : "↓"}
            </th>
            <th className="text-left px-3 py-2 font-medium text-muted-foreground">Tag</th>
            <th className="text-left px-3 py-2 font-medium text-muted-foreground">Status</th>
            <th className="text-right px-3 py-2 font-medium text-muted-foreground">Params</th>
          </tr>
        </thead>
        <tbody className="divide-y">
          {sorted.map((template) => (
            <Fragment key={template.id}>
              <tr
                className={`hover:bg-accent/50 cursor-pointer transition-colors ${
                  selectedTemplateId === template.id ? "bg-primary/5" : ""
                }`}
                onClick={() => toggleExpand(template.id)}
              >
                <td className="px-3 py-3">
                  {expandedId === template.id ? (
                    <ChevronDown className="h-4 w-4 text-muted-foreground" />
                  ) : (
                    <ChevronRight className="h-4 w-4 text-muted-foreground" />
                  )}
                </td>
                <td className="px-3 py-3 font-medium">{template.name}</td>
                <td className="px-3 py-3">
                  {template.tag && (
                    <span className={`inline-block text-xs px-2 py-0.5 rounded-full font-medium ${tagColors[template.tag] ?? "bg-gray-100 text-gray-700"}`}>
                      {template.tag}
                    </span>
                  )}
                </td>
                <td className="px-3 py-3 text-muted-foreground">
                  {template.status ?? "—"}
                </td>
                <td className="px-3 py-3 text-right text-muted-foreground">
                  {template.params.length}
                </td>
              </tr>
              {expandedId === template.id && (
                <tr>
                  <td colSpan={5} className="px-6 py-4 bg-muted/20">
                    <div className="space-y-4">
                      {/* Metadata */}
                      <div className="grid grid-cols-3 gap-4 text-sm">
                        <div>
                          <span className="text-muted-foreground text-xs">Type</span>
                          <p>{template.template_type ?? "—"}</p>
                        </div>
                        <div>
                          <span className="text-muted-foreground text-xs">Preview URL</span>
                          <p className="truncate">{template.preview_url ?? "—"}</p>
                        </div>
                        <div>
                          <span className="text-muted-foreground text-xs">Created</span>
                          <p>{new Date(template.created_at).toLocaleDateString()}</p>
                        </div>
                      </div>

                      {/* Parameter list */}
                      {template.params.length > 0 && (
                        <div>
                          <h4 className="text-xs font-medium text-muted-foreground uppercase tracking-wide mb-2">
                            Parameters ({template.params.length})
                          </h4>
                          <div className="space-y-1.5">
                            {template.params.map((param) => (
                              <ParamBadge key={param.name} param={param} />
                            ))}
                          </div>
                        </div>
                      )}

                      {/* Select button */}
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          onSelectTemplate(template);
                        }}
                        className="inline-flex items-center gap-1 rounded-md bg-primary px-3 py-1.5 text-xs font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
                      >
                        Select for Mapping
                      </button>
                    </div>
                  </td>
                </tr>
              )}
            </Fragment>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function ParamBadge({ param }: { param: TemplateParam }) {
  return (
    <div className="flex items-center gap-2 px-3 py-1.5 rounded-md bg-background border text-sm">
      <span className="font-medium">{param.name}</span>
      {param.param_type && (
        <span className="text-[10px] bg-muted px-1.5 py-0.5 rounded text-muted-foreground">{param.param_type}</span>
      )}
      {param.desc && (
        <span className="text-xs text-muted-foreground truncate">{param.desc}</span>
      )}
      {!param.optional && (
        <span className="text-[10px] bg-red-50 text-red-600 px-1.5 py-0.5 rounded ml-auto">Required</span>
      )}
    </div>
  );
}

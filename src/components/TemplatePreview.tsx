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

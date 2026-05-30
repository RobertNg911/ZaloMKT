import { useState, useRef, useEffect } from "react";
import { Search, Download } from "lucide-react";
import type { CampaignFilters } from "../lib/dashboard";

interface CampaignFilterBarProps {
  filters: CampaignFilters;
  onFiltersChange: (filters: CampaignFilters) => void;
  templates: { id: number; name: string }[];
  onExport: (type: "summary" | "detail") => void;
}

const statusChips: { value: string; label: string; color: string }[] = [
  { value: "", label: "All", color: "bg-gray-100 text-gray-700 border-gray-200" },
  { value: "draft", label: "Draft", color: "bg-gray-100 text-gray-700 border-gray-200" },
  { value: "sending", label: "Sending", color: "bg-blue-100 text-blue-700 border-blue-200" },
  { value: "completed", label: "Completed", color: "bg-green-100 text-green-700 border-green-200" },
  { value: "partial", label: "Partial", color: "bg-amber-100 text-amber-700 border-amber-200" },
  { value: "failed", label: "Failed", color: "bg-red-100 text-red-700 border-red-200" },
];

export function CampaignFilterBar({
  filters,
  onFiltersChange,
  templates,
  onExport,
}: CampaignFilterBarProps) {
  const [showExport, setShowExport] = useState(false);
  const exportRef = useRef<HTMLDivElement>(null);

  // Close export dropdown on outside click
  useEffect(() => {
    function handleClickOutside(event: MouseEvent) {
      if (
        exportRef.current &&
        !exportRef.current.contains(event.target as Node)
      ) {
        setShowExport(false);
      }
    }
    document.addEventListener("mousedown", handleClickOutside);
    return () => document.removeEventListener("mousedown", handleClickOutside);
  }, []);

  const handleStatusToggle = (status: string) => {
    if (status === "") {
      // "All" chip clears selection
      onFiltersChange({ ...filters, status: undefined });
      return;
    }
    const current = filters.status || [];
    const updated = current.includes(status)
      ? current.filter((s) => s !== status)
      : [...current, status];
    onFiltersChange({ ...filters, status: updated.length > 0 ? updated : undefined });
  };

  const activeStatuses = filters.status || [];

  return (
    <div className="space-y-3">
      {/* First row: Status chips */}
      <div className="flex flex-wrap gap-1.5">
        {statusChips.map((chip) => {
          const isActive =
            chip.value === ""
              ? activeStatuses.length === 0
              : activeStatuses.includes(chip.value);
          return (
            <button
              key={chip.value}
              onClick={() => handleStatusToggle(chip.value)}
              className={`inline-flex items-center px-2.5 py-1 rounded-full text-xs font-medium border transition-colors ${
                isActive
                  ? chip.color
                  : "bg-transparent text-muted-foreground border-muted-foreground/30 hover:border-muted-foreground/60"
              }`}
            >
              {chip.label}
            </button>
          );
        })}
      </div>

      {/* Second row: Date range, search, template filter, export */}
      <div className="flex flex-wrap items-center gap-2">
        {/* Date range */}
        <div className="flex items-center gap-1 text-sm">
          <span className="text-muted-foreground text-xs">From:</span>
          <input
            type="date"
            value={filters.date_from || ""}
            onChange={(e) =>
              onFiltersChange({
                ...filters,
                date_from: e.target.value || undefined,
              })
            }
            className="h-8 px-2 rounded-md border border-input bg-background text-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          />
          <span className="text-muted-foreground text-xs">To:</span>
          <input
            type="date"
            value={filters.date_to || ""}
            onChange={(e) =>
              onFiltersChange({
                ...filters,
                date_to: e.target.value || undefined,
              })
            }
            className="h-8 px-2 rounded-md border border-input bg-background text-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          />
        </div>

        {/* Search */}
        <div className="relative">
          <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-muted-foreground" />
          <input
            type="text"
            placeholder="Search campaigns..."
            value={filters.search || ""}
            onChange={(e) =>
              onFiltersChange({
                ...filters,
                search: e.target.value || undefined,
              })
            }
            className="h-8 w-48 pl-8 pr-3 rounded-md border border-input bg-background text-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring placeholder:text-muted-foreground"
          />
        </div>

        {/* Template filter */}
        <select
          value={filters.template_id ?? ""}
          onChange={(e) =>
            onFiltersChange({
              ...filters,
              template_id: e.target.value ? Number(e.target.value) : undefined,
            })
          }
          className="h-8 px-2 rounded-md border border-input bg-background text-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          <option value="">All Templates</option>
          {templates.map((t) => (
            <option key={t.id} value={t.id}>
              {t.name}
            </option>
          ))}
        </select>

        {/* Export button */}
        <div ref={exportRef} className="relative">
          <button
            onClick={() => setShowExport(!showExport)}
            className="inline-flex items-center gap-1 h-8 px-3 rounded-md border border-input bg-background text-xs font-medium hover:bg-accent hover:text-accent-foreground transition-colors"
          >
            <Download className="h-3.5 w-3.5" />
            Export
          </button>
          {showExport && (
            <div className="absolute right-0 top-full mt-1 z-10 w-48 rounded-md border bg-card shadow-md">
              <button
                onClick={() => {
                  onExport("summary");
                  setShowExport(false);
                }}
                className="w-full text-left px-4 py-2 text-sm hover:bg-accent hover:text-accent-foreground transition-colors"
              >
                Export Summary CSV
              </button>
              <button
                onClick={() => {
                  onExport("detail");
                  setShowExport(false);
                }}
                className="w-full text-left px-4 py-2 text-sm hover:bg-accent hover:text-accent-foreground transition-colors"
              >
                Export Detail CSV
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

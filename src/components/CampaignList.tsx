import { useState } from "react";
import type { Campaign, CampaignStatus } from "../types/campaigns";
import { RefreshCw, Send, CheckCircle, AlertTriangle, XCircle, Clock, Copy, Edit } from "lucide-react";

interface CampaignListProps {
  campaigns: Campaign[];
  onRefresh: () => void;
  onViewDetail?: (campaignId: number) => void;
  onClone?: (campaign: Campaign) => void;
  onResumeDraft?: (campaign: Campaign) => void;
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

function formatScheduledDate(dateStr: string | null): string {
  if (!dateStr) return "";
  try {
    return new Date(dateStr).toLocaleDateString("vi-VN", {
      year: "numeric", month: "2-digit", day: "2-digit",
      hour: "2-digit", minute: "2-digit",
    });
  } catch {
    return dateStr;
  }
}

export function CampaignList({ campaigns, onRefresh, onViewDetail, onClone, onResumeDraft }: CampaignListProps) {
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
        <span className="ml-1">{sortDir === "asc" ? "\u25B2" : "\u25BC"}</span>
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
              <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider">
                Delivered
              </th>
              <SortHeader field="created_at">Created</SortHeader>
              <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider">
                Completed
              </th>
              <th className="text-right px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider">
                Actions
              </th>
            </tr>
          </thead>
          <tbody className="divide-y">
            {sorted.map(campaign => (
              <tr key={campaign.id} className="hover:bg-muted/30 transition-colors">
                <td className="px-4 py-3">
                  <button
                    onClick={() => onViewDetail?.(campaign.id)}
                    className="font-medium text-left hover:text-primary transition-colors"
                  >
                    {campaign.name}
                  </button>
                  <div className="text-xs text-muted-foreground">{campaign.template_name}</div>
                </td>
                <td className="px-4 py-3">
                  {campaign.status === "draft" && campaign.scheduled_at ? (
                    <div>
                      <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium border bg-amber-100 text-amber-700 border-amber-200">
                        <Clock className="h-3 w-3" /> Scheduled
                      </span>
                      <div className="text-[10px] text-muted-foreground mt-0.5">
                        {formatScheduledDate(campaign.scheduled_at)}
                      </div>
                    </div>
                  ) : (
                    <StatusBadge status={campaign.status} />
                  )}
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
                <td className="px-4 py-3">
                  <span className="text-green-600 font-medium">{campaign.delivered_count ?? 0}</span>
                  <span className="text-muted-foreground text-xs ml-1">
                    / {campaign.sent_count}
                  </span>
                </td>
                <td className="px-4 py-3 text-muted-foreground text-xs">
                  {formatDate(campaign.created_at)}
                </td>
                <td className="px-4 py-3 text-muted-foreground text-xs">
                  {formatDate(campaign.completed_at)}
                </td>
                <td className="px-4 py-3 text-right">
                  <div className="flex items-center justify-end gap-1">
                    {campaign.status === "draft" && !campaign.scheduled_at && onResumeDraft && (
                      <button
                        onClick={() => onResumeDraft(campaign)}
                        className="inline-flex items-center gap-1 px-2 py-1 text-xs font-medium text-blue-600 hover:text-blue-800 hover:bg-blue-50 rounded transition-colors"
                        title="Resume editing draft"
                      >
                        <Edit className="h-3 w-3" /> Resume
                      </button>
                    )}
                    {onClone && campaign.status !== "draft" && (
                      <button
                        onClick={() => onClone(campaign)}
                        className="inline-flex items-center gap-1 px-2 py-1 text-xs font-medium text-muted-foreground hover:text-foreground hover:bg-accent rounded transition-colors"
                        title="Clone this campaign"
                      >
                        <Copy className="h-3 w-3" /> Clone
                      </button>
                    )}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="text-xs text-muted-foreground">
        {campaigns.length} campaign{campaigns.length !== 1 ? "s" : ""} total
        &nbsp;&middot;&nbsp; Click column headers to sort
      </div>
    </div>
  );
}

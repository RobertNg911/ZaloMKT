import { useState } from "react";
import type { MessageInfo } from "../types/campaigns";
import {
  CheckCircle, Clock, Send, XCircle,
  ArrowUpDown, ArrowUp, ArrowDown
} from "lucide-react";

interface MessageStatusTableProps {
  messages: MessageInfo[];
  loading: boolean;
}

type SortField = "phone" | "status" | "sent_at" | "delivered_at";
type SortDir = "asc" | "desc";

const statusConfig = {
  queued: { label: "Queued", color: "bg-gray-100 text-gray-700", icon: Clock },
  sent: { label: "Sent", color: "bg-blue-100 text-blue-700", icon: Send },
  delivered: { label: "Delivered", color: "bg-green-100 text-green-700", icon: CheckCircle },
  failed: { label: "Failed", color: "bg-red-100 text-red-700", icon: XCircle },
};

function StatusBadge({ status }: { status: string }) {
  const config = statusConfig[status as keyof typeof statusConfig] || statusConfig.queued;
  const Icon = config.icon;
  return (
    <span className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium ${config.color}`}>
      <Icon className="h-3 w-3" />
      {config.label}
    </span>
  );
}

function SortIcon({ field, sortField, sortDir }: { field: SortField; sortField: SortField | null; sortDir: SortDir }) {
  if (field !== sortField) return <ArrowUpDown className="h-3 w-3 inline ml-1 opacity-30" />;
  return sortDir === "asc"
    ? <ArrowUp className="h-3 w-3 inline ml-1" />
    : <ArrowDown className="h-3 w-3 inline ml-1" />;
}

export function MessageStatusTable({ messages, loading }: MessageStatusTableProps) {
  const [sortField, setSortField] = useState<SortField | null>(null);
  const [sortDir, setSortDir] = useState<SortDir>("asc");
  const [statusFilter, setStatusFilter] = useState<string>("all");

  const handleSort = (field: SortField) => {
    if (sortField === field) {
      setSortDir(prev => prev === "asc" ? "desc" : "asc");
    } else {
      setSortField(field);
      setSortDir("asc");
    }
  };

  // Filter by status
  const filtered = statusFilter === "all"
    ? messages
    : messages.filter(m => m.status === statusFilter);

  // Sort
  const sorted = [...filtered].sort((a, b) => {
    if (!sortField) return 0;
    let cmp = 0;
    if (sortField === "phone") cmp = a.phone.localeCompare(b.phone);
    else if (sortField === "status") cmp = a.status.localeCompare(b.status);
    else if (sortField === "sent_at") cmp = (a.sent_at || "").localeCompare(b.sent_at || "");
    else if (sortField === "delivered_at") cmp = (a.delivered_at || "").localeCompare(b.delivered_at || "");
    return sortDir === "asc" ? cmp : -cmp;
  });

  if (loading) {
    return <div className="text-center text-muted-foreground py-8">Loading messages...</div>;
  }

  if (messages.length === 0) {
    return (
      <div className="text-center py-8 border rounded-lg">
        <Send className="h-8 w-8 mx-auto mb-2 text-muted-foreground opacity-50" />
        <p className="text-sm text-muted-foreground">No messages found for this campaign.</p>
      </div>
    );
  }

  // Counts by status
  const counts = {
    all: messages.length,
    queued: messages.filter(m => m.status === "queued").length,
    sent: messages.filter(m => m.status === "sent").length,
    delivered: messages.filter(m => m.status === "delivered").length,
    failed: messages.filter(m => m.status === "failed").length,
  };

  return (
    <div className="space-y-4">
      {/* Filter chips */}
      <div className="flex flex-wrap gap-2">
        {(["all", "queued", "sent", "delivered", "failed"] as const).map(status => (
          <button
            key={status}
            onClick={() => setStatusFilter(status)}
            className={`px-3 py-1 rounded-full text-xs font-medium border transition-colors ${
              statusFilter === status
                ? "bg-primary text-primary-foreground border-primary"
                : "bg-muted text-muted-foreground border-border hover:bg-accent"
            }`}
          >
            {status === "all" ? "All" : status.charAt(0).toUpperCase() + status.slice(1)}
            {" "}
            <span className="opacity-70">({counts[status]})</span>
          </button>
        ))}
      </div>

      {/* Table */}
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <thead className="bg-muted/50">
            <tr>
              <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider cursor-pointer hover:text-foreground" onClick={() => handleSort("phone")}>
                Phone <SortIcon field="phone" sortField={sortField} sortDir={sortDir} />
              </th>
              <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider cursor-pointer hover:text-foreground" onClick={() => handleSort("status")}>
                Status <SortIcon field="status" sortField={sortField} sortDir={sortDir} />
              </th>
              <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider cursor-pointer hover:text-foreground" onClick={() => handleSort("sent_at")}>
                Sent At <SortIcon field="sent_at" sortField={sortField} sortDir={sortDir} />
              </th>
              <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider cursor-pointer hover:text-foreground" onClick={() => handleSort("delivered_at")}>
                Delivered At <SortIcon field="delivered_at" sortField={sortField} sortDir={sortDir} />
              </th>
              <th className="text-left px-4 py-3 font-medium text-xs text-muted-foreground uppercase tracking-wider">
                Error
              </th>
            </tr>
          </thead>
          <tbody className="divide-y">
            {sorted.map(msg => (
              <tr key={msg.id} className="hover:bg-muted/30 transition-colors">
                <td className="px-4 py-3 font-mono text-sm">{msg.phone}</td>
                <td className="px-4 py-3">
                  <StatusBadge status={msg.status} />
                </td>
                <td className="px-4 py-3 text-xs text-muted-foreground">
                  {msg.sent_at ? new Date(msg.sent_at).toLocaleString("vi-VN") : "-"}
                </td>
                <td className="px-4 py-3 text-xs text-muted-foreground">
                  {msg.delivered_at ? new Date(msg.delivered_at).toLocaleString("vi-VN") : "-"}
                </td>
                <td className="px-4 py-3 text-xs max-w-[200px] truncate">
                  {msg.error_message ? (
                    <span className="text-red-600" title={msg.error_message}>{msg.error_message}</span>
                  ) : (
                    <span className="text-muted-foreground">-</span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="text-xs text-muted-foreground">
        Showing {sorted.length} of {messages.length} message{messages.length !== 1 ? "s" : ""}
        &nbsp;&middot;&nbsp; Click column headers to sort &middot;&nbsp; Click filter chips to filter by status
      </div>
    </div>
  );
}

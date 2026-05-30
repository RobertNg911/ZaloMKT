import { invokeCommand } from "./api";

// ── Dashboard Types ──────────────────────────────────────────

export interface DashboardStats {
  total_campaigns: number;
  total_sent: number;
  total_delivered: number;
  total_failed: number;
  delivery_rate: number; // 0-100 percentage
}

export interface DeliveryTrendPoint {
  date: string; // "2026-05-22"
  sent: number;
  delivered: number;
  delivery_rate: number; // 0-100
}

export interface CampaignFilters {
  status?: string[];
  date_from?: string;
  date_to?: string;
  search?: string;
  template_id?: number | null;
}

export interface DailyQuota {
  daily_quota: number;
  remaining: number;
  used: number;
  percentage: number; // 0-100
}

export interface ReportRate {
  sent: number;
  delivered: number;
  rate: number; // 0-100
}

export type ExportType = "summary" | "detail";

// ── API Wrappers ─────────────────────────────────────────────

export async function getDashboardStats(): Promise<DashboardStats> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<DashboardStats>("get_dashboard_stats", { token });
}

export async function getDeliveryTrend(
  dateRange: "7d" | "30d" | "all",
): Promise<DeliveryTrendPoint[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<DeliveryTrendPoint[]>("get_delivery_trend", {
    token,
    date_range: dateRange,
  });
}

export async function getFilteredCampaigns(
  filters: CampaignFilters,
): Promise<import("../types/campaigns").Campaign[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<import("../types/campaigns").Campaign[]>(
    "get_filtered_campaigns",
    { token, filters },
  );
}

export async function exportCampaignsCsv(
  filters: CampaignFilters,
): Promise<string> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<string>("export_campaigns_csv", { token, filters });
}

export async function exportMessagesCsv(
  campaignId: number | null,
): Promise<string> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<string>("export_messages_csv", {
    token,
    campaign_id: campaignId,
  });
}

export async function getDailyQuota(): Promise<DailyQuota> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<DailyQuota>("get_daily_quota", { token });
}

export async function getYesterdayReportRate(): Promise<ReportRate> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<ReportRate>("get_yesterday_report_rate", { token });
}

// ── Helpers ──────────────────────────────────────────────────

export function downloadCSV(content: string, filename: string) {
  const blob = new Blob([content], { type: "text/csv;charset=utf-8;" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

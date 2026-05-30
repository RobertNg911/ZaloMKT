import { useState, useEffect, useCallback, useRef } from "react";
import type { UserInfo } from "../types/auth";
import type { OAuthStatus as OAuthStatusType } from "../types/zalo";
import type { Campaign } from "../types/campaigns";
import { getOAuthStatus } from "../lib/zalo";
import { OAuthStatusBadge } from "../components/OAuthStatus";
import { Settings, AlertTriangle, X, Loader2, RefreshCw } from "lucide-react";
import type { Page } from "../components/Layout";
import { DashboardStats } from "../components/DashboardStats";
import { DeliveryRateChart } from "../components/DeliveryRateChart";
import { CampaignFilterBar } from "../components/CampaignFilterBar";
import { CampaignList } from "../components/CampaignList";
import {
  getDashboardStats,
  getDeliveryTrend,
  getFilteredCampaigns,
  getDailyQuota,
  getYesterdayReportRate,
  exportCampaignsCsv,
  exportMessagesCsv,
  downloadCSV,
  type DashboardStats as DashboardStatsType,
  type DeliveryTrendPoint,
  type DailyQuota,
  type ReportRate,
  type CampaignFilters,
} from "../lib/dashboard";

interface DashboardProps {
  user: UserInfo;
  onNavigate: (page: Page) => void;
}

export default function Dashboard({ user, onNavigate }: DashboardProps) {
  const [stats, setStats] = useState<DashboardStatsType | null>(null);
  const [trend, setTrend] = useState<DeliveryTrendPoint[]>([]);
  const [campaigns, setCampaigns] = useState<Campaign[]>([]);
  const [quota, setQuota] = useState<DailyQuota | null>(null);
  const [reportRate, setReportRate] = useState<ReportRate | null>(null);
  const [oauthStatus, setOAuthStatus] = useState<OAuthStatusType | null>(null);
  const [filters, setFilters] = useState<CampaignFilters>({});
  const [dateRange, setDateRange] = useState<"7d" | "30d" | "all">("7d");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [dismissedWarning, setDismissedWarning] = useState(false);
  const [templates, setTemplates] = useState<{ id: number; name: string }[]>(
    [],
  );
  const mountedRef = useRef(true);

  // Load templates for the filter dropdown
  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const { getTemplates } = await import("../lib/templates");
        const list = await getTemplates();
        if (!cancelled) {
          setTemplates(
            list.map((t: { id: number; name: string }) => ({
              id: t.id,
              name: t.name,
            })),
          );
        }
      } catch {
        // Silently fail - templates filter just won't show options
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  // Check localStorage for dismissed warning
  useEffect(() => {
    const today = new Date().toISOString().split("T")[0];
    const dismissed = localStorage.getItem(`dismissed-warning-${today}`);
    if (dismissed === "true") {
      setDismissedWarning(true);
    }
  }, []);

  const loadDashboardData = useCallback(async () => {
    try {
      const [
        statsData,
        trendData,
        campaignsData,
        quotaData,
        reportRateData,
        oauthData,
      ] = await Promise.all([
        getDashboardStats(),
        getDeliveryTrend(dateRange),
        getFilteredCampaigns(filters),
        getDailyQuota(),
        getYesterdayReportRate(),
        getOAuthStatus(),
      ]);
      if (!mountedRef.current) return;
      setStats(statsData);
      setTrend(trendData);
      setCampaigns(campaignsData);
      setQuota(quotaData);
      setReportRate(reportRateData);
      setOAuthStatus(oauthData);
      setError(null);
    } catch (e) {
      if (!mountedRef.current) return;
      setError(String(e));
    } finally {
      if (mountedRef.current) setLoading(false);
    }
  }, [dateRange, filters]);

  // Initial load
  useEffect(() => {
    mountedRef.current = true;
    setLoading(true);
    loadDashboardData();
    return () => {
      mountedRef.current = false;
    };
  }, [loadDashboardData]);

  // Polling for auto-refresh (30s interval)
  useEffect(() => {
    const interval = setInterval(() => {
      getDashboardStats()
        .then((s) => { if (mountedRef.current) setStats(s); })
        .catch(() => {});
      getFilteredCampaigns(filters)
        .then((c) => { if (mountedRef.current) setCampaigns(c); })
        .catch(() => {});
    }, 30000);
    return () => clearInterval(interval);
  }, [filters]);

  const handleOAuthStatus = useCallback(() => {
    getOAuthStatus()
      .then(setOAuthStatus)
      .catch(() => setOAuthStatus(null));
  }, []);

  // Initial OAuth status load
  useEffect(() => {
    handleOAuthStatus();
  }, [handleOAuthStatus]);

  const handleFiltersChange = (newFilters: CampaignFilters) => {
    setFilters(newFilters);
  };

  const handleDateRangeChange = (range: "7d" | "30d" | "all") => {
    setDateRange(range);
  };

  const handleExport = async (type: "summary" | "detail") => {
    try {
      const csv =
        type === "summary"
          ? await exportCampaignsCsv(filters)
          : await exportMessagesCsv(null);
      const date = new Date().toISOString().split("T")[0];
      const filename =
        type === "summary"
          ? `zalomkt-campaigns-${date}.csv`
          : `zalomkt-messages-${date}.csv`;
      downloadCSV(csv, filename);
    } catch (e) {
      console.error("Export failed", e);
    }
  };

  const handleDismissWarning = () => {
    const today = new Date().toISOString().split("T")[0];
    localStorage.setItem(`dismissed-warning-${today}`, "true");
    setDismissedWarning(true);
  };

  const handleViewDetail = (_campaignId: number) => {
    // Navigate to campaigns page where full detail view is available
    onNavigate("campaigns");
  };

  const showWarning =
    reportRate &&
    reportRate.rate < 95 &&
    !dismissedWarning;

  return (
    <div className="space-y-6">
      {/* Welcome header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">
            Welcome, {user.username}
          </h1>
          <p className="text-muted-foreground">
            ZaloMKT dashboard overview
          </p>
        </div>
        {/* OA connection status badge in top bar */}
        <div className="flex items-center gap-2">
          <span className="text-xs text-muted-foreground">Zalo OA:</span>
          <OAuthStatusBadge status={oauthStatus} />
          <button
            onClick={() => onNavigate("settings")}
            className="ml-1 text-muted-foreground hover:text-foreground transition-colors"
            title="Manage OA connection"
          >
            <Settings className="h-4 w-4" />
          </button>
        </div>
      </div>

      {/* Quality warning banner */}
      {showWarning && reportRate && (
        <div className="flex items-start gap-3 rounded-lg border border-amber-200 bg-amber-50 p-4 text-amber-800">
          <AlertTriangle className="h-5 w-5 mt-0.5 shrink-0 text-amber-500" />
          <div className="flex-1 text-sm">
            Yesterday's delivery report rate was{" "}
            <strong>{reportRate.rate.toFixed(1)}%</strong>. For best results,
            review your message content before sending.
          </div>
          <button
            onClick={handleDismissWarning}
            className="shrink-0 text-amber-600 hover:text-amber-800 transition-colors"
            title="Dismiss"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      )}

      {/* Loading state */}
      {loading && !stats ? (
        <div className="flex items-center justify-center py-12 text-muted-foreground">
          <Loader2 className="h-5 w-5 animate-spin mr-2" />
          Loading dashboard data...
        </div>
      ) : error && !stats ? (
        /* Error state */
        <div className="rounded-lg border border-red-200 bg-red-50 p-4 text-red-700 text-sm">
          <p className="font-medium mb-1">Failed to load dashboard</p>
          <p className="text-red-600 mb-3">{error}</p>
          <button
            onClick={() => {
              setLoading(true);
              setError(null);
              loadDashboardData();
            }}
            className="inline-flex items-center gap-1 text-sm font-medium text-red-700 hover:text-red-800"
          >
            <RefreshCw className="h-3.5 w-3.5" />
            Retry
          </button>
        </div>
      ) : (
        <>
          {/* Stats row */}
          {stats && quota && (
            <DashboardStats stats={stats} quota={quota} />
          )}

          {/* Delivery rate chart */}
          <DeliveryRateChart
            data={trend}
            dateRange={dateRange}
            onDateRangeChange={handleDateRangeChange}
            loading={loading}
          />

          {/* Campaign filter bar */}
          <CampaignFilterBar
            filters={filters}
            onFiltersChange={handleFiltersChange}
            templates={templates}
            onExport={handleExport}
          />

          {/* Campaign list */}
          <CampaignList
            campaigns={campaigns}
            onRefresh={() => loadDashboardData()}
            onViewDetail={handleViewDetail}
          />
        </>
      )}
    </div>
  );
}

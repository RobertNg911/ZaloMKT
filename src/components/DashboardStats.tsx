import type { DashboardStats as DashboardStatsType, DailyQuota } from "../lib/dashboard";

interface DashboardStatsProps {
  stats: DashboardStatsType;
  quota: DailyQuota;
}

export function DashboardStats({ stats, quota }: DashboardStatsProps) {
  const quotaPercent = quota.percentage;
  const quotaColor =
    quotaPercent > 50
      ? "bg-green-500"
      : quotaPercent > 20
        ? "bg-amber-500"
        : "bg-red-500";

  return (
    <div className="grid gap-4 grid-cols-2 md:grid-cols-3 lg:grid-cols-6">
      {/* Delivery Rate */}
      <div className="rounded-lg border bg-card p-4 text-card-foreground shadow-sm">
        <div className="text-2xl font-bold">{stats.delivery_rate.toFixed(1)}%</div>
        <div className="text-xs text-muted-foreground mt-1">Delivery Rate</div>
      </div>

      {/* Total Sent */}
      <div className="rounded-lg border bg-card p-4 text-card-foreground shadow-sm">
        <div className="text-2xl font-bold">{stats.total_sent.toLocaleString()}</div>
        <div className="text-xs text-muted-foreground mt-1">Total Sent</div>
      </div>

      {/* Delivered */}
      <div className="rounded-lg border bg-card p-4 text-card-foreground shadow-sm">
        <div className="text-2xl font-bold">{stats.total_delivered.toLocaleString()}</div>
        <div className="text-xs text-muted-foreground mt-1">Delivered</div>
      </div>

      {/* Failed */}
      <div className="rounded-lg border bg-card p-4 text-card-foreground shadow-sm">
        <div className="text-2xl font-bold text-red-600">{stats.total_failed.toLocaleString()}</div>
        <div className="text-xs text-muted-foreground mt-1">Failed</div>
      </div>

      {/* Quota Remaining */}
      <div className="rounded-lg border bg-card p-4 text-card-foreground shadow-sm">
        <div className="text-2xl font-bold">{quota.remaining.toLocaleString()}</div>
        <div className="text-xs text-muted-foreground mt-1">Quota Remaining</div>
        <div className="mt-2 h-2 rounded-full bg-muted overflow-hidden">
          <div
            className={`h-full rounded-full transition-all ${quotaColor}`}
            style={{ width: `${Math.min(quotaPercent, 100)}%` }}
          />
        </div>
        <div className="text-xs text-muted-foreground mt-1">
          {quota.used.toLocaleString()} / {quota.daily_quota.toLocaleString()} used
        </div>
      </div>

      {/* Total Campaigns */}
      <div className="rounded-lg border bg-card p-4 text-card-foreground shadow-sm">
        <div className="text-2xl font-bold">{stats.total_campaigns.toLocaleString()}</div>
        <div className="text-xs text-muted-foreground mt-1">Total Campaigns</div>
      </div>
    </div>
  );
}

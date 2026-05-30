import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
} from "recharts";
import type { DeliveryTrendPoint } from "../lib/dashboard";

interface DeliveryRateChartProps {
  data: DeliveryTrendPoint[];
  dateRange: "7d" | "30d" | "all";
  onDateRangeChange: (range: "7d" | "30d" | "all") => void;
  loading: boolean;
}

function formatDate(dateStr: string): string {
  // "2026-05-22" → "22/05"
  const parts = dateStr.split("-");
  if (parts.length === 3) {
    return `${parts[2]}/${parts[1]}`;
  }
  return dateStr;
}

const rangeOptions = [
  { value: "7d" as const, label: "7d" },
  { value: "30d" as const, label: "30d" },
  { value: "all" as const, label: "All" },
];

export function DeliveryRateChart({
  data,
  dateRange,
  onDateRangeChange,
  loading,
}: DeliveryRateChartProps) {
  if (loading) {
    return (
      <div className="rounded-lg border bg-card p-6 text-card-foreground shadow-sm space-y-4">
        <div className="flex items-center justify-between">
          <div className="h-5 w-40 rounded bg-muted animate-pulse" />
          <div className="flex gap-1">
            {rangeOptions.map((opt) => (
              <div
                key={opt.value}
                className="h-8 w-10 rounded bg-muted animate-pulse"
              />
            ))}
          </div>
        </div>
        <div className="h-[300px] rounded bg-muted animate-pulse" />
      </div>
    );
  }

  return (
    <div className="rounded-lg border bg-card p-6 text-card-foreground shadow-sm space-y-4">
      {/* Header with title + toggle */}
      <div className="flex items-center justify-between">
        <h3 className="font-semibold">Delivery Rate Over Time</h3>
        <div className="flex gap-1">
          {rangeOptions.map((opt) => (
            <button
              key={opt.value}
              onClick={() => onDateRangeChange(opt.value)}
              className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors ${
                dateRange === opt.value
                  ? "bg-primary text-primary-foreground"
                  : "bg-muted text-muted-foreground hover:bg-muted/80"
              }`}
            >
              {opt.label}
            </button>
          ))}
        </div>
      </div>

      {/* Empty state */}
      {data.length === 0 ? (
        <div className="flex items-center justify-center h-[300px] text-muted-foreground">
          No delivery data yet
        </div>
      ) : (
        <ResponsiveContainer width="100%" height={300}>
          <LineChart data={data}>
            <CartesianGrid strokeDasharray="3 3" stroke="var(--border)" />
            <XAxis
              dataKey="date"
              tickFormatter={formatDate}
              tick={{ fontSize: 12 }}
              stroke="var(--muted-foreground)"
            />
            <YAxis
              domain={[0, 100]}
              tickFormatter={(v: number) => `${v}%`}
              tick={{ fontSize: 12 }}
              stroke="var(--muted-foreground)"
            />
            <Tooltip
              content={({ active, payload }) => {
                if (!active || !payload || payload.length === 0) return null;
                const point = payload[0]?.payload as
                  | DeliveryTrendPoint
                  | undefined;
                if (!point) return null;
                return (
                  <div className="rounded-lg border bg-card p-3 shadow-sm text-sm">
                    <div className="font-medium mb-1">{point.date}</div>
                    <div className="text-primary font-semibold">
                      Rate: {point.delivery_rate.toFixed(1)}%
                    </div>
                    <div className="text-muted-foreground">
                      Sent: {point.sent.toLocaleString()}
                    </div>
                    <div className="text-muted-foreground">
                      Delivered: {point.delivered.toLocaleString()}
                    </div>
                  </div>
                );
              }}
            />
            <Line
              type="monotone"
              dataKey="delivery_rate"
              stroke="var(--primary)"
              strokeWidth={2}
              dot={false}
            />
          </LineChart>
        </ResponsiveContainer>
      )}
    </div>
  );
}

---
phase: 06-dashboard-monitoring
researched: 2026-05-29
discovery_level: 1
topics: [recharts, csv-export, sql-aggregation, dashboard-layout]
---

# Phase 6: Dashboard & Monitoring — Research

**Phase Goal:** Users get comprehensive visibility into campaign performance, quota consumption, delivery quality trends, and can export delivery reports as CSV.

**Requirements:** DASH-01, DASH-02, DASH-03, DASH-04, DASH-07, DASH-08

## 1. Recharts Integration (DASH-03)

### Library Status
- **Recharts v3.8.1** (latest, March 2026) — fully compatible with React 19
- Installation: `npm install recharts react-is`
  - `react-is` is a peer dependency that must match the installed React version
- No additional config needed — Recharts is a direct import library, no Vite plugin or Tailwind integration required

### Usage Pattern
For the delivery rate line chart:
```typescript
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from 'recharts';
```

Key components needed:
- `ResponsiveContainer` — Makes chart responsive to container width
- `LineChart` — Container chart element
- `XAxis` — Date axis (formatted as day/month)
- `YAxis` — Percentage axis (0-100%)
- `Tooltip` — Hover tooltip showing date + percentage
- `Line` — Single data series (delivery rate)
- `CartesianGrid` — Background grid lines (styled to match shadcn theme)

### Data Shape
```typescript
interface DeliveryTrendPoint {
  date: string;        // "2026-05-22"
  delivery_rate: number; // 0-100 percentage
  sent: number;
  delivered: number;
}
```

### No shadcn chart wrapper
The project uses shadcn/ui but does NOT use the shadcn CLI registry. Therefore:
- Do NOT run `npx shadcn add chart` (no registry configured)
- Install recharts directly and build a simple, clean chart component with inline Tailwind styling
- Match shadcn theme using CSS variables: `var(--foreground)`, `var(--muted-foreground)`, `var(--muted)`, `var(--primary)`, `var(--chart-1)` through `var(--chart-5)` if needed
- Minimal custom styling — no chart theme wrappers

## 2. CSV Export Approach (DASH-07)

### Backend (Rust) — Preferred Approach
The `csv` crate (v1.4) is already in `Cargo.toml` dependencies. This is the cleanest approach:

1. **Summary CSV**: One row per campaign with matching filters — query campaigns table, write CSV to memory buffer, return String
2. **Detail CSV**: One row per message — query messages table joined with campaigns, write CSV, return String

**Rust implementation:**
```rust
use csv::Writer;
use std::io::Write;

pub fn export_campaigns_csv(campaigns: &[Campaign]) -> Result<String, String> {
    let mut wtr = Writer::from_writer(Vec::new());
    wtr.write_record(["Name", "Status", "Sent", "Delivered", "Failed", "Delivery Rate", "Created Date"])
        .map_err(|e| e.to_string())?;
    for c in campaigns {
        let rate = if c.sent_count > 0 {
            format!("{:.1}%", c.delivered_count as f64 / c.sent_count as f64 * 100.0)
        } else {
            "0.0%".to_string()
        };
        wtr.write_record([&c.name, &c.status, &c.sent_count.to_string(), &c.delivered_count.to_string(), &c.failed_count.to_string(), &rate, &c.created_at])
            .map_err(|e| e.to_string())?;
    }
    wtr.into_inner()
        .map(|data| String::from_utf8(data).unwrap_or_default())
        .map_err(|e| e.to_string())
}
```

**Not using `papaparse` in frontend**: The Rust backend already has the CSV crate and handles data. Returning CSV strings via Tauri command is simpler, consistent with the existing pattern, and avoids adding a frontend dependency. The frontend downloads the CSV string as a file using a blob + anchor click pattern.

### Frontend Download Pattern
```typescript
function downloadCSV(content: string, filename: string) {
  const blob = new Blob([content], { type: 'text/csv;charset=utf-8;' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}
```

### File naming
- Summary: `zalomkt-campaigns-{YYYY-MM-DD}.csv` (per user decision)
- Detail: `zalomkt-messages-{YYYY-MM-DD}.csv` (per user decision)
- Both respect current filter state (per user decision)

## 3. SQL Aggregation Queries (DASH-01, DASH-04)

### Dashboard Stats Query
```sql
SELECT
  COUNT(*) as total_campaigns,
  COALESCE(SUM(sent_count), 0) as total_sent,
  COALESCE(SUM(delivered_count), 0) as total_delivered,
  COALESCE(SUM(failed_count), 0) as total_failed,
  CASE WHEN COALESCE(SUM(sent_count), 0) > 0
    THEN ROUND(100.0 * COALESCE(SUM(delivered_count), 0) / SUM(sent_count), 1)
    ELSE 0.0
  END as delivery_rate
FROM campaigns
```

### Delivery Trend (by day)
```sql
SELECT
  DATE(m.sent_at) as date,
  COUNT(*) as total_sent,
  COALESCE(SUM(CASE WHEN m.delivered_at IS NOT NULL THEN 1 ELSE 0 END), 0) as total_delivered,
  ROUND(100.0 * COALESCE(SUM(CASE WHEN m.delivered_at IS NOT NULL THEN 1 ELSE 0 END), 0) / COUNT(*), 1) as delivery_rate
FROM messages m
WHERE m.status != 'queued'
  AND m.sent_at >= date('now', ?)  -- '-7 days', '-30 days', etc
GROUP BY DATE(m.sent_at)
ORDER BY DATE(m.sent_at) ASC
```

The time range parameter needs to be a SQLite modifier string: `-7 days`, `-30 days`, or `NULL` for all.

### Campaign List with Filters (DASH-02)
Existing `get_campaign_list` returns all campaigns with no filters. Need to add optional filtering:
- Status: add `WHERE c.status IN (?)` with multiple values
- Date range: add `AND c.created_at >= ? AND c.created_at <= ?`
- Name search: add `AND c.name LIKE ?`
- Template filter: add `AND c.template_id = ?`

Use `sqlx::query_as` with dynamic WHERE clause construction. Since sqlx doesn't support dynamic query building easily, the simplest approach is to construct the SQL string with placeholders:

```rust
// Build query dynamically
let mut sql = String::from("SELECT ... FROM campaigns c LEFT JOIN templates t ... WHERE 1=1");
let mut params: Vec<Box<dyn sqlx::Encode + Send>> = Vec::new();

if let Some(status) = &filters.status {
    sql.push_str(" AND c.status IN (");
    for (i, s) in status.iter().enumerate() {
        if i > 0 { sql.push_str(", "); }
        sql.push_str(&format!("?{}", i + 1));
    }
    sql.push_str(")");
}
```

Alternative: Use `sqlx::query_as::<_, Campaign>(&sql)` with `.bind()` for each param. Since SQLite with sqlx supports `?` placeholders, we can dynamically build the query string and bind params sequentially.

## 4. Quality/Report Rate Indicator (DASH-08)

### Logic
- Get yesterday's message count for which `status = 'delivered'`
- Get yesterday's total sent messages
- Calculate report rate = delivered / sent * 100
- If report rate > threshold (e.g., 95%), show warning banner
- Threshold configured in code as constant (no UI config needed — OpenCode's discretion)

```sql
SELECT
  COUNT(*) as total_sent,
  COALESCE(SUM(CASE WHEN status = 'delivered' THEN 1 ELSE 0 END), 0) as total_delivered
FROM messages
WHERE date(sent_at) = date('now', '-1 day')
  AND status IN ('sent', 'delivered', 'failed')
```

### Warning threshold
- Default threshold: `< 95%` triggers warning
- The banner is dismissible (reappears next day if still above threshold — per user decision)
- Banner text: "Yesterday's delivery report rate was {X}%. For best results, review your message content before sending."

## 5. Quota Display (DASH-04)

### Current state
`get_quota_info` Tauri command already gets `daily_quota` from Zalo OA API. However, the `remaining` field is currently `None` (populated after first send from response).

### Enhancement
- Add a new lightweight command `get_daily_quota` that returns just `{ daily_quota: number, remaining: number | null }`
- `remaining` can be estimated as `daily_quota - today_sent_today` where today_sent_today is queried from messages table
```sql
SELECT COUNT(*) FROM messages WHERE date(created_at) = date('now')
```
- This gives a reasonable estimate without needing a Zalo API call for quota remaining
- Display: progress bar filling as quota is consumed. Colors: green (>50%), amber (20-50%), red (<20%)

## 6. New Tauri Commands Required

| Command | Returns | Purpose |
|---------|---------|---------|
| `get_dashboard_stats` | `DashboardStats { total_campaigns, total_sent, total_delivered, total_failed, delivery_rate }` | Aggregate stats for stat cards |
| `get_delivery_trend` | `Vec<DeliveryTrendPoint>` | Daily delivery rate data for chart |
| `get_filtered_campaigns` | `Vec<Campaign>` | Filtered campaign list for dashboard |
| `export_campaigns_csv` | `String` | CSV string of filtered campaigns |
| `export_messages_csv` | `String` | CSV string of filtered messages |
| `get_daily_quota` | `{ daily_quota: i64, remaining: i64 }` | Quota remaining for display |
| `get_yesterday_report_rate` | `{ sent: i64, delivered: i64, rate: f64 }` | Yesterday's delivery stats for quality warning |

### New Rust module: `dashboard/`
- `src-tauri/src/dashboard/mod.rs` — module declarations
- `src-tauri/src/dashboard/models.rs` — DashboardStats, DeliveryTrendPoint, filter types
- `src-tauri/src/dashboard/handler.rs` — SQL queries and business logic
- `src-tauri/src/commands/dashboard_commands.rs` — Tauri command wrappers

## 7. Frontend Page Structure

The Dashboard page will be restructured as:

```
+----------------------------------------------------------+
|  Quality Warning Banner (dismissible, conditional)        |
+----------------------------------------------------------+
|  Stat Cards Row (6 cards, horizontal)                    |
|  [Delivery Rate] [Total Sent] [Delivered] [Failed]       |
|  [Quota Remaining] [Total Campaigns]                     |
+----------------------------------------------------------+
|  Delivery Rate Chart (LineChart, Recharts)               |
|  7d / 30d / All toggle buttons                           |
+----------------------------------------------------------+
|  Filter Bar (horizontal, inline)                         |
|  [Status Chips] [Date Range] [Search] [Template] [Export]|
+----------------------------------------------------------+
|  Campaign List (filterable, existing CampaignList reuse) |
|  ...                                                      |
+----------------------------------------------------------+
```

### Reusable Components
- **StatCards row** — New component `src/components/DashboardStats.tsx`
- **Chart component** — New component `src/components/DeliveryRateChart.tsx`
- **Filter bar** — New component `src/components/CampaignFilterBar.tsx`
- **Quality warning** — Embedded in Dashboard.tsx (single-use)
- **CampaignList** — Reuse existing `src/components/CampaignList.tsx` with filtered data
- **StatusBadge** — Reuse existing pattern from `src/components/CampaignList.tsx`

## 8. Key Existing Patterns to Follow

1. **Tauri commands** — Thin wrappers in `commands/`, business logic in domain modules, registered in `lib.rs`
2. **sqlx async SQLite** — All database queries use `sqlx::query_as` with `FromRow` derive
3. **Frontend polling** — 2s interval pattern could be used for auto-refresh on dashboard (use `useEffect` with `setInterval`)
4. **State-based routing** — No React Router, use `Page` union type
5. **shadcn/ui copy-paste** — Direct component usage, no CLI registry
6. **Session validation** — Every command validates token via `session_manager.validate_session`
7. **Vietnamese locale** — `vi-VN` date formatting used in CampaignList, continue for dashboard

## Validation Architecture

### Automated Tests
- Rust: Unit tests for `get_dashboard_stats`, `get_delivery_trend` SQL aggregation queries
- Rust: Unit test for CSV export correctness
- TypeScript: Component compilation check (TypeScript strict)
- No frontend unit tests — visual verification via app

### Manual Verification
1. Launch app, navigate to Dashboard — verify stat cards show real data
2. Verify delivery rate chart renders with correct data for 7d/30d/All
3. Verify filter bar filters campaign list correctly
4. Verify quota card shows progress bar with correct colors
5. Verify quality warning banner appears/disappears based on report rate
6. Verify CSV export downloads correct files

### Key Links
- Dashboard.tsx → `get_dashboard_stats` command → SQL aggregate queries → campaigns + messages tables
- Dashboard.tsx → `get_delivery_trend` command → SQL group-by-date → messages table
- Dashboard.tsx → `get_filtered_campaigns` command → dynamic SQL WHERE → campaigns table
- Dashboard.tsx → `get_daily_quota` command → SQL + OA API → quota display
- Dashboard.tsx → `get_yesterday_report_rate` command → SQL → quality banner
- Dashboard.tsx → `export_campaigns_csv` / `export_messages_csv` → CSV generation → file download

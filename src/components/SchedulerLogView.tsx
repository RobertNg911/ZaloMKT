import { useState, useEffect, useCallback } from "react";
import { getSchedulerLogs, type SchedulerLogEntry } from "../lib/zalo";
import { Loader2, RefreshCw } from "lucide-react";
import { Button } from "./ui/button";

export default function SchedulerLogView() {
  const [logs, setLogs] = useState<SchedulerLogEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchLogs = useCallback(async () => {
    setLoading(true);
    try {
      const entries = await getSchedulerLogs(5);
      setLogs(entries);
      setError(null);
    } catch (err) {
      setError(typeof err === "string" ? err : "Failed to load scheduler logs");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchLogs();
  }, [fetchLogs]);

  if (loading && logs.length === 0) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <Loader2 className="h-4 w-4 animate-spin" />
        Loading scheduler logs...
      </div>
    );
  }

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between">
        <p className="text-sm text-muted-foreground">
          Last 5 scheduler events
        </p>
        <Button variant="ghost" size="sm" onClick={fetchLogs} disabled={loading}>
          <RefreshCw className={`h-3 w-3 ${loading ? "animate-spin" : ""}`} />
        </Button>
      </div>

      {error && (
        <p className="text-sm text-destructive">{error}</p>
      )}

      {logs.length === 0 ? (
        <p className="text-sm text-muted-foreground italic">No scheduler events yet.</p>
      ) : (
        <div className="space-y-1">
          {logs.map((log) => (
            <div
              key={log.id}
              className="flex items-start gap-3 rounded-md border bg-card px-3 py-2 text-sm"
            >
              <div className="min-w-0 flex-1">
                <div className="flex items-center gap-2">
                  <span className="inline-flex items-center rounded bg-muted px-1.5 py-0.5 text-xs font-medium">
                    {log.action}
                  </span>
                  <span className="text-xs text-muted-foreground">
                    {log.created_at}
                  </span>
                </div>
                <p className="mt-0.5 text-muted-foreground truncate">
                  {log.details}
                </p>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

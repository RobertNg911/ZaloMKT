import { useState, useEffect, useCallback } from "react";
import { getOAuthStatus, connectOA, refreshToken, disconnectOA } from "../lib/zalo";
import type { OAuthStatus as OAuthStatusType, ConnectionStatus } from "../types/zalo";
import { Button } from "./ui/button";
import { Loader2, AlertCircle, CheckCircle, Clock, XCircle, RefreshCw } from "lucide-react";

type OAuthAction = "idle" | "connecting" | "refreshing" | "disconnecting";

export default function OAuthStatus() {
  const [status, setStatus] = useState<OAuthStatusType | null>(null);
  const [loading, setLoading] = useState(true);
  const [action, setAction] = useState<OAuthAction>("idle");
  const [error, setError] = useState<string | null>(null);
  const [showDisconnectConfirm, setShowDisconnectConfirm] = useState(false);

  const fetchStatus = useCallback(async () => {
    try {
      const s = await getOAuthStatus();
      setStatus(s);
      setError(null);
    } catch (err) {
      setError(typeof err === "string" ? err : "Failed to fetch OAuth status");
    } finally {
      setLoading(false);
    }
  }, []);

  // Fetch on mount
  useEffect(() => {
    fetchStatus();
  }, [fetchStatus]);

  // Poll every 60 seconds when component is visible
  useEffect(() => {
    const interval = setInterval(fetchStatus, 60000);
    return () => clearInterval(interval);
  }, [fetchStatus]);

  const handleConnect = async () => {
    setAction("connecting");
    setError(null);
    try {
      const s = await connectOA();
      setStatus(s);
    } catch (err) {
      setError(typeof err === "string" ? err : "Failed to connect OA");
    } finally {
      setAction("idle");
    }
  };

  const handleRefresh = async () => {
    setAction("refreshing");
    setError(null);
    try {
      const s = await refreshToken();
      setStatus(s);
    } catch (err) {
      setError(typeof err === "string" ? err : "Failed to refresh token");
    } finally {
      setAction("idle");
    }
  };

  const handleDisconnect = async () => {
    setAction("disconnecting");
    setError(null);
    try {
      await disconnectOA();
      setStatus({
        status: "disconnected" as ConnectionStatus,
        oa_name: undefined,
        oa_id: undefined,
        expires_at: undefined,
        expires_in_days: undefined,
      });
      setShowDisconnectConfirm(false);
    } catch (err) {
      setError(typeof err === "string" ? err : "Failed to disconnect OA");
    } finally {
      setAction("idle");
    }
  };

  if (loading) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <Loader2 className="h-4 w-4 animate-spin" />
        Checking connection status...
      </div>
    );
  }

  const statusConfig = getStatusConfig(status?.status);

  return (
    <div className="space-y-4">
      {/* Status badge */}
      <div className="flex items-center gap-3">
        <div
          className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-sm font-medium ${statusConfig.bgClass} ${statusConfig.textClass}`}
        >
          {statusConfig.icon}
          {statusConfig.label}
        </div>
        {status?.oa_name && (
          <span className="text-sm text-muted-foreground">
            — {status.oa_name}
          </span>
        )}
      </div>

      {/* Expiry info */}
      {status?.expires_at && status.status !== "disconnected" && (
        <div className="text-sm text-muted-foreground">
          {status.expires_in_days !== undefined && status.expires_in_days > 0 ? (
            <span>Token expires in <strong>{status.expires_in_days} day{status.expires_in_days !== 1 ? "s" : ""}</strong></span>
          ) : status.status === "expiring" ? (
            <span className="text-amber-600 font-medium">Token expiring within 30 minutes</span>
          ) : (
            <span className="text-destructive font-medium">Token has expired</span>
          )}
          &nbsp;· Expires at{" "}
          {new Date((status.expires_at ?? 0) * 1000).toLocaleString()}
        </div>
      )}

      {/* Error */}
      {error && (
        <div className="flex items-center gap-2 text-sm text-destructive">
          <AlertCircle className="h-4 w-4" />
          {error}
        </div>
      )}

      {/* Actions */}
      <div className="flex flex-wrap gap-2">
        {status?.status === "disconnected" && (
          <Button
            onClick={handleConnect}
            disabled={action === "connecting" || action === "refreshing"}
            size="sm"
          >
            {action === "connecting" ? (
              <>
                <Loader2 className="mr-1 h-4 w-4 animate-spin" />
                Connecting...
              </>
            ) : (
              "Connect Zalo OA"
            )}
          </Button>
        )}

        {(status?.status === "connected" || status?.status === "expiring" || status?.status === "expired") && (
          <>
            <Button
              onClick={handleRefresh}
              disabled={action === "refreshing" || action === "connecting"}
              variant={status.status === "expired" ? "default" : "outline"}
              size="sm"
            >
              {action === "refreshing" ? (
                <>
                  <Loader2 className="mr-1 h-4 w-4 animate-spin" />
                  Refreshing...
                </>
              ) : (
                <>
                  <RefreshCw className="mr-1 h-4 w-4" />
                  {status.status === "expired" ? "Reconnect Token" : "Refresh Token"}
                </>
              )}
            </Button>

            {!showDisconnectConfirm ? (
              <Button
                onClick={() => setShowDisconnectConfirm(true)}
                variant="destructive"
                size="sm"
                disabled={action === "disconnecting"}
              >
                Disconnect
              </Button>
            ) : (
              <div className="flex items-center gap-2">
                <span className="text-sm text-muted-foreground">Are you sure?</span>
                <Button
                  onClick={handleDisconnect}
                  variant="destructive"
                  size="sm"
                  disabled={action === "disconnecting"}
                >
                  {action === "disconnecting" ? (
                    <>
                      <Loader2 className="mr-1 h-4 w-4 animate-spin" />
                      Disconnecting...
                    </>
                  ) : (
                    "Yes, Disconnect"
                  )}
                </Button>
                <Button
                  onClick={() => setShowDisconnectConfirm(false)}
                  variant="outline"
                  size="sm"
                >
                  Cancel
                </Button>
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}

function getStatusConfig(status?: ConnectionStatus) {
  switch (status) {
    case "connected":
      return {
        icon: <CheckCircle className="h-4 w-4" />,
        label: "Connected",
        bgClass: "bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400",
        textClass: "",
      };
    case "expiring":
      return {
        icon: <Clock className="h-4 w-4" />,
        label: "Token Expiring Soon",
        bgClass: "bg-amber-100 text-amber-700 dark:bg-amber-900/30 dark:text-amber-400",
        textClass: "",
      };
    case "expired":
      return {
        icon: <AlertCircle className="h-4 w-4" />,
        label: "Token Expired",
        bgClass: "bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400",
        textClass: "",
      };
    case "disconnected":
    default:
      return {
        icon: <XCircle className="h-4 w-4" />,
        label: "Disconnected",
        bgClass: "bg-gray-100 text-gray-600 dark:bg-gray-800 dark:text-gray-400",
        textClass: "",
      };
  }
}

/** Compact version for dashboard top bar */
export function OAuthStatusBadge({ status }: { status?: OAuthStatusType | null }) {
  if (!status) {
    return (
      <span className="inline-flex items-center gap-1 rounded-full bg-gray-100 px-2 py-0.5 text-xs text-gray-600 dark:bg-gray-800 dark:text-gray-400">
        <Loader2 className="h-3 w-3 animate-spin" />
      </span>
    );
  }

  const config = getStatusConfig(status.status);
  return (
    <span className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-medium ${config.bgClass} ${config.textClass}`}>
      {config.icon}
      {config.label}
    </span>
  );
}

import { useState, useEffect } from "react";
import type { UserInfo } from "../types/auth";
import type { OAuthStatus as OAuthStatusType } from "../types/zalo";
import { getOAuthStatus } from "../lib/zalo";
import { OAuthStatusBadge } from "../components/OAuthStatus";
import { Settings } from "lucide-react";
import type { Page } from "../components/Layout";

interface DashboardProps {
  user: UserInfo;
  onNavigate: (page: Page) => void;
}

export default function Dashboard({ user, onNavigate }: DashboardProps) {
  const [oauthStatus, setOAuthStatus] = useState<OAuthStatusType | null>(null);

  useEffect(() => {
    getOAuthStatus()
      .then(setOAuthStatus)
      .catch(() => setOAuthStatus(null));
  }, []);

  return (
    <div className="space-y-6">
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

      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        <div className="rounded-lg border bg-card p-6 text-card-foreground shadow-sm">
          <h3 className="font-semibold">Campaigns</h3>
          <p className="mt-2 text-sm text-muted-foreground">
            Create and manage your messaging campaigns.
          </p>
          <div className="mt-4 inline-block rounded bg-muted px-2 py-1 text-xs text-muted-foreground">
            Coming in Phase 4
          </div>
        </div>

        <div className="rounded-lg border bg-card p-6 text-card-foreground shadow-sm">
          <h3 className="font-semibold">Contacts</h3>
          <p className="mt-2 text-sm text-muted-foreground">
            Import and manage your contact list.
          </p>
          <div className="mt-4 inline-block rounded bg-muted px-2 py-1 text-xs text-muted-foreground">
            Coming in Phase 2
          </div>
        </div>

        <div className="rounded-lg border bg-card p-6 text-card-foreground shadow-sm">
          <h3 className="font-semibold">Templates</h3>
          <p className="mt-2 text-sm text-muted-foreground">
            Browse and select ZBS templates.
          </p>
          <div className="mt-4 inline-block rounded bg-muted px-2 py-1 text-xs text-muted-foreground">
            Coming in Phase 3
          </div>
        </div>
      </div>

      <div className="rounded-lg border bg-card p-6 text-card-foreground shadow-sm">
        <h3 className="font-semibold">App Status</h3>
        <div className="mt-2 space-y-1 text-sm text-muted-foreground">
          <p>Version: 0.1.0</p>
          <p>Database: SQLite (local)</p>
          <p className="flex items-center gap-2">
            Zalo OA: <OAuthStatusBadge status={oauthStatus} />
          </p>
        </div>
      </div>
    </div>
  );
}

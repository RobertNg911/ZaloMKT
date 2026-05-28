import type { UserInfo } from "../types/auth";

interface DashboardProps {
  user: UserInfo;
}

export default function Dashboard({ user }: DashboardProps) {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight">
          Welcome, {user.username}
        </h1>
        <p className="text-muted-foreground">
          ZaloMKT dashboard overview
        </p>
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
          <p>Zalo OA: Not connected</p>
        </div>
      </div>
    </div>
  );
}

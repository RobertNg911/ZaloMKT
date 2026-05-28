import OAuthStatus from "../components/OAuthStatus";
import SchedulerLogView from "../components/SchedulerLogView";
import type { UserInfo } from "../types/auth";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../components/ui/card";

interface SettingsProps {
  user: UserInfo;
}

export default function Settings({ user }: SettingsProps) {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight">Settings</h1>
        <p className="text-muted-foreground">
          Manage your account and Zalo OA connection
        </p>
      </div>

      {/* OA Connection */}
      <Card>
        <CardHeader>
          <CardTitle>OA Connection</CardTitle>
          <CardDescription>
            Connect your Zalo Official Account to enable messaging. Tokens are
            encrypted and stored securely.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <OAuthStatus />
        </CardContent>
      </Card>

      {/* Account */}
      <Card>
        <CardHeader>
          <CardTitle>Account</CardTitle>
          <CardDescription>Your account information</CardDescription>
        </CardHeader>
        <CardContent className="space-y-2">
          <div className="grid grid-cols-2 gap-4 text-sm">
            <div>
              <span className="text-muted-foreground">Username</span>
              <p className="font-medium">{user.username}</p>
            </div>
            <div>
              <span className="text-muted-foreground">Role</span>
              <p className="font-medium capitalize">{user.role}</p>
            </div>
            <div>
              <span className="text-muted-foreground">User ID</span>
              <p className="font-medium">{user.id}</p>
            </div>
          </div>
        </CardContent>
      </Card>

      {/* Scheduler Log */}
      <Card>
        <CardHeader>
          <CardTitle>Scheduler Log</CardTitle>
          <CardDescription>
            Background token auto-refresh activity log. The scheduler
            checks token expiry every hour and refreshes if needed.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <SchedulerLogView />
        </CardContent>
      </Card>

      {/* About */}
      <Card>
        <CardHeader>
          <CardTitle>About</CardTitle>
        </CardHeader>
        <CardContent className="space-y-1 text-sm text-muted-foreground">
          <p>ZaloMKT v0.1.0</p>
          <p>Built with Tauri (Rust + React)</p>
          <p>Database: SQLite (local)</p>
        </CardContent>
      </Card>
    </div>
  );
}

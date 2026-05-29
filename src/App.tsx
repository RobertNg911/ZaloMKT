import { useState, useEffect } from "react";
import { isAuthenticated, getUser, getToken, logout as authLogout } from "./lib/auth";
import Login from "./pages/Login";
import Dashboard from "./pages/Dashboard";
import Contacts from "./pages/Contacts";
import Campaigns from "./pages/Campaigns";
import Templates from "./pages/Templates";
import Settings from "./pages/Settings";
import CampaignDetail from "./pages/CampaignDetail";
import Layout, { type Page } from "./components/Layout";
import type { UserInfo } from "./types/auth";

function App() {
  const [user, setUser] = useState<UserInfo | null>(getUser());
  const [loading, setLoading] = useState(true);
  const [currentPage, setCurrentPage] = useState<Page>("dashboard");
  const [detailCampaignId, setDetailCampaignId] = useState<number | null>(null);

  useEffect(() => {
    // On mount, check if session is still valid
    const checkSession = async () => {
      try {
        const token = getToken();
        if (!token) {
          setUser(null);
          setLoading(false);
          return;
        }
        const { invoke } = await import("@tauri-apps/api/core");
        const userInfo = await invoke<UserInfo>("get_current_user", { token });
        setUser(userInfo);
      } catch {
        setUser(null);
      }
      setLoading(false);
    };
    checkSession();
  }, []);

  const handleLogin = (userInfo: UserInfo) => {
    setUser(userInfo);
    setCurrentPage("dashboard");
  };

  const handleLogout = async () => {
    await authLogout();
    setUser(null);
  };

  if (loading) {
    return (
      <div className="flex h-screen items-center justify-center">
        <div className="text-muted-foreground">Loading...</div>
      </div>
    );
  }

  if (!isAuthenticated() || !user) {
    return <Login onLogin={handleLogin} />;
  }

  const renderPage = () => {
    switch (currentPage) {
      case "settings":
        return <Settings user={user} />;
      case "templates":
        return <Templates user={user} />;
      case "contacts":
        return <Contacts user={user} />;
      case "campaigns":
        return <Campaigns user={user} onViewDetail={(id) => { setDetailCampaignId(id); setCurrentPage("campaign_detail"); }} />;
      case "campaign_detail":
        return detailCampaignId ? (
          <CampaignDetail
            campaignId={detailCampaignId}
            onBack={() => { setCurrentPage("campaigns"); setDetailCampaignId(null); }}
          />
        ) : (
          <Campaigns user={user} onViewDetail={(id) => { setDetailCampaignId(id); setCurrentPage("campaign_detail"); }} />
        );
      case "dashboard":
      default:
        return <Dashboard user={user} onNavigate={setCurrentPage} />;
    }
  };

  return (
    <Layout
      user={user}
      onLogout={handleLogout}
      currentPage={currentPage}
      onNavigate={(page) => setCurrentPage(page)}
    >
      {renderPage()}
    </Layout>
  );
}

export default App;

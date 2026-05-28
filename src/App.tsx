import { useState, useEffect } from "react";
import { isAuthenticated, getUser, getToken, logout as authLogout } from "./lib/auth";
import Login from "./pages/Login";
import Dashboard from "./pages/Dashboard";
import Layout from "./components/Layout";
import type { UserInfo } from "./types/auth";

function App() {
  const [user, setUser] = useState<UserInfo | null>(getUser());
  const [loading, setLoading] = useState(true);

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

  return (
    <Layout user={user} onLogout={handleLogout}>
      <Dashboard user={user} />
    </Layout>
  );
}

export default App;

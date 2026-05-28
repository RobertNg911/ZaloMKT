import type { ReactNode } from "react";
import {
  LayoutDashboard,
  Users,
  FileText,
  Send,
  Settings,
  LogOut,
  ChevronLeft,
  ChevronRight,
} from "lucide-react";
import { Button } from "./ui/button";
import type { UserInfo } from "../types/auth";
import { useState } from "react";

export type Page = "dashboard" | "campaigns" | "contacts" | "templates" | "settings";

interface LayoutProps {
  children: ReactNode;
  user: UserInfo;
  onLogout: () => void;
  currentPage: Page;
  onNavigate: (page: Page) => void;
}

interface NavItem {
  label: string;
  icon: ReactNode;
  page: Page;
  disabled?: boolean;
  disabledTooltip?: string;
}

export default function Layout({ children, user, onLogout, currentPage, onNavigate }: LayoutProps) {
  const [collapsed, setCollapsed] = useState(false);

  const navItems: NavItem[] = [
    {
      label: "Dashboard",
      icon: <LayoutDashboard className="h-5 w-5" />,
      page: "dashboard",
    },
    {
      label: "Campaigns",
      icon: <Send className="h-5 w-5" />,
      page: "campaigns",
      disabled: true,
      disabledTooltip: "Coming in Phase 4",
    },
    {
      label: "Contacts",
      icon: <Users className="h-5 w-5" />,
      page: "contacts",
      disabled: true,
      disabledTooltip: "Coming in Phase 2",
    },
    {
      label: "Templates",
      icon: <FileText className="h-5 w-5" />,
      page: "templates",
      disabled: true,
      disabledTooltip: "Coming in Phase 3",
    },
    {
      label: "Settings",
      icon: <Settings className="h-5 w-5" />,
      page: "settings",
    },
  ];

  return (
    <div className="flex h-screen overflow-hidden">
      {/* Sidebar */}
      <aside
        className={`flex flex-col border-r bg-muted/30 transition-all duration-200 ${
          collapsed ? "w-16" : "w-56"
        }`}
      >
        {/* Logo */}
        <div className="flex h-14 items-center border-b px-4">
          {!collapsed && (
            <span className="text-lg font-bold">ZaloMKT</span>
          )}
          <Button
            variant="ghost"
            size="icon"
            className={collapsed ? "mx-auto" : "ml-auto"}
            onClick={() => setCollapsed(!collapsed)}
          >
            {collapsed ? (
              <ChevronRight className="h-4 w-4" />
            ) : (
              <ChevronLeft className="h-4 w-4" />
            )}
          </Button>
        </div>

        {/* Nav items */}
        <nav className="flex-1 space-y-1 p-2">
          {navItems.map((item) => (
            <button
              key={item.label}
              disabled={item.disabled}
              title={item.disabled ? item.disabledTooltip : item.label}
              onClick={() => !item.disabled && onNavigate(item.page)}
              className={`flex w-full items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors ${
                currentPage === item.page
                  ? "bg-primary/10 text-primary font-medium"
                  : item.disabled
                    ? "text-muted-foreground/50 cursor-not-allowed"
                    : "text-muted-foreground hover:bg-accent hover:text-accent-foreground"
              }`}
            >
              {item.icon}
              {!collapsed && (
                <span className="flex-1 text-left">{item.label}</span>
              )}
              {!collapsed && item.disabled && (
                <span className="text-[10px] text-muted-foreground/50">
                  Soon
                </span>
              )}
            </button>
          ))}
        </nav>

        {/* User info + logout */}
        <div className="border-t p-2">
          <div className="mb-2 px-3 text-xs text-muted-foreground">
            {!collapsed && (
              <>
                <div className="font-medium text-sm text-foreground">
                  {user.username}
                </div>
                <div className="capitalize">{user.role}</div>
              </>
            )}
          </div>
          <Button
            variant="ghost"
            size="sm"
            className={`w-full justify-start gap-3 ${collapsed ? "px-3" : "px-3"}`}
            onClick={onLogout}
          >
            <LogOut className="h-4 w-4" />
            {!collapsed && <span>Sign Out</span>}
          </Button>
        </div>
      </aside>

      {/* Main content */}
      <main className="flex-1 overflow-auto">
        <div className="p-6">{children}</div>
      </main>
    </div>
  );
}

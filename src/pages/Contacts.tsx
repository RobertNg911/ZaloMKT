import { useState } from "react";
import type { UserInfo } from "../types/auth";
import { ImportWizard } from "../components/ImportWizard";
import { ContactTable } from "../components/ContactTable";
import { BlacklistPanel } from "../components/BlacklistPanel";

type ContactsTab = "all" | "blacklist";

interface ContactsProps {
  user: UserInfo;
}

export default function Contacts({ user: _user }: ContactsProps) {
  const [activeTab, setActiveTab] = useState<ContactsTab>("all");
  const [showImport, setShowImport] = useState(false);
  const [importResult, setImportResult] = useState<{ imported: number; skipped: number; } | null>(null);

  const handleImportComplete = (imported: number, skipped: number) => {
    setShowImport(false);
    setImportResult({ imported, skipped });
    setTimeout(() => setImportResult(null), 5000);
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Contacts</h1>
          <p className="text-muted-foreground">
            Manage your contact list and blacklist
          </p>
        </div>
        {!showImport && activeTab === "all" && (
          <button
            onClick={() => setShowImport(true)}
            className="inline-flex items-center justify-center rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
          >
            Import Contacts
          </button>
        )}
        {showImport && (
          <button
            onClick={() => setShowImport(false)}
            className="inline-flex items-center justify-center rounded-md border border-input px-4 py-2 text-sm font-medium hover:bg-accent transition-colors"
          >
            Back to List
          </button>
        )}
      </div>

      {importResult && (
        <div className="rounded-lg border border-green-200 bg-green-50 p-4 text-sm text-green-800">
          Import complete: <strong>{importResult.imported}</strong> imported,{" "}
          <strong>{importResult.skipped}</strong> skipped
        </div>
      )}

      <div className="flex border-b">
        <button
          onClick={() => { setActiveTab("all"); setShowImport(false); }}
          className={`px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
            activeTab === "all" && !showImport
              ? "border-primary text-primary"
              : "border-transparent text-muted-foreground hover:text-foreground"
          }`}
        >
          All Contacts
        </button>
        <button
          onClick={() => { setActiveTab("blacklist"); setShowImport(false); }}
          className={`px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
            activeTab === "blacklist"
              ? "border-primary text-primary"
              : "border-transparent text-muted-foreground hover:text-foreground"
          }`}
        >
          Blacklist
        </button>
      </div>

      {showImport ? (
        <ImportWizard onComplete={handleImportComplete} />
      ) : activeTab === "all" ? (
        <ContactTable />
      ) : (
        <BlacklistPanel />
      )}
    </div>
  );
}

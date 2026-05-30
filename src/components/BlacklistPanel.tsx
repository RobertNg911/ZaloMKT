import { useState, useEffect, useCallback } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { getBlacklist, addToBlacklist, removeFromBlacklist, importBlacklistCsv } from "../lib/contacts";
import type { BlacklistEntry } from "../types/contacts";
import { Plus, Trash2, Upload } from "lucide-react";

export function BlacklistPanel() {
  const [entries, setEntries] = useState<BlacklistEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [showAddForm, setShowAddForm] = useState(false);
  const [newPhone, setNewPhone] = useState("");
  const [newReason, setNewReason] = useState("");
  const [error, setError] = useState("");

  const loadBlacklist = useCallback(async () => {
    setLoading(true);
    try {
      const data = await getBlacklist();
      setEntries(data);
    } catch (err) {
      console.error("Failed to load blacklist:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadBlacklist();
  }, [loadBlacklist]);

  const handleAdd = async () => {
    if (!newPhone.trim()) return;
    setError("");
    try {
      await addToBlacklist(newPhone.trim(), newReason.trim() || undefined);
      setNewPhone("");
      setNewReason("");
      setShowAddForm(false);
      loadBlacklist();
    } catch (err) {
      setError(`Failed to add: ${err}`);
    }
  };

  const handleRemove = async (phone: string) => {
    try {
      await removeFromBlacklist(phone);
      loadBlacklist();
    } catch (err) {
      setError(`Failed to remove: ${err}`);
    }
  };

  const handleBulkImport = async () => {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [{ name: "CSV Files", extensions: ["csv"] }]
      });
      if (!selected) return;
      await importBlacklistCsv(selected);
      loadBlacklist();
    } catch (err) {
      setError(`Bulk import failed: ${err}`);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <p className="text-sm text-muted-foreground">
          {entries.length} blacklisted number{entries.length !== 1 ? "s" : ""}
        </p>
        <div className="flex gap-2">
          <button
            onClick={() => setShowAddForm(!showAddForm)}
            className="inline-flex items-center gap-1.5 rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent transition-colors"
          >
            <Plus className="h-4 w-4" />
            Add Number
          </button>
          <button
            onClick={handleBulkImport}
            className="inline-flex items-center gap-1.5 rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent transition-colors"
          >
            <Upload className="h-4 w-4" />
            Import CSV
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-md bg-red-50 p-3 text-sm text-red-700">
          {error}
        </div>
      )}

      {showAddForm && (
        <div className="rounded-md border p-4 space-y-3">
          <h4 className="font-medium text-sm">Add to Blacklist</h4>
          <input
            type="text"
            placeholder="Phone number (e.g., 0912345678)"
            value={newPhone}
            onChange={(e) => setNewPhone(e.target.value)}
            className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          />
          <input
            type="text"
            placeholder="Reason (optional)"
            value={newReason}
            onChange={(e) => setNewReason(e.target.value)}
            className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          />
          <div className="flex justify-end gap-2">
            <button
              onClick={() => { setShowAddForm(false); setNewPhone(""); setNewReason(""); }}
              className="rounded-md border border-input px-3 py-1.5 text-sm font-medium hover:bg-accent transition-colors"
            >
              Cancel
            </button>
            <button
              onClick={handleAdd}
              disabled={!newPhone.trim()}
              className="rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50 transition-colors"
            >
              Add to Blacklist
            </button>
          </div>
        </div>
      )}

      <div className="rounded-md border">
        <table className="w-full text-sm">
          <thead className="bg-muted">
            <tr>
              <th className="px-4 py-3 text-left font-medium">Phone</th>
              <th className="px-4 py-3 text-left font-medium">Name</th>
              <th className="px-4 py-3 text-left font-medium">Reason</th>
              <th className="px-4 py-3 text-left font-medium">Added</th>
              <th className="px-4 py-3 text-right font-medium">Actions</th>
            </tr>
          </thead>
          <tbody>
            {loading ? (
              <tr>
                <td colSpan={5} className="px-4 py-8 text-center text-muted-foreground">
                  Loading...
                </td>
              </tr>
            ) : entries.length === 0 ? (
              <tr>
                <td colSpan={5} className="px-4 py-8 text-center text-muted-foreground">
                  No blacklisted numbers. Add one or import from CSV.
                </td>
              </tr>
            ) : (
              entries.map((entry) => (
                <tr key={entry.id} className="border-t hover:bg-muted/50">
                  <td className="px-4 py-3 font-medium">{entry.phone}</td>
                  <td className="px-4 py-3 text-muted-foreground">{entry.name || "\u2014"}</td>
                  <td className="px-4 py-3 text-muted-foreground">{entry.reason || "\u2014"}</td>
                  <td className="px-4 py-3 text-muted-foreground">{entry.created_at}</td>
                  <td className="px-4 py-3 text-right">
                    <button
                      onClick={() => handleRemove(entry.phone)}
                      className="inline-flex items-center gap-1 text-sm text-red-600 hover:text-red-800 transition-colors"
                      title="Remove from blacklist"
                    >
                      <Trash2 className="h-4 w-4" />
                      Remove
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}

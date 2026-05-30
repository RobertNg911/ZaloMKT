import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { previewImport, confirmImport } from "../lib/contacts";
import type { PreviewData, RowStatus } from "../types/contacts";

interface ImportWizardProps {
  onComplete: (imported: number, skipped: number) => void;
}

type WizardStep = "select" | "preview" | "importing" | "done";

const statusBadge: Record<RowStatus, { label: string; className: string }> = {
  New: { label: "New", className: "bg-green-100 text-green-700" },
  DuplicateDb: { label: "Duplicate (DB)", className: "bg-yellow-100 text-yellow-700" },
  DuplicateFile: { label: "Duplicate (file)", className: "bg-orange-100 text-orange-700" },
  Blacklisted: { label: "Blacklisted", className: "bg-red-100 text-red-700" },
  Invalid: { label: "Invalid", className: "bg-gray-100 text-gray-500" },
};

export function ImportWizard({ onComplete }: ImportWizardProps) {
  const [step, setStep] = useState<WizardStep>("select");
  const [preview, setPreview] = useState<PreviewData | null>(null);
  const [filePath, setFilePath] = useState<string>("");
  const [error, setError] = useState<string>("");
  const [skipDuplicates, setSkipDuplicates] = useState(true);
  const [skipBlacklisted, setSkipBlacklisted] = useState(true);

  const handleSelectFile = async () => {
    try {
      setError("");
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [{
          name: "Contact Files",
          extensions: ["csv", "xlsx", "xls"]
        }]
      });

      if (!selected) return;

      setFilePath(selected);
      setStep("preview");

      const fileName = selected.split(/[\\/]/).pop() || selected;

      const data = await previewImport(selected, fileName);
      setPreview(data);
    } catch (err) {
      setError(`Failed to load file: ${err}`);
      setStep("select");
    }
  };

  const handleConfirmImport = async () => {
    try {
      setStep("importing");
      setError("");

      const fileName = filePath.split(/[\\/]/).pop() || filePath;
      const result = await confirmImport(filePath, fileName, {
        skip_duplicates: skipDuplicates,
        skip_blacklisted: skipBlacklisted,
      });

      setStep("done");
      onComplete(result.imported, result.skipped_duplicates + result.skipped_blacklisted);
    } catch (err) {
      setError(`Import failed: ${err}`);
      setStep("preview");
    }
  };

  const handleReselect = () => {
    setStep("select");
    setPreview(null);
    setFilePath("");
    setError("");
  };

  return (
    <div className="rounded-lg border bg-card p-6">
      <div className="mb-6 flex items-center gap-2 text-sm">
        <span className={step === "select" ? "font-semibold text-primary" : "text-muted-foreground"}>
          1. Select File
        </span>
        <span className="text-muted-foreground">→</span>
        <span className={step === "preview" ? "font-semibold text-primary" : "text-muted-foreground"}>
          2. Preview
        </span>
        <span className="text-muted-foreground">→</span>
        <span className={step === "importing" || step === "done" ? "font-semibold text-primary" : "text-muted-foreground"}>
          3. Import
        </span>
      </div>

      {step === "select" && (
        <div className="space-y-4">
          <h3 className="text-lg font-semibold">Select Contact File</h3>
          <p className="text-sm text-muted-foreground">
            Choose a CSV or Excel (.xlsx, .xls) file containing your contacts.
            The first row should contain column headers.
          </p>

          {error && (
            <div className="rounded-md bg-red-50 p-3 text-sm text-red-700">
              {error}
            </div>
          )}

          <button
            onClick={handleSelectFile}
            className="inline-flex items-center justify-center rounded-md bg-primary px-6 py-3 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
          >
            Browse Files
          </button>
        </div>
      )}

      {step === "preview" && preview && (
        <div className="space-y-4">
          <div className="flex items-center justify-between">
            <h3 className="text-lg font-semibold">Preview: {preview.file_name}</h3>
            <button
              onClick={handleReselect}
              className="text-sm text-muted-foreground hover:text-foreground"
            >
              Choose different file
            </button>
          </div>

          <div className="flex gap-4 text-sm">
            {preview.detected_phone_column && (
              <div>
                <span className="text-muted-foreground">Phone column:</span>{" "}
                <span className="font-medium">{preview.detected_phone_column}</span>
              </div>
            )}
            {preview.detected_name_column && (
              <div>
                <span className="text-muted-foreground">Name column:</span>{" "}
                <span className="font-medium">{preview.detected_name_column}</span>
              </div>
            )}
          </div>

          <div className="grid grid-cols-5 gap-3">
            <div className="rounded-md bg-green-50 p-3 text-center">
              <div className="text-2xl font-bold text-green-700">{preview.stats.new}</div>
              <div className="text-xs text-green-600">New</div>
            </div>
            <div className="rounded-md bg-yellow-50 p-3 text-center">
              <div className="text-2xl font-bold text-yellow-700">{preview.stats.duplicate_db + preview.stats.duplicate_file}</div>
              <div className="text-xs text-yellow-600">Duplicates</div>
            </div>
            <div className="rounded-md bg-red-50 p-3 text-center">
              <div className="text-2xl font-bold text-red-700">{preview.stats.blacklisted}</div>
              <div className="text-xs text-red-600">Blacklisted</div>
            </div>
            <div className="rounded-md bg-gray-50 p-3 text-center">
              <div className="text-2xl font-bold text-gray-500">{preview.stats.invalid}</div>
              <div className="text-xs text-gray-500">Invalid</div>
            </div>
            <div className="rounded-md bg-blue-50 p-3 text-center">
              <div className="text-2xl font-bold text-blue-700">{preview.stats.total}</div>
              <div className="text-xs text-blue-600">Total</div>
            </div>
          </div>

          <div className="flex items-center gap-6 rounded-md border bg-muted/30 p-3">
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={skipDuplicates}
                onChange={(e) => setSkipDuplicates(e.target.checked)}
                className="rounded"
              />
              Skip duplicates
            </label>
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={skipBlacklisted}
                onChange={(e) => setSkipBlacklisted(e.target.checked)}
                className="rounded"
              />
              Skip blacklisted
            </label>
          </div>

          {error && (
            <div className="rounded-md bg-red-50 p-3 text-sm text-red-700">
              {error}
            </div>
          )}

          <div className="max-h-80 overflow-auto rounded-md border">
            <table className="w-full text-sm">
              <thead className="sticky top-0 bg-muted">
                <tr>
                  <th className="px-3 py-2 text-left font-medium">#</th>
                  {preview.headers.slice(0, 5).map((h, i) => (
                    <th key={i} className="px-3 py-2 text-left font-medium">{h}</th>
                  ))}
                  <th className="px-3 py-2 text-left font-medium">Status</th>
                </tr>
              </thead>
              <tbody>
                {preview.rows.slice(0, 50).map((row) => (
                  <tr key={row.row_number} className="border-t hover:bg-muted/50">
                    <td className="px-3 py-1.5 text-muted-foreground">{row.row_number}</td>
                    {row.values.slice(0, 5).map((val, i) => (
                      <td key={i} className="max-w-[200px] truncate px-3 py-1.5">{val || "\u2014"}</td>
                    ))}
                    <td className="px-3 py-1.5">
                      <span className={`inline-block rounded px-2 py-0.5 text-xs font-medium ${statusBadge[row.status]?.className || ""}`}>
                        {statusBadge[row.status]?.label || row.status}
                      </span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {preview.rows.length > 50 && (
              <div className="p-3 text-center text-sm text-muted-foreground">
                Showing first 50 of {preview.rows.length} rows
              </div>
            )}
          </div>

          <div className="flex justify-end gap-3">
            <button
              onClick={handleReselect}
              className="rounded-md border border-input px-4 py-2 text-sm font-medium hover:bg-accent transition-colors"
            >
              Cancel
            </button>
            <button
              onClick={handleConfirmImport}
              className="rounded-md bg-primary px-6 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
            >
              Import {preview.stats.new} Contacts
            </button>
          </div>
        </div>
      )}

      {step === "importing" && (
        <div className="flex flex-col items-center justify-center py-12">
          <div className="mb-4 h-8 w-8 animate-spin rounded-full border-4 border-primary border-t-transparent" />
          <p className="text-muted-foreground">Importing contacts...</p>
        </div>
      )}

      {step === "done" && (
        <div className="py-8 text-center">
          <div className="mx-auto mb-4 flex h-12 w-12 items-center justify-center rounded-full bg-green-100">
            <svg className="h-6 w-6 text-green-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
            </svg>
          </div>
          <h3 className="text-lg font-semibold">Import Complete</h3>
          <p className="mt-1 text-sm text-muted-foreground">
            Your contacts have been imported successfully.
          </p>
        </div>
      )}
    </div>
  );
}

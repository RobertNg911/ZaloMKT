import { useState, useEffect } from "react";
import type { Campaign, CampaignComposeInput, QuotaInfo } from "../types/campaigns";
import { getQuotaInfo } from "../lib/campaigns";
import { Send, X, Loader2, AlertTriangle, Clock, BarChart3 } from "lucide-react";

interface CampaignSendDialogProps {
  campaign: Campaign;
  input: CampaignComposeInput;
  scheduledAt?: string | null;
  timezone?: string | null;
  onConfirm: () => void;
  onCancel: () => void;
}

function formatScheduledDate(dateStr: string, tz: string | null | undefined): string {
  try {
    const d = new Date(dateStr);
    return d.toLocaleString("vi-VN", {
      year: "numeric", month: "2-digit", day: "2-digit",
      hour: "2-digit", minute: "2-digit",
    }) + (tz ? ` (${tz})` : "");
  } catch {
    return dateStr + (tz ? ` (${tz})` : "");
  }
}

export function CampaignSendDialog({ campaign, input, scheduledAt, timezone, onConfirm, onCancel }: CampaignSendDialogProps) {
  const [quotaInfo, setQuotaInfo] = useState<QuotaInfo | null>(null);
  const [loadingQuota, setLoadingQuota] = useState(true);
  const [confirming, setConfirming] = useState(false);
  const isScheduled = !!scheduledAt;

  useEffect(() => {
    getQuotaInfo(input.template_id, campaign.total_contacts)
      .then(info => {
        setQuotaInfo(info);
      })
      .catch(e => {
        console.error("Failed to load quota info", e);
      })
      .finally(() => setLoadingQuota(false));
  }, [input.template_id, campaign.total_contacts]);

  const handleConfirm = () => {
    setConfirming(true);
    onConfirm();
  };

  // Close dialog on backdrop click
  const handleBackdropClick = (e: React.MouseEvent) => {
    if (e.target === e.currentTarget && !confirming) {
      onCancel();
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
      onClick={handleBackdropClick}
    >
      <div className="w-full max-w-lg rounded-xl border bg-white shadow-2xl p-6 space-y-5">
        {/* Header */}
        <div className="flex items-center justify-between">
          <h2 className="text-xl font-semibold">{isScheduled ? "Schedule Campaign" : "Send Campaign"}</h2>
          {!confirming && (
            <button onClick={onCancel} className="p-1 hover:bg-muted rounded-md">
              <X className="h-5 w-5 text-muted-foreground" />
            </button>
          )}
        </div>

        {/* Campaign summary */}
        <div className="space-y-2 text-sm">
          <div className="flex justify-between">
            <span className="text-muted-foreground">Campaign</span>
            <span className="font-medium">{campaign.name}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Template</span>
            <span>{campaign.template_name}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Contact list</span>
            <span>{input.contact_list_date}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Recipients</span>
            <span className="font-medium">{campaign.total_contacts}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Mapped params</span>
            <span>{input.param_mapping.length} of {campaign.total_contacts > 0 ? "all" : "0"}</span>
          </div>
          {isScheduled && scheduledAt && (
            <div className="flex justify-between pt-1 border-t">
              <span className="text-muted-foreground">Scheduled for</span>
              <span className="font-medium text-amber-700">{formatScheduledDate(scheduledAt, timezone)}</span>
            </div>
          )}
        </div>

        {/* Quota info section */}
        <div className="rounded-lg border p-4 space-y-3">
          <div className="flex items-center gap-2 font-medium">
            <BarChart3 className="h-4 w-4 text-muted-foreground" />
            Quota &amp; Cost Estimate
          </div>

          {loadingQuota ? (
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <Loader2 className="h-3 w-3 animate-spin" />
              Loading quota info...
            </div>
          ) : quotaInfo ? (
            <div className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-muted-foreground">Daily quota</span>
                <span>{quotaInfo.daily_quota.toLocaleString()} messages</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Estimated cost</span>
                <span className="font-medium">{quotaInfo.estimated_cost.toLocaleString()} messages</span>
              </div>
              {quotaInfo.remaining !== null && (
                <div className="flex justify-between">
                  <span className="text-muted-foreground">Remaining today</span>
                  <span className={quotaInfo.remaining < quotaInfo.estimated_cost ? "text-amber-600 font-medium" : "text-green-600"}>
                    {quotaInfo.remaining.toLocaleString()}
                  </span>
                </div>
              )}

              {/* Time window indicator */}
              <div className={`flex items-center gap-1.5 pt-2 border-t text-xs ${
                quotaInfo.within_time_window ? "text-green-600" : "text-amber-600"
              }`}>
                <Clock className="h-3 w-3" />
                {quotaInfo.within_time_window
                  ? "Within allowed send time (06:00-22:00 UTC+7) \u2713"
                  : "Outside allowed send time (06:00-22:00 UTC+7). Sending may fail."
                }
              </div>
            </div>
          ) : (
            <p className="text-sm text-amber-600">Could not load quota info. Sending may still proceed.</p>
          )}
        </div>

        {/* Time window warning */}
        {quotaInfo && !quotaInfo.within_time_window && (
          <div className="flex items-start gap-2 rounded-lg border border-amber-200 bg-amber-50 p-3 text-sm text-amber-800">
            <AlertTriangle className="h-4 w-4 mt-0.5 shrink-0" />
            <div>
              <strong>Time window warning:</strong> Zalo only allows sending template messages between
              06:00-22:00 (UTC+7). Campaigns started outside this window will fail.
            </div>
          </div>
        )}

        {/* Daily quota warning */}
        {quotaInfo && quotaInfo.remaining !== null && quotaInfo.remaining < quotaInfo.estimated_cost && (
          <div className="flex items-start gap-2 rounded-lg border border-red-200 bg-red-50 p-3 text-sm text-red-800">
            <AlertTriangle className="h-4 w-4 mt-0.5 shrink-0" />
            <div>
              <strong>Daily quota warning:</strong> Estimated cost ({quotaInfo.estimated_cost}) exceeds
              remaining quota ({quotaInfo.remaining}). Some messages may not be sent.
            </div>
          </div>
        )}

        {/* Actions */}
        <div className="flex items-center justify-end gap-3 pt-2">
          <button
            onClick={onCancel}
            disabled={confirming}
            className="rounded-md border border-input bg-background px-4 py-2 text-sm font-medium hover:bg-accent transition-colors disabled:opacity-50"
          >
            Cancel
          </button>
          <button
            onClick={handleConfirm}
            disabled={confirming || (quotaInfo !== null && !quotaInfo.within_time_window && !isScheduled)}
            className="inline-flex items-center gap-2 rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors disabled:opacity-50"
          >
            {confirming ? (
              <>
                <Loader2 className="h-4 w-4 animate-spin" />
                Starting...
              </>
            ) : (
              <>
                <Send className="h-4 w-4" />
                {isScheduled ? "Schedule Send" : "Send Now"}
              </>
            )}
          </button>
        </div>
      </div>
    </div>
  );
}

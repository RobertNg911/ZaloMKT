import { useState, useEffect, useCallback } from "react";
import type { Campaign, MessageInfo } from "../types/campaigns";
import { getCampaignStatus, getCampaignMessages } from "../lib/campaigns";
import { MessageStatusTable } from "../components/MessageStatusTable";
import { ArrowLeft, Loader2, CheckCircle, XCircle, Send, Clock } from "lucide-react";

interface CampaignDetailProps {
  campaignId: number;
  onBack: () => void;
}

function formatDate(dateStr: string | null): string {
  if (!dateStr) return "-";
  try {
    return new Date(dateStr).toLocaleString("vi-VN");
  } catch {
    return dateStr;
  }
}

export default function CampaignDetail({ campaignId, onBack }: CampaignDetailProps) {
  const [campaign, setCampaign] = useState<Campaign | null>(null);
  const [messages, setMessages] = useState<MessageInfo[]>([]);
  const [loadingCampaign, setLoadingCampaign] = useState(true);
  const [loadingMessages, setLoadingMessages] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const loadData = useCallback(async () => {
    try {
      const [campaignData, messagesData] = await Promise.all([
        getCampaignStatus(campaignId),
        getCampaignMessages(campaignId),
      ]);
      setCampaign(campaignData);
      setMessages(messagesData);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  }, [campaignId]);

  // Initial load
  useEffect(() => {
    setLoadingCampaign(true);
    setLoadingMessages(true);
    loadData().finally(() => {
      setLoadingCampaign(false);
      setLoadingMessages(false);
    });
  }, [loadData]);

  // Poll while campaign is sending
  useEffect(() => {
    if (!campaign || campaign.status !== "sending") return;

    const interval = setInterval(async () => {
      try {
        const [updatedCampaign, updatedMessages] = await Promise.all([
          getCampaignStatus(campaignId),
          getCampaignMessages(campaignId),
        ]);
        setCampaign(updatedCampaign);
        setMessages(updatedMessages);

        if (updatedCampaign.status !== "sending") {
          clearInterval(interval);
        }
      } catch (e) {
        console.error("Poll failed", e);
      }
    }, 2000);

    return () => clearInterval(interval);
  }, [campaign, campaignId]);

  if (error && !campaign) {
    return (
      <div className="space-y-6">
        <button onClick={onBack} className="inline-flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground">
          <ArrowLeft className="h-4 w-4" /> Back to Campaigns
        </button>
        <div className="text-center py-12 text-red-600">Error loading campaign: {error}</div>
      </div>
    );
  }

  const sentCount = campaign?.sent_count ?? 0;
  const deliveredCount = campaign?.delivered_count ?? 0;
  const failedCount = campaign?.failed_count ?? 0;
  const totalCount = campaign?.total_contacts ?? 0;

  return (
    <div className="space-y-6">
      {/* Back button */}
      <button
        onClick={onBack}
        className="inline-flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground transition-colors"
      >
        <ArrowLeft className="h-4 w-4" /> Back to Campaigns
      </button>

      {loadingCampaign ? (
        <div className="text-center text-muted-foreground py-12">Loading campaign...</div>
      ) : campaign ? (
        <>
          {/* Campaign header */}
          <div className="flex items-start justify-between">
            <div>
              <h1 className="text-2xl font-bold tracking-tight">{campaign.name}</h1>
              <p className="text-sm text-muted-foreground mt-1">
                Template: {campaign.template_name || "N/A"}
                {" "}&middot;{" "}
                Created: {formatDate(campaign.created_at)}
              </p>
            </div>
            <div className="flex items-center gap-2">
              {campaign.status === "sending" && (
                <div className="flex items-center gap-1 text-sm text-blue-600 bg-blue-50 px-3 py-1.5 rounded-md">
                  <Loader2 className="h-4 w-4 animate-spin" />
                  Sending...
                </div>
              )}
              <span className={`inline-flex items-center gap-1 px-3 py-1 rounded-full text-xs font-medium border ${
                campaign.status === "completed" ? "bg-green-100 text-green-700 border-green-200" :
                campaign.status === "partial" ? "bg-amber-100 text-amber-700 border-amber-200" :
                campaign.status === "failed" ? "bg-red-100 text-red-700 border-red-200" :
                campaign.status === "sending" ? "bg-blue-100 text-blue-700 border-blue-200" :
                "bg-gray-100 text-gray-700 border-gray-200"
              }`}>
                {campaign.status.charAt(0).toUpperCase() + campaign.status.slice(1)}
              </span>
            </div>
          </div>

          {/* Summary cards */}
          <div className="grid grid-cols-4 gap-4">
            <div className="rounded-lg border p-4">
              <div className="flex items-center gap-2 text-sm text-muted-foreground mb-1">
                <Send className="h-4 w-4" /> Total
              </div>
              <div className="text-2xl font-bold">{totalCount}</div>
            </div>
            <div className="rounded-lg border p-4">
              <div className="flex items-center gap-2 text-sm text-blue-600 mb-1">
                <Clock className="h-4 w-4" /> Sent
              </div>
              <div className="text-2xl font-bold text-blue-600">{sentCount}</div>
            </div>
            <div className="rounded-lg border p-4">
              <div className="flex items-center gap-2 text-sm text-green-600 mb-1">
                <CheckCircle className="h-4 w-4" /> Delivered
              </div>
              <div className="text-2xl font-bold text-green-600">{deliveredCount}</div>
            </div>
            <div className="rounded-lg border p-4">
              <div className="flex items-center gap-2 text-sm text-red-600 mb-1">
                <XCircle className="h-4 w-4" /> Failed
              </div>
              <div className="text-2xl font-bold text-red-600">{failedCount}</div>
            </div>
          </div>

          {/* Progress bar for active campaigns */}
          {campaign.status === "sending" && totalCount > 0 && (
            <div className="h-2 rounded-full bg-blue-100 overflow-hidden">
              <div
                className="h-full rounded-full bg-blue-600 transition-all duration-500"
                style={{
                  width: `${((sentCount + failedCount) / totalCount) * 100}%`,
                }}
              />
            </div>
          )}

          {/* Per-message status table */}
          <div>
            <h2 className="text-lg font-semibold mb-3">Message Status</h2>
            <MessageStatusTable messages={messages} loading={loadingMessages} />
          </div>
        </>
      ) : null}
    </div>
  );
}

import { useState, useEffect, useCallback } from "react";
import type { UserInfo } from "../types/auth";
import type { Campaign, CampaignComposeInput, DraftSaveInput } from "../types/campaigns";
import { composeCampaign, getCampaignList } from "../lib/campaigns";
import { CampaignComposer } from "../components/CampaignComposer";
import { CampaignList } from "../components/CampaignList";
import { CampaignSendDialog } from "../components/CampaignSendDialog";
import { Send, History, Loader2 } from "lucide-react";

interface CampaignsProps { user: UserInfo; onViewDetail?: (campaignId: number) => void; }

type Tab = "compose" | "history";

export default function Campaigns({ user: _user, onViewDetail }: CampaignsProps) {
  const [activeTab, setActiveTab] = useState<Tab>("compose");
  const [campaigns, setCampaigns] = useState<Campaign[]>([]);
  const [loading, setLoading] = useState(true);

  // Send dialog state
  const [showSendDialog, setShowSendDialog] = useState(false);
  const [pendingInput, setPendingInput] = useState<CampaignComposeInput | null>(null);
  const [pendingCampaign, setPendingCampaign] = useState<Campaign | null>(null);
  const [sending, setSending] = useState(false);
  const [sendingCampaignId, setSendingCampaignId] = useState<number | null>(null);

  // Draft resume state
  const [resumeData, setResumeData] = useState<DraftSaveInput | null>(null);

  // Clone dialog state
  const [cloneTarget, setCloneTarget] = useState<Campaign | null>(null);
  const [cloneName, setCloneName] = useState("");
  const [showCloneDialog, setShowCloneDialog] = useState(false);
  const [cloning, setCloning] = useState(false);

  const loadCampaigns = useCallback(async () => {
    try {
      const list = await getCampaignList();
      setCampaigns(list);
    } catch (e) {
      console.error("Failed to load campaigns", e);
    }
  }, []);

  useEffect(() => {
    loadCampaigns().finally(() => setLoading(false));
  }, [loadCampaigns]);

  // Poll campaign status while sending
  useEffect(() => {
    if (!sending || !sendingCampaignId) return;

    const interval = setInterval(async () => {
      try {
        const { getCampaignStatus } = await import("../lib/campaigns");
        const updated = await getCampaignStatus(sendingCampaignId);
        setPendingCampaign(updated);

        // Check if campaign is no longer 'sending'
        if (updated.status !== "sending") {
          setSending(false);
          setSendingCampaignId(null);
          // Refresh list to show updated statuses
          loadCampaigns();
        }
      } catch (e) {
        console.error("Poll failed", e);
      }
    }, 2000);

    return () => clearInterval(interval);
  }, [sending, sendingCampaignId, loadCampaigns]);

  const handleCompose = async (input: CampaignComposeInput) => {
    try {
      const campaign = await composeCampaign(input);
      setPendingInput(input);
      setPendingCampaign(campaign);
      setShowSendDialog(true);
    } catch (e) {
      console.error("Compose failed", e);
      // Show error - could be template missing, no contacts, etc.
      alert(String(e));
    }
  };

  const handleConfirmSend = async () => {
    if (!pendingCampaign) return;
    setSending(true);
    setShowSendDialog(false);
    try {
      const { startSending } = await import("../lib/campaigns");
      await startSending(pendingCampaign.id);
      setSendingCampaignId(pendingCampaign.id);
      // Polling is handled by the useEffect above
    } catch (e) {
      setSending(false);
      alert(String(e));
    }
  };

  const handleCancelSend = () => {
    setShowSendDialog(false);
    setPendingInput(null);
    setPendingCampaign(null);
  };

  const handleSaveDraft = async (input: DraftSaveInput) => {
    try {
      const { saveDraft } = await import("../lib/campaigns");
      await saveDraft(input);
    } catch (e) {
      console.error("Save draft failed", e);
      alert(String(e));
    }
  };

  const handleClone = (campaign: Campaign) => {
    setCloneTarget(campaign);
    setCloneName(`${campaign.name} (Copy)`);
    setShowCloneDialog(true);
  };

  const handleConfirmClone = async () => {
    if (!cloneTarget) return;
    setCloning(true);
    try {
      const { cloneCampaign } = await import("../lib/campaigns");
      const result = await cloneCampaign({
        source_campaign_id: cloneTarget.id,
        new_name: cloneName,
      });
      setShowCloneDialog(false);
      setCloneTarget(null);
      loadCampaigns();
      alert(`Campaign cloned successfully! New campaign has ${result.contact_count} contacts.`);
    } catch (e) {
      alert(String(e));
    } finally {
      setCloning(false);
    }
  };

  const handleResumeDraft = async (campaign: Campaign) => {
    try {
      const { resumeDraft } = await import("../lib/campaigns");
      const data = await resumeDraft(campaign.id);
      const input: DraftSaveInput = {
        name: data.campaign.name,
        campaign_id: data.campaign.id,
        template_id: data.campaign.template_id,
        contact_list_date: data.campaign.contact_list_name,
        scheduled_at: data.campaign.scheduled_at,
        timezone: data.campaign.timezone,
      };
      setResumeData(input);
      setActiveTab("compose");
    } catch (e) {
      alert(String(e));
    }
  };

  const refreshList = () => {
    loadCampaigns();
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Campaigns</h1>
          <p className="text-muted-foreground">
            Compose and send ZBS template messages to your contact lists
          </p>
        </div>
        {sending && pendingCampaign && (
          <div className="flex items-center gap-2 text-sm text-blue-600 bg-blue-50 px-3 py-1.5 rounded-md">
            <Loader2 className="h-4 w-4 animate-spin" />
            Sending: {pendingCampaign.sent_count + pendingCampaign.failed_count} / {pendingCampaign.total_contacts}
          </div>
        )}
      </div>

      {/* Tab bar */}
      <div className="flex border-b">
        <button
          onClick={() => setActiveTab("compose")}
          className={`flex items-center gap-2 px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
            activeTab === "compose"
              ? "border-primary text-primary"
              : "border-transparent text-muted-foreground hover:text-foreground"
          }`}
        >
          <Send className="h-4 w-4" />
          Compose
        </button>
        <button
          onClick={() => { setActiveTab("history"); refreshList(); }}
          className={`flex items-center gap-2 px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
            activeTab === "history"
              ? "border-primary text-primary"
              : "border-transparent text-muted-foreground hover:text-foreground"
          }`}
        >
          <History className="h-4 w-4" />
          History
        </button>
      </div>

      {/* Tab content */}
      {activeTab === "compose" ? (
        <CampaignComposer onCompose={handleCompose} onSaveDraft={handleSaveDraft} initialData={resumeData} />
      ) : (
        loading ? (
          <div className="text-center text-muted-foreground py-12">Loading campaigns...</div>
        ) : (
          <CampaignList campaigns={campaigns} onRefresh={refreshList} onViewDetail={onViewDetail} onClone={handleClone} onResumeDraft={handleResumeDraft} />
        )
      )}

      {/* Send confirmation dialog */}
      {showSendDialog && pendingCampaign && pendingInput && (
        <CampaignSendDialog
          campaign={pendingCampaign}
          input={pendingInput}
          scheduledAt={pendingInput.scheduled_at}
          timezone={pendingInput.timezone}
          onConfirm={handleConfirmSend}
          onCancel={handleCancelSend}
        />
      )}

      {/* Clone campaign dialog */}
      {showCloneDialog && cloneTarget && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50" onClick={() => !cloning && setShowCloneDialog(false)}>
          <div className="bg-white rounded-lg shadow-xl p-6 w-full max-w-md" onClick={e => e.stopPropagation()}>
            <h3 className="text-lg font-semibold mb-4">Clone Campaign</h3>
            <p className="text-sm text-muted-foreground mb-4">
              Create a new campaign based on "{cloneTarget.name}"
            </p>
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium mb-1">New Campaign Name</label>
                <input
                  type="text"
                  value={cloneName}
                  onChange={e => setCloneName(e.target.value)}
                  className="w-full rounded-md border px-3 py-2 text-sm"
                  placeholder="Enter campaign name"
                  autoFocus
                />
              </div>
              <div className="flex justify-end gap-2">
                <button
                  onClick={() => { setShowCloneDialog(false); setCloneTarget(null); }}
                  className="px-4 py-2 text-sm rounded-md border hover:bg-accent"
                  disabled={cloning}
                >
                  Cancel
                </button>
                <button
                  onClick={handleConfirmClone}
                  disabled={!cloneName.trim() || cloning}
                  className="px-4 py-2 text-sm rounded-md bg-primary text-primary-foreground hover:bg-primary/90 disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  {cloning ? "Cloning..." : "Clone Campaign"}
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Sending progress inline */}
      {sending && pendingCampaign && sendingCampaignId && (
        <div className="rounded-lg border border-blue-200 bg-blue-50 p-4 space-y-2">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Loader2 className="h-4 w-4 animate-spin text-blue-600" />
              <span className="font-medium text-blue-800">{pendingCampaign.name}</span>
            </div>
            <span className="text-sm text-blue-600">
              {pendingCampaign.sent_count} sent / {pendingCampaign.failed_count} failed
            </span>
          </div>
          {/* Progress bar */}
          <div className="h-2 rounded-full bg-blue-200 overflow-hidden">
            <div
              className="h-full rounded-full bg-blue-600 transition-all duration-500"
              style={{
                width: pendingCampaign.total_contacts > 0
                  ? `${((pendingCampaign.sent_count + pendingCampaign.failed_count) / pendingCampaign.total_contacts) * 100}%`
                  : "0%",
              }}
            />
          </div>
          <div className="text-xs text-blue-600">
            {pendingCampaign.sent_count + pendingCampaign.failed_count} of {pendingCampaign.total_contacts} processed
            &mdash; status updates every 2s
          </div>
        </div>
      )}
    </div>
  );
}

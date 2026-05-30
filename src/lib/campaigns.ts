import { invokeCommand } from "./api";
import type { Campaign, CampaignComposeInput, QuotaInfo, MessageInfo, CloneCampaignInput, CloneCampaignResult, ResendFailedInput, DraftSaveInput, DraftResumeData } from "../types/campaigns";

export async function composeCampaign(input: CampaignComposeInput): Promise<Campaign> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign>("compose_campaign", { token, input });
}

export async function startSending(campaignId: number): Promise<void> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<void>("start_sending", { token, campaign_id: campaignId });
}

export async function getCampaignStatus(campaignId: number): Promise<Campaign> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign>("get_campaign_status", { token, campaign_id: campaignId });
}

export async function getCampaignList(): Promise<Campaign[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign[]>("get_campaign_list", { token });
}

export async function getQuotaInfo(templateId: number, contactCount: number): Promise<QuotaInfo> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<QuotaInfo>("get_quota_info", { token, template_id: templateId, contact_count: contactCount });
}

export async function getCampaignMessages(campaignId: number): Promise<MessageInfo[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<MessageInfo[]>("get_campaign_messages", { token, campaign_id: campaignId });
}

export async function cloneCampaign(input: CloneCampaignInput): Promise<CloneCampaignResult> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<CloneCampaignResult>("clone_campaign", { token, input });
}

export async function resendFailed(input: ResendFailedInput): Promise<CloneCampaignResult> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<CloneCampaignResult>("resend_failed", { token, input });
}

export async function saveDraft(input: DraftSaveInput): Promise<Campaign> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign>("save_draft", { token, input });
}

export async function getDrafts(): Promise<Campaign[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Campaign[]>("get_drafts", { token });
}

export async function resumeDraft(campaignId: number): Promise<DraftResumeData> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<DraftResumeData>("resume_draft", { token, campaign_id: campaignId });
}

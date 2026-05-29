import { invokeCommand } from "./api";
import type { Campaign, CampaignComposeInput, QuotaInfo, MessageInfo } from "../types/campaigns";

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

export type CampaignStatus = 'draft' | 'sending' | 'completed' | 'partial' | 'failed';

export interface Campaign {
  id: number;
  name: string;
  status: CampaignStatus;
  template_id: number | null;
  template_name: string;
  contact_list_name: string;
  total_contacts: number;
  sent_count: number;
  failed_count: number;
  delivered_count: number;
  started_at: string | null;
  completed_at: string | null;
  scheduled_at: string | null;
  timezone: string | null;
  created_at: string;
  updated_at: string;
}

export interface MessageInfo {
  id: string;
  phone: string;
  status: 'queued' | 'sent' | 'delivered' | 'failed';
  error_message: string | null;
  sent_at: string | null;
  delivered_at: string | null;
}

export interface CampaignComposeInput {
  name: string;
  template_id: number;
  contact_list_date: string;
  param_mapping: ParamMapping[];
  scheduled_at: string | null;
  timezone: string | null;
}

export interface ParamMapping {
  param_name: string;
  column_name: string;
}

export interface QuotaInfo {
  daily_quota: number;
  remaining: number | null;
  estimated_cost: number;
  within_time_window: boolean;
}

export interface CloneCampaignInput {
  source_campaign_id: number;
  new_name: string;
}

export interface CloneCampaignResult {
  new_campaign: Campaign;
  contact_count: number;
}

export interface ResendFailedInput {
  source_campaign_id: number;
  new_name: string;
}

export interface DraftSaveInput {
  campaign_id?: number | null;
  name?: string | null;
  template_id?: number | null;
  contact_list_date?: string | null;
  param_mapping?: ParamMapping[] | null;
  scheduled_at?: string | null;
  timezone?: string | null;
}

export interface DraftResumeData {
  campaign: Campaign;
  partial_state: Record<string, unknown> | null;
}

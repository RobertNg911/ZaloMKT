export interface TemplateParam {
  name: string;
  param_type?: string;
  desc?: string;
  optional?: boolean;
}

export interface Template {
  id: number;
  zalo_template_id: string;
  name: string;
  tag?: 'transaction' | 'cskh' | 'promotion';
  template_type?: string;
  params: TemplateParam[];
  preview_url?: string;
  status?: string;
  is_uid_template?: boolean;
  created_at: string;
}

export interface SyncResult {
  templates_count: number;
  synced_at: string;
}

export interface ContactListInfo {
  name: string;
  contacts_count: number;
  sample_row: string[];
  headers: string[];
}

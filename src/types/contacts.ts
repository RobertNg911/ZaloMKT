export type RowStatus = 'New' | 'DuplicateDb' | 'DuplicateFile' | 'Blacklisted' | 'Invalid';

export interface PreviewRow {
  row_number: number;
  values: string[];
  phone?: string;
  name?: string;
  original_phone?: string;
  status: RowStatus;
  invalid_reason?: string;
}

export interface PreviewData {
  headers: string[];
  rows: PreviewRow[];
  stats: PreviewStats;
  file_name: string;
  detected_phone_column?: string;
  detected_name_column?: string;
}

export interface PreviewStats {
  total: number;
  new: number;
  duplicate_db: number;
  duplicate_file: number;
  blacklisted: number;
  invalid: number;
}

export interface ImportOptions {
  skip_duplicates: boolean;
  skip_blacklisted: boolean;
  phone_column?: string;
  name_column?: string;
}

export interface ImportResult {
  imported: number;
  skipped_duplicates: number;
  skipped_blacklisted: number;
  invalid: number;
  errors: string[];
}

export interface ContactRow {
  id: number;
  phone: string;
  name?: string;
  custom_fields?: string;
  is_blacklisted: boolean;
  blacklist_reason?: string;
  created_at: string;
  updated_at: string;
}

export interface BlacklistEntry {
  id: number;
  phone: string;
  name?: string;
  reason?: string;
  created_at: string;
}

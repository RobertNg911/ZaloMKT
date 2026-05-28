export type ConnectionStatus = 'connected' | 'expiring' | 'expired' | 'disconnected';

export interface OAuthStatus {
  status: ConnectionStatus;
  oa_name?: string;
  oa_id?: string;
  expires_at?: number;
  expires_in_days?: number;
}

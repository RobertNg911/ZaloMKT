import { invoke } from '@tauri-apps/api/core';
import type { OAuthStatus } from '../types/zalo';

export async function connectOA(): Promise<OAuthStatus> {
  return invoke<OAuthStatus>('connect_oa');
}

export async function getOAuthStatus(): Promise<OAuthStatus> {
  return invoke<OAuthStatus>('get_oauth_status');
}

export async function refreshToken(): Promise<OAuthStatus> {
  return invoke<OAuthStatus>('refresh_oauth_token');
}

export async function disconnectOA(): Promise<void> {
  return invoke<void>('disconnect_oa');
}

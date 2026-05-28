import { invokeCommand } from "./api";
import type { LoginResponse, UserInfo } from "../types/auth";

// Session state stored in module-level variable (not localStorage)
// Lost on app close = fresh login required
let currentToken: string | null = null;
let currentUser: UserInfo | null = null;

export async function login(
  username: string,
  password: string,
): Promise<UserInfo> {
  const response = await invokeCommand<LoginResponse>("login", {
    username,
    password,
  });
  currentToken = response.token;
  currentUser = response.user;
  return response.user;
}

export async function logout(): Promise<void> {
  if (currentToken) {
    try {
      await invokeCommand("logout", { token: currentToken });
    } catch {
      // Ignore errors during logout
    }
  }
  currentToken = null;
  currentUser = null;
}

export function getToken(): string | null {
  return currentToken;
}

export function getUser(): UserInfo | null {
  return currentUser;
}

export function isAuthenticated(): boolean {
  return currentToken !== null;
}

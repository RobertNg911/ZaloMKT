import { invokeCommand } from "./api";
import type { Template, SyncResult, ContactListInfo } from "../types/templates";

export async function getTemplates(tag?: string): Promise<Template[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<Template[]>("get_templates", { token, tag });
}

export async function syncTemplates(): Promise<[Template[], SyncResult]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<[Template[], SyncResult]>("sync_templates", { token });
}

export async function getContactLists(): Promise<ContactListInfo[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<ContactListInfo[]>("get_contact_lists", { token });
}

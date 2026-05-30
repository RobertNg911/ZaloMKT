import { invokeCommand } from "./api";
import type { PreviewData, ImportOptions, ImportResult, ContactRow, BlacklistEntry } from "../types/contacts";

export async function previewImport(filePath: string, fileName: string): Promise<PreviewData> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<PreviewData>("preview_import", { token, filePath, fileName });
}

export async function confirmImport(filePath: string, fileName: string, options: ImportOptions): Promise<ImportResult> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<ImportResult>("confirm_import", { token, filePath, fileName, options });
}

export async function getContacts(search?: string, page?: number): Promise<[ContactRow[], number]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<[ContactRow[], number]>("get_contacts", { token, search, page });
}

export async function getBlacklist(): Promise<BlacklistEntry[]> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<BlacklistEntry[]>("get_blacklist", { token });
}

export async function addToBlacklist(phone: string, reason?: string): Promise<void> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<void>("add_to_blacklist", { token, phone, reason });
}

export async function removeFromBlacklist(phone: string): Promise<void> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<void>("remove_from_blacklist", { token, phone });
}

export async function importBlacklistCsv(filePath: string): Promise<ImportResult> {
  const token = (await import("./auth")).getToken();
  return invokeCommand<ImportResult>("import_blacklist_csv", { token, filePath });
}

import { invoke } from "@tauri-apps/api/core";
import type { TranslationKey } from "../i18n";
import { appConfirm, appPrompt } from "./appDialog";

/** Office mother-template extensions (P0). */
export function isOfficeTemplateExt(name: string): boolean {
  const lower = name.toLowerCase();
  return (
    lower.endsWith(".docx") ||
    lower.endsWith(".xlsx") ||
    lower.endsWith(".doc") ||
    lower.endsWith(".xls")
  );
}

export interface TemplateImportResult {
  id: string;
  name: string;
  fileExt: string;
}

type TFn = (key: TranslationKey, params?: Record<string, string | number>) => string;

/**
 * Two-step confirm: desensitization required, then display name.
 * Uses in-app dialogs (window.prompt/confirm are broken in Tauri WebView).
 * Returns null if user cancels either step.
 */
export async function confirmTemplateImport(
  defaultName: string,
  t: TFn
): Promise<string | null> {
  const ok = await appConfirm(t("files.templateDesensitizeConfirm"), {
    title: t("files.saveAsTemplate"),
    confirmLabel: t("files.templateConfirmOk"),
    cancelLabel: t("files.templateConfirmCancel"),
  });
  if (!ok) return null;
  return appPrompt(t("files.templateNamePrompt"), defaultName, {
    title: t("files.templateNamePrompt"),
    required: true,
  });
}

/** Import from workspace-relative path (uploads/documents). */
export async function importTemplateFromWorkspace(
  path: string,
  name: string
): Promise<TemplateImportResult> {
  return invoke<TemplateImportResult>("file_templates_import_from_workspace", {
    path: path.replace(/\\/g, "/"),
    name,
    notes: null,
  });
}

/** Import raw base64 (chat picker before send). */
export async function importTemplateFromBytes(
  name: string,
  fileName: string,
  data: string
): Promise<TemplateImportResult> {
  return invoke<TemplateImportResult>("file_templates_import_bytes", {
    name,
    fileName,
    data,
    notes: null,
  });
}

export async function revealGeneratedFolder(): Promise<void> {
  await invoke("files_reveal", { path: "documents/generated" });
}

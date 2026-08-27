import { appPrompt } from "./appDialog";
import { toast } from "./toast";
import { isNewSessionTitle, useChatStore } from "../store/chatStore";
import type { TranslationKey } from "../i18n";

type TFn = (key: TranslationKey, params?: Record<string, string | number>) => string;

/** Prompt + persist a work-record name. Empty / cancel is a no-op. */
export async function promptRenameWorkRecord(
  path: string,
  currentTitle: string,
  t: TFn
): Promise<void> {
  const initial = isNewSessionTitle(currentTitle) ? "" : currentTitle;
  const name = await appPrompt(t("chat.renameSessionPrompt"), initial, {
    title: t("chat.renameSession"),
    required: true,
  });
  if (!name) return;
  if (Array.from(name).length > 80) {
    toast.error(t("chat.renameSessionTooLong"));
    return;
  }
  try {
    await useChatStore.getState().renameSession(path, name);
    toast.success(t("chat.renameSessionOk"));
  } catch (err) {
    toast.error(String(err instanceof Error ? err.message : err));
  }
}

import { toast } from "./toast";
import { isNewSessionTitle, useChatStore } from "../store/chatStore";
import type { TranslationKey } from "../i18n";
import { shouldConfirmAskTarget } from "./askTarget";
import { confirmWorkTarget } from "./workTarget";

export { shouldConfirmAskTarget };

type TFn = (key: TranslationKey, params?: Record<string, string | number>) => string;

/**
 * Attach a workspace file to the composer.
 * Empty draft: attach immediately.
 * Current thread has messages: choose current vs new vs cancel.
 * Does not close the materials column — chat stays visible beside it.
 */
export async function askWithMaterial(
  relativePath: string,
  t: TFn
): Promise<void> {
  const target = await confirmWorkTarget(t);
  if (!target) return;
  const store = useChatStore.getState();
  await store.attachFromWorkspace(relativePath);
  const after = useChatStore.getState();
  const sess = after.sessions.find((s) => s.id === after.activeSessionId);
  const title =
    sess && !isNewSessionTitle(sess.title) ? sess.title : t("chat.defaultTitle");
  toast.success(t("files.askAttached", { title }));
}

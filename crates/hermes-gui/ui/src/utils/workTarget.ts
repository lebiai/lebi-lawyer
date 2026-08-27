import { appChoose } from "./appDialog";
import { isNewSessionTitle, useChatStore } from "../store/chatStore";
import type { TranslationKey } from "../i18n";
import { shouldConfirmAskTarget } from "./askTarget";

type TFn = (key: TranslationKey, params?: Record<string, string | number>) => string;

export type WorkTarget = "current" | "new";

/**
 * If the current thread already has messages, ask where this work should go.
 * Empty draft returns "current" without a dialog.
 */
export async function confirmWorkTarget(t: TFn): Promise<WorkTarget | null> {
  const store = useChatStore.getState();
  if (!shouldConfirmAskTarget(store.messages.length)) return "current";
  const sess = store.sessions.find((s) => s.id === store.activeSessionId);
  const title =
    sess && !isNewSessionTitle(sess.title)
      ? sess.title
      : t("chat.defaultTitle");
  const choice = await appChoose(t("chat.hangWhereMsg", { title }), {
    title: t("chat.hangWhereTitle"),
    choices: [
      { id: "current", label: t("files.askOnCurrent") },
      { id: "new", label: t("files.askOnNew") },
    ],
    cancelLabel: t("files.dialogCancel"),
  });
  if (choice !== "current" && choice !== "new") return null;
  if (choice === "new") {
    await store.newSession();
  }
  return choice;
}

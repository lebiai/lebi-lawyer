import { useState } from "react";
import { ShieldAlert, Check, Ban, ShieldCheck } from "lucide-react";
import { useChatStore } from "../../store/chatStore";
import { useUiStore } from "../../store/uiStore";
import { Button, Field, fieldControlClass } from "../ui";
import {
  lawyerConfirmDetail,
  lawyerConfirmTitle,
} from "../../utils/confirmCopy";

export function ConfirmModal() {
  const pending = useChatStore((s) => s.pendingConfirm);
  const respondConfirm = useChatStore((s) => s.respondConfirm);
  const [reason, setReason] = useState("");
  const t = useUiStore((s) => s.t);

  if (!pending) return null;

  const handle = (action: "allow" | "alwaysAllow" | "deny") => {
    const r = action === "deny" ? reason : undefined;
    setReason("");
    void respondConfirm(action, r);
  };

  const actionTitle = lawyerConfirmTitle(pending.toolName);
  const detail = lawyerConfirmDetail(pending.toolName, pending.summary);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="confirm-title"
    >
      <div className="w-full max-w-md rounded-lg border border-lebi-line bg-lebi-surface shadow-xl">
        <div className="flex items-start gap-3 px-5 pt-5 pb-3">
          <div className="shrink-0 mt-0.5 text-amber-600">
            <ShieldAlert size={20} />
          </div>
          <div className="flex-1 min-w-0">
            <div
              id="confirm-title"
              className="text-sm font-semibold text-lebi-ink"
            >
              {t("confirm.title")}
            </div>
            <div className="mt-0.5 text-xs text-lebi-ink-muted leading-relaxed">
              {t("confirm.description")}
            </div>
          </div>
        </div>

        <div className="px-5 pb-3 space-y-2">
          <p className="text-sm font-medium text-lebi-ink">{actionTitle}</p>
          <pre className="text-xs whitespace-pre-wrap break-all bg-lebi-paper border border-lebi-line rounded-md px-3 py-2 max-h-40 overflow-y-auto text-lebi-ink font-sans">
            {detail}
          </pre>
        </div>

        <div className="px-5 pb-3">
          <Field label={t("confirm.reason")}>
            <textarea
              value={reason}
              onChange={(e) => setReason(e.target.value)}
              rows={2}
              placeholder={t("confirm.reasonPlaceholder")}
              className={`${fieldControlClass} resize-none text-xs`}
            />
          </Field>
        </div>

        <div className="flex items-center justify-end gap-2 px-5 py-3 border-t border-lebi-line bg-lebi-paper rounded-b-lg">
          <Button variant="secondary" onClick={() => handle("deny")}>
            <Ban size={13} />
            {t("confirm.deny")}
          </Button>
          <Button
            variant="secondary"
            onClick={() => handle("alwaysAllow")}
            title={t("confirm.alwaysAllowTitle")}
          >
            <ShieldCheck size={13} />
            {t("confirm.alwaysAllow")}
          </Button>
          <Button variant="primary" autoFocus onClick={() => handle("allow")}>
            <Check size={13} />
            {t("confirm.allow")}
          </Button>
        </div>
      </div>
    </div>
  );
}

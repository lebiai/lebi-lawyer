import { useState } from "react";
import { useLicenseStore, formatExpiresAt } from "../../store/licenseStore";
import { useUiStore } from "../../store/uiStore";
import { Button, fieldControlClass } from "../ui";
import { toast } from "../../utils/toast";
import type { TranslationKey } from "../../i18n";

const ERR_KEYS: Record<string, TranslationKey> = {
  license_invalid_format: "license.err.invalid",
  license_bad_signature: "license.err.invalid",
  license_wrong_product: "license.err.wrongProduct",
  license_expired: "license.err.expired",
  license_older: "license.err.older",
  license_same: "license.err.same",
};

export function LicenseForm({
  onSuccess,
  autoFocus,
}: {
  onSuccess?: () => void;
  autoFocus?: boolean;
}) {
  const t = useUiStore((s) => s.t);
  const language = useUiStore((s) => s.language);
  const applyToken = useLicenseStore((s) => s.applyToken);
  const [token, setToken] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = async () => {
    const raw = token.trim();
    if (!raw) {
      setError(t("license.err.empty"));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const st = await applyToken(raw);
      setToken("");
      toast.success(
        t("license.successUntil", {
          date: formatExpiresAt(st.expiresAt, language),
        })
      );
      onSuccess?.();
    } catch (e) {
      const code = String(e);
      const key = ERR_KEYS[code];
      setError(key ? t(key) : t("license.err.generic"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-3">
      <label className="block text-xs uppercase tracking-wide text-lebi-ink-muted">
        {t("license.codeLabel")}
      </label>
      <textarea
        value={token}
        onChange={(e) => setToken(e.target.value)}
        rows={4}
        placeholder={t("license.codePlaceholder")}
        className={`${fieldControlClass} resize-y font-mono text-xs`}
        spellCheck={false}
        autoComplete="off"
        autoFocus={autoFocus}
      />
      {error && <p className="text-sm text-red-600">{error}</p>}
      <Button onClick={() => void submit()} disabled={busy}>
        {busy ? t("license.applying") : t("license.apply")}
      </Button>
    </div>
  );
}

export function LicenseBuyHint() {
  const t = useUiStore((s) => s.t);
  const wechat = useLicenseStore((s) => s.status?.wechat) ?? "iodine001";

  const copyWechat = async () => {
    try {
      await navigator.clipboard.writeText(wechat);
      toast.success(t("license.wechatCopied"));
    } catch {
      toast.info(wechat);
    }
  };

  return (
    <div className="rounded-lg border border-lebi-line bg-lebi-paper p-3 space-y-2">
      <p className="text-sm font-medium text-lebi-ink">{t("license.buyTitle")}</p>
      <p className="text-xs text-lebi-ink-muted leading-relaxed">{t("license.buyHint")}</p>
      <div className="flex items-center gap-2 flex-wrap">
        <code className="text-sm font-semibold px-2 py-1 rounded-md bg-lebi-surface border border-lebi-line">
          {wechat}
        </code>
        <Button variant="secondary" onClick={() => void copyWechat()}>
          {t("license.copyWechat")}
        </Button>
      </div>
    </div>
  );
}

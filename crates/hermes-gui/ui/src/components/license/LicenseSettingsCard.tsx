import { useState } from "react";
import {
  useLicenseStore,
  formatExpiresAt,
  formatRemaining,
} from "../../store/licenseStore";
import { useUiStore } from "../../store/uiStore";
import { Button } from "../ui";
import { LicenseBuyHint, LicenseForm } from "./LicenseForm";

export function LicenseSettingsCard() {
  const t = useUiStore((s) => s.t);
  const language = useUiStore((s) => s.language);
  const status = useLicenseStore((s) => s.status);
  const [pasteOpen, setPasteOpen] = useState(false);

  if (!status) return null;

  const isLocked = status.phase === "locked";
  const isTrial = status.onTrial && !isLocked;
  const isLicensed = status.phase === "licensed";
  const isExpiring = status.urgency === "expiring" && !isLocked;
  const mustPaste = isLocked || isExpiring;
  const showPaste = mustPaste || pasteOpen;

  const statusLabel = isLocked
    ? t("license.statusLocked")
    : isTrial
      ? t("license.statusTrial")
      : t("license.statusLicensed");

  const hint =
    isLicensed && !isExpiring
      ? t("license.settingsHintLicensed")
      : isTrial
        ? t("license.settingsHintTrial")
        : t("license.settingsHint");

  return (
    <section className="space-y-3">
      <h3 className="text-xs font-medium text-lebi-ink-muted uppercase tracking-wide">
        {t("license.settingsTitle")}
      </h3>
      <p className="text-xs text-lebi-ink-muted leading-relaxed">{hint}</p>

      <div className="flex items-center justify-between gap-2 flex-wrap">
        <span
          className={`text-xs font-semibold px-2 py-0.5 rounded-md ${
            isLocked
              ? "bg-red-100 text-red-800"
              : isExpiring || isTrial
                ? "bg-amber-100 text-amber-900"
                : "bg-emerald-100 text-emerald-900"
          }`}
        >
          {statusLabel}
        </span>
        <span className="text-sm text-lebi-ink">
          {status.expiresAt
            ? t("license.until", {
                date: formatExpiresAt(status.expiresAt, language),
              })
            : "—"}
        </span>
      </div>
      {!isLocked && (
        <p className="text-[11px] text-lebi-ink-muted">
          {formatRemaining(status.remainingSecs, t as (k: string, p?: Record<string, string | number>) => string)}
        </p>
      )}

      {isLicensed && !isExpiring && !showPaste && (
        <div className="flex flex-wrap items-center gap-2">
          <p className="text-xs text-lebi-ink-muted flex-1 min-w-[10rem]">
            {t("license.activeQuiet")}
          </p>
          <Button variant="secondary" onClick={() => setPasteOpen(true)}>
            {t("license.showRenew")}
          </Button>
        </div>
      )}

      {isTrial && !isExpiring && !showPaste && (
        <div className="space-y-3">
          <LicenseBuyHint />
          <Button variant="secondary" onClick={() => setPasteOpen(true)}>
            {t("license.iHaveCode")}
          </Button>
        </div>
      )}

      {showPaste && (
        <div className="space-y-3 border-t border-lebi-line pt-3">
          {!mustPaste && (
            <div className="flex justify-end">
              <button
                type="button"
                className="text-xs text-lebi-ink-muted hover:text-lebi-ink"
                onClick={() => setPasteOpen(false)}
              >
                {t("license.hideRenew")}
              </button>
            </div>
          )}
          <LicenseBuyHint />
          <LicenseForm
            autoFocus={mustPaste || pasteOpen}
            onSuccess={() => {
              if (!mustPaste) setPasteOpen(false);
            }}
          />
        </div>
      )}
    </section>
  );
}

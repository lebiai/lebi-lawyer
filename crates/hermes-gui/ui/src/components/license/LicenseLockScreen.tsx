import { useUiStore } from "../../store/uiStore";
import { LicenseBuyHint, LicenseForm } from "./LicenseForm";
import { useLicenseStore } from "../../store/licenseStore";

export function LicenseLockScreen() {
  const t = useUiStore((s) => s.t);
  const status = useLicenseStore((s) => s.status);
  const refresh = useLicenseStore((s) => s.refresh);

  if (!status?.showFullLock) return null;

  return (
    <div
      className="fixed inset-0 z-[200] flex items-center justify-center p-6 bg-lebi-paper"
      role="dialog"
      aria-modal="true"
      aria-labelledby="license-lock-title"
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
        }
      }}
    >
      <div className="w-full max-w-md space-y-6">
        <div className="flex flex-col items-center text-center space-y-3">
          <img
            src="./app-logo.png"
            alt={t("app.brand")}
            className="h-14 w-14 rounded-lg object-cover ring-1 ring-lebi-line"
          />
          <div>
            <h1
              id="license-lock-title"
              className="text-xl font-semibold tracking-tight text-lebi-ink"
            >
              {t("app.brand")}
            </h1>
            <p className="mt-1 text-sm text-lebi-ink-muted">{t("app.brandSub")}</p>
          </div>
          <div className="space-y-1 pt-2">
            <p className="text-base font-medium text-lebi-ink">{t("license.lockTitle")}</p>
            <p className="text-sm text-lebi-ink-muted leading-relaxed max-w-sm">
              {t("license.lockBody")}
            </p>
          </div>
        </div>

        <div className="rounded-lg border border-lebi-line bg-lebi-surface p-5 shadow-sm space-y-4">
          <LicenseBuyHint />
          <LicenseForm
            autoFocus
            onSuccess={() => {
              void refresh();
            }}
          />
        </div>
      </div>
    </div>
  );
}

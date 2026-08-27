import type { SourceKind } from "../../utils/sourceTags";
import type { TranslationKey } from "../../i18n";

const KIND_KEY: Record<SourceKind, TranslationKey> = {
  case: "source.case",
  statute: "source.statute",
  experience: "source.experience",
  web: "source.web",
  ai: "source.ai",
};

const KIND_CLASS: Record<SourceKind, string> = {
  case: "bg-sky-50 text-sky-800 border-sky-200 dark:bg-sky-950/40 dark:text-sky-200 dark:border-sky-800",
  statute:
    "bg-indigo-50 text-indigo-800 border-indigo-200 dark:bg-indigo-950/40 dark:text-indigo-200 dark:border-indigo-800",
  experience:
    "bg-emerald-50 text-emerald-800 border-emerald-200 dark:bg-emerald-950/40 dark:text-emerald-200 dark:border-emerald-800",
  web: "bg-amber-50 text-amber-900 border-amber-200 dark:bg-amber-950/40 dark:text-amber-100 dark:border-amber-800",
  ai: "bg-gray-100 text-gray-700 border-gray-200 dark:bg-gray-800 dark:text-gray-300 dark:border-gray-700",
};

export function SourceStrip({
  kinds,
  showDisclaimer,
  t,
  onKindClick,
}: {
  kinds: SourceKind[];
  showDisclaimer?: boolean;
  t: (key: TranslationKey) => string;
  onKindClick?: (kind: SourceKind) => void;
}) {
  if (kinds.length === 0 && !showDisclaimer) return null;

  return (
    <div className="space-y-1.5">
      {kinds.length > 0 && (
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-[11px] text-gray-500 dark:text-gray-400 shrink-0">
            {t("source.stripTitle")}
          </span>
          {kinds.map((k) => {
            const cls = `inline-flex items-center px-1.5 py-0.5 rounded-md border text-[11px] font-medium ${KIND_CLASS[k]}`;
            if (!onKindClick) {
              return (
                <span key={k} className={cls}>
                  {t(KIND_KEY[k])}
                </span>
              );
            }
            return (
              <button
                key={k}
                type="button"
                className={`${cls} hover:opacity-90`}
                title={t("source.jumpHint")}
                onClick={() => onKindClick(k)}
              >
                {t(KIND_KEY[k])}
              </button>
            );
          })}
        </div>
      )}
      {showDisclaimer && (
        <p className="text-[11px] leading-relaxed text-gray-500 dark:text-gray-400">
          {t("source.disclaimer")}
        </p>
      )}
    </div>
  );
}

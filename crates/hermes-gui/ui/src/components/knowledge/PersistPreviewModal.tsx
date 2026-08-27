/**
 * U3: Lawyer-friendly confirm dialog before writing experience cards.
 * Card list + Chinese type badges; body collapsed by default.
 */

import { useMemo, useState } from "react";
import { Check, ChevronDown, ChevronRight, X } from "lucide-react";
import { Button, fieldControlClass } from "../ui";
import type { useUiStore } from "../../store/uiStore";

export interface PersistDraft {
  entryType: string;
  title: string;
  content: string;
  summary: string;
  sourceRef: string;
  tags: string[];
  selected: boolean;
  alreadyExists?: boolean;
}

export interface PersistPreview {
  caseNumber: string;
  drafts: PersistDraft[];
  note: string;
}

type TFn = ReturnType<typeof useUiStore.getState>["t"];

interface Props {
  preview: PersistPreview;
  busy: boolean;
  onChange: (p: PersistPreview) => void;
  onCancel: () => void;
  onConfirm: () => void;
  t: TFn;
}

const TYPE_STYLE: Record<
  string,
  { badge: string; border: string }
> = {
  case: {
    badge: "bg-blue-100 text-blue-800 dark:bg-blue-900/50 dark:text-blue-200",
    border: "border-blue-200 dark:border-blue-800",
  },
  rule: {
    badge: "bg-violet-100 text-violet-800 dark:bg-violet-900/50 dark:text-violet-200",
    border: "border-violet-200 dark:border-violet-800",
  },
  strategy: {
    badge: "bg-emerald-100 text-emerald-800 dark:bg-emerald-900/50 dark:text-emerald-200",
    border: "border-emerald-200 dark:border-emerald-800",
  },
  evidence: {
    badge: "bg-amber-100 text-amber-900 dark:bg-amber-900/40 dark:text-amber-200",
    border: "border-amber-200 dark:border-amber-800",
  },
  playbook: {
    badge: "bg-indigo-100 text-indigo-800 dark:bg-indigo-900/50 dark:text-indigo-200",
    border: "border-indigo-200 dark:border-indigo-800",
  },
};

function typeLabel(entryType: string, t: TFn): string {
  switch (entryType) {
    case "case":
      return t("kb.type.case");
    case "rule":
      return t("kb.type.rule");
    case "strategy":
      return t("kb.type.strategy");
    case "evidence":
      return t("kb.type.evidence");
    case "playbook":
      return t("kb.type.playbook");
    case "risk":
      return t("kb.type.risk");
    default:
      return entryType;
  }
}

export function PersistPreviewModal({
  preview,
  busy,
  onChange,
  onCancel,
  onConfirm,
  t,
}: Props) {
  const [expanded, setExpanded] = useState<Record<number, boolean>>({});
  const selectedCount = useMemo(
    () => preview.drafts.filter((d) => d.selected).length,
    [preview.drafts]
  );

  const setDraft = (i: number, patch: Partial<PersistDraft>) => {
    const drafts = preview.drafts.map((d, idx) =>
      idx === i ? { ...d, ...patch } : d
    );
    onChange({ ...preview, drafts });
  };

  const toggleAll = (selected: boolean) => {
    onChange({
      ...preview,
      drafts: preview.drafts.map((d) => ({ ...d, selected })),
    });
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-3 sm:p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="kb-persist-title"
    >
      <div className="w-full max-w-xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-gray-900 border border-gray-200 dark:border-gray-700 shadow-2xl overflow-hidden">
        {/* Header */}
        <div className="shrink-0 px-4 pt-4 pb-3 border-b border-gray-100 dark:border-gray-800 space-y-2">
          <div className="flex items-start justify-between gap-2">
            <div className="min-w-0">
              <h3
                id="kb-persist-title"
                className="text-base font-semibold text-gray-900 dark:text-gray-50"
              >
                {t("kb.previewTitle")}
              </h3>
              <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">
                {t("kb.caseNo").replace("{n}", preview.caseNumber || "—")}
                {" · "}
                {t("kb.willWrite")
                  .replace("{n}", String(selectedCount))
                  .replace("{total}", String(preview.drafts.length))}
              </p>
            </div>
            <Button
              variant="ghost"
              size="icon"
              onClick={onCancel}
              disabled={busy}
              aria-label={t("kb.cancel")}
            >
              <X size={18} />
            </Button>
          </div>
          <p className="text-[11px] leading-relaxed text-gray-600 dark:text-gray-300 bg-gray-50 dark:bg-gray-800/60 rounded-lg px-2.5 py-2">
            {t("kb.lawyerHint")}
          </p>
          {preview.note && (
            <p className="text-[11px] text-gray-500 dark:text-gray-400 leading-relaxed">
              {preview.note}
            </p>
          )}
          <div className="flex flex-wrap gap-2 text-[11px]">
            <button
              type="button"
              className="text-emerald-700 dark:text-emerald-400 hover:underline"
              onClick={() => toggleAll(true)}
            >
              {t("kb.selectAll")}
            </button>
            <span className="text-gray-300">|</span>
            <button
              type="button"
              className="text-gray-500 hover:underline"
              onClick={() => toggleAll(false)}
            >
              {t("kb.selectNone")}
            </button>
          </div>
        </div>

        {/* Card list */}
        <div className="flex-1 min-h-0 overflow-y-auto px-4 py-3 space-y-2.5">
          {preview.drafts.map((d, i) => {
            const style = TYPE_STYLE[d.entryType] ?? {
              badge: "bg-gray-100 text-gray-700 dark:bg-gray-800 dark:text-gray-200",
              border: "border-gray-200 dark:border-gray-700",
            };
            const open = !!expanded[i];
            return (
              <div
                key={`${d.entryType}-${d.sourceRef}-${i}`}
                className={`rounded-xl border ${style.border} ${
                  d.selected
                    ? "bg-white dark:bg-gray-900/80"
                    : "bg-gray-50/80 dark:bg-gray-900/40 opacity-75"
                } transition-opacity`}
              >
                <div className="p-3 space-y-2">
                  <div className="flex items-start gap-2.5">
                    <input
                      type="checkbox"
                      className="mt-1 rounded border-gray-300 text-emerald-600 focus:ring-emerald-500"
                      checked={d.selected}
                      onChange={(e) => setDraft(i, { selected: e.target.checked })}
                      aria-label={typeLabel(d.entryType, t)}
                    />
                    <div className="flex-1 min-w-0 space-y-1.5">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span
                          className={`text-[10px] font-medium px-1.5 py-0.5 rounded-md ${style.badge}`}
                        >
                          {typeLabel(d.entryType, t)}
                        </span>
                        {d.alreadyExists && (
                          <span className="text-[10px] px-1.5 py-0.5 rounded-md bg-amber-100 dark:bg-amber-900/40 text-amber-800 dark:text-amber-200">
                            {t("kb.willUpdate")}
                          </span>
                        )}
                      </div>
                      <input
                        className="w-full text-sm font-medium rounded-md border border-transparent hover:border-gray-200 dark:hover:border-gray-600 focus:border-emerald-400 focus:ring-1 focus:ring-emerald-400 bg-transparent px-1 py-0.5 text-gray-900 dark:text-gray-100"
                        value={d.title}
                        onChange={(e) => setDraft(i, { title: e.target.value })}
                        disabled={!d.selected}
                      />
                      <textarea
                        rows={2}
                        className={`${fieldControlClass} text-xs resize-y leading-relaxed`}
                        value={d.summary}
                        onChange={(e) => setDraft(i, { summary: e.target.value })}
                        placeholder={t("kb.summaryPlaceholder")}
                        disabled={!d.selected}
                      />
                    </div>
                  </div>

                  <button
                    type="button"
                    className="flex items-center gap-1 text-[11px] text-gray-500 hover:text-gray-800 dark:hover:text-gray-200 pl-7"
                    onClick={() =>
                      setExpanded((prev) => ({ ...prev, [i]: !prev[i] }))
                    }
                  >
                    {open ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                    {open ? t("kb.collapseBody") : t("kb.expandBody")}
                  </button>

                  {open && (
                    <div className="pl-7 space-y-1">
                      <label className="block text-[10px] text-gray-400">
                        {t("kb.fieldBody")}
                      </label>
                      <textarea
                        rows={8}
                        className={`${fieldControlClass} text-xs resize-y leading-relaxed`}
                        value={d.content}
                        onChange={(e) => setDraft(i, { content: e.target.value })}
                        disabled={!d.selected}
                      />
                      {d.sourceRef && (
                        <p className="text-[10px] text-gray-400 truncate" title={d.sourceRef}>
                          {t("kb.sourceRef").replace("{ref}", d.sourceRef)}
                        </p>
                      )}
                    </div>
                  )}
                </div>
              </div>
            );
          })}
        </div>

        {/* Footer */}
        <div className="shrink-0 px-4 py-3 border-t border-gray-100 dark:border-gray-800 flex flex-wrap items-center justify-between gap-2 bg-gray-50/80 dark:bg-gray-900/80">
          <p className="text-[11px] text-gray-500">
            {selectedCount > 0
              ? t("kb.selectedHint").replace("{n}", String(selectedCount))
              : t("kb.needSelect")}
          </p>
          <div className="flex gap-2">
            <Button variant="secondary" onClick={onCancel} disabled={busy}>
              {t("kb.cancel")}
            </Button>
            <Button
              variant="primary"
              onClick={onConfirm}
              disabled={busy || selectedCount === 0}
            >
              <Check size={14} />
              {busy
                ? t("kb.persisting")
                : t("kb.confirmN").replace("{n}", String(selectedCount))}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}

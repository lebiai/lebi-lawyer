/**
 * U4: Lawyer-facing「办案经验库」— clear IA, no noise when empty.
 */

import {
  useCallback,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  BookOpen,
  Check,
  Layers,
  RefreshCw,
  Search,
  X,
} from "lucide-react";
import { useUiStore } from "../../store/uiStore";
import { toast } from "../../utils/toast";
import { Button } from "../ui";

interface KnowledgeItem {
  id: string;
  entryType: string;
  title: string;
  summary: string;
  sourceRef: string;
  tags: string[];
  createdAt: string;
}

interface PlaybookSuggestion {
  matterKey: string;
  displayName: string;
  nSamples: number;
  sampleCaseNos: string[];
  patternTags: string[];
  draftTitle: string;
  draftSummary: string;
  draftContent: string;
  canSayUsual: boolean;
  alreadySaved: boolean;
}

type TypeFilter =
  | "all"
  | "strategy"
  | "rule"
  | "case"
  | "evidence"
  | "playbook";

const FILTERS: TypeFilter[] = [
  "all",
  "strategy",
  "rule",
  "case",
  "evidence",
  "playbook",
];

function typeLabel(
  entryType: string,
  t: ReturnType<typeof useUiStore.getState>["t"]
): string {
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

function typeBadgeClass(entryType: string): string {
  switch (entryType) {
    case "case":
      return "bg-blue-100 text-blue-800 dark:bg-blue-900/50 dark:text-blue-200";
    case "rule":
      return "bg-violet-100 text-violet-800 dark:bg-violet-900/50 dark:text-violet-200";
    case "strategy":
      return "bg-emerald-100 text-emerald-800 dark:bg-emerald-900/50 dark:text-emerald-200";
    case "evidence":
      return "bg-amber-100 text-amber-900 dark:bg-amber-900/40 dark:text-amber-200";
    case "playbook":
      return "bg-indigo-100 text-indigo-800 dark:bg-indigo-900/50 dark:text-indigo-200";
    default:
      return "bg-gray-100 text-gray-700 dark:bg-gray-800 dark:text-gray-200";
  }
}

function cardBorderClass(entryType: string): string {
  switch (entryType) {
    case "playbook":
      return "border-indigo-200 dark:border-indigo-800";
    case "strategy":
      return "border-emerald-200 dark:border-emerald-800";
    case "evidence":
      return "border-amber-200 dark:border-amber-800";
    case "rule":
      return "border-violet-200 dark:border-violet-800";
    case "case":
      return "border-blue-200 dark:border-blue-800";
    default:
      return "border-lebi-line";
  }
}

export function ExperienceLibraryTab() {
  const t = useUiStore((s) => s.t);
  const [items, setItems] = useState<KnowledgeItem[]>([]);
  const [suggestions, setSuggestions] = useState<PlaybookSuggestion[]>([]);
  const [savedPlaybooks, setSavedPlaybooks] = useState<KnowledgeItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [query, setQuery] = useState("");
  const [typeFilter, setTypeFilter] = useState<TypeFilter>("all");
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [preview, setPreview] = useState<PlaybookSuggestion | null>(null);
  const [expandedId, setExpandedId] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const [list, sug, saved] = await Promise.all([
        invoke<KnowledgeItem[]>("list_knowledge"),
        invoke<PlaybookSuggestion[]>("playbook_list_suggestions").catch(
          () => [] as PlaybookSuggestion[]
        ),
        invoke<KnowledgeItem[]>("playbook_list_saved").catch(
          () => [] as KnowledgeItem[]
        ),
      ]);
      setItems(list);
      setSuggestions(sug);
      setSavedPlaybooks(saved);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return items.filter((item) => {
      if (typeFilter !== "all" && item.entryType !== typeFilter) return false;
      if (!q) return true;
      return (
        item.title.toLowerCase().includes(q) ||
        item.summary.toLowerCase().includes(q) ||
        item.sourceRef.toLowerCase().includes(q) ||
        item.tags.some((tag) => tag.toLowerCase().includes(q))
      );
    });
  }, [items, query, typeFilter]);

  const isEmptyLibrary = items.length === 0 && savedPlaybooks.length === 0;

  const confirmPlaybook = async (s: PlaybookSuggestion) => {
    setBusyKey(s.matterKey);
    try {
      await invoke("playbook_confirm", {
        args: {
          matterKey: s.matterKey,
          draftTitle: s.draftTitle,
          draftSummary: s.draftSummary,
          draftContent: s.draftContent,
          sampleCaseNos: s.sampleCaseNos,
          patternTags: s.patternTags,
        },
      });
      toast.success(t("playbook.saved"));
      setPreview(null);
      await refresh();
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusyKey(null);
    }
  };

  const handleDelete = async (id: string) => {
    try {
      await invoke("delete_knowledge", { id });
      toast.success(t("expLib.deleted"));
      await refresh();
    } catch (e) {
      toast.error(String(e));
    }
  };

  return (
    <div className="flex-1 flex flex-col min-h-0">
      {/* Toolbar */}
      <div className="shrink-0 px-4 py-2.5 border-b border-lebi-line space-y-2">
        <div className="flex items-center gap-2">
          <div className="relative flex-1 min-w-0">
            <Search
              size={13}
              className="absolute left-2.5 top-1/2 -translate-y-1/2 text-lebi-ink-muted"
            />
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              className="w-full pl-8 pr-2 py-1.5 text-sm rounded-lg border border-lebi-line bg-lebi-surface"
              placeholder={t("expLib.search")}
            />
          </div>
          <button
            type="button"
            onClick={() => void refresh()}
            disabled={loading}
            className="inline-flex items-center gap-1 text-xs px-2.5 py-1.5 rounded-lg border border-lebi-line hover:bg-lebi-paper disabled:opacity-50"
          >
            <RefreshCw size={13} className={loading ? "animate-spin" : ""} />
            {t("playbook.refresh")}
          </button>
        </div>
        <div className="flex flex-wrap gap-1.5">
          {FILTERS.map((f) => {
            const active = typeFilter === f;
            const label =
              f === "all"
                ? t("expLib.filterAll")
                : typeLabel(f, t);
            return (
              <button
                key={f}
                type="button"
                onClick={() => setTypeFilter(f)}
                className={`text-[11px] px-2 py-1 rounded-full border transition-colors ${
                  active
                    ? "bg-lebi-primary border-lebi-primary text-white"
                    : "border-lebi-line text-lebi-ink-muted hover:bg-lebi-paper"
                }`}
              >
                {label}
              </button>
            );
          })}
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-5">
        {loading && items.length === 0 ? (
          <p className="text-sm text-lebi-ink-muted text-center py-10">
            {t("expLib.loading")}
          </p>
        ) : isEmptyLibrary ? (
          <EmptyGuide t={t} />
        ) : (
          <>
            {/* Saved playbooks — only if any */}
            {savedPlaybooks.length > 0 && (
              <section className="space-y-2">
                <SectionHead
                  icon={
                    <Layers
                      size={15}
                      className="text-indigo-600 dark:text-indigo-400"
                    />
                  }
                  title={t("playbook.savedList")}
                  count={savedPlaybooks.length}
                />
                <div className="space-y-2">
                  {savedPlaybooks.map((item) => (
                    <article
                      key={item.id}
                      className="p-3 rounded-lg border border-lebi-line bg-lebi-paper space-y-1"
                    >
                      <div className="flex items-start gap-2">
                        <span
                          className={`text-[10px] font-medium px-1.5 py-0.5 rounded-md shrink-0 ${typeBadgeClass("playbook")}`}
                        >
                          {typeLabel("playbook", t)}
                        </span>
                        <div className="min-w-0 flex-1">
                          <p className="text-sm font-medium text-lebi-ink">
                            {item.title}
                          </p>
                          {item.summary && (
                            <p className="text-xs text-lebi-ink-muted mt-0.5 line-clamp-2">
                              {item.summary}
                            </p>
                          )}
                        </div>
                      </div>
                    </article>
                  ))}
                </div>
              </section>
            )}

            {/* Suggest playbooks — only if any */}
            {suggestions.length > 0 && (
              <section className="space-y-2">
                <SectionHead
                  icon={
                    <Layers
                      size={15}
                      className="text-indigo-500 dark:text-indigo-300"
                    />
                  }
                  title={t("playbook.suggestList")}
                  count={suggestions.length}
                />
                <p className="text-[11px] text-lebi-ink-muted leading-relaxed">
                  {t("playbook.hint")}
                </p>
                <div className="space-y-2">
                  {suggestions.map((s) => (
                    <article
                      key={s.matterKey}
                      className="p-3 rounded-xl border border-lebi-line bg-lebi-surface space-y-2"
                    >
                      <div>
                        <p className="text-sm font-medium text-lebi-ink">
                          {s.displayName}
                        </p>
                        <p className="text-[11px] text-lebi-ink-muted mt-0.5">
                          {t("playbook.samples").replace(
                            "{n}",
                            String(s.nSamples)
                          )}
                          {!s.canSayUsual && (
                            <span className="text-amber-600 dark:text-amber-400">
                              {" · "}
                              {t("playbook.fewSamples")}
                            </span>
                          )}
                          {s.alreadySaved && (
                            <span className="text-emerald-600">
                              {" · "}
                              {t("playbook.already")}
                            </span>
                          )}
                        </p>
                      </div>
                      <div className="flex flex-wrap gap-2">
                        <button
                          type="button"
                          onClick={() => setPreview(s)}
                          className="text-xs px-2.5 py-1.5 rounded-lg border border-lebi-line hover:bg-lebi-paper"
                        >
                          {t("playbook.preview")}
                        </button>
                        <Button
                          type="button"
                          disabled={busyKey === s.matterKey}
                          onClick={() => void confirmPlaybook(s)}
                        >
                          <Check size={12} />
                          {s.alreadySaved
                            ? t("playbook.update")
                            : t("playbook.confirm")}
                        </Button>
                      </div>
                    </article>
                  ))}
                </div>
              </section>
            )}

            {/* All cards */}
            <section className="space-y-2">
              <SectionHead
                icon={
                  <BookOpen
                    size={15}
                    className="text-emerald-600 dark:text-emerald-400"
                  />
                }
                title={t("playbook.allCards")}
                count={filtered.length}
              />
              {filtered.length === 0 ? (
                <p className="text-sm text-lebi-ink-muted text-center py-6">
                  {t("expLib.noMatch")}
                </p>
              ) : (
                <div className="space-y-2">
                  {filtered.map((item) => {
                    const open = expandedId === item.id;
                    return (
                      <article
                        key={item.id}
                        className={`p-3 rounded-xl border ${cardBorderClass(item.entryType)} bg-lebi-surface space-y-1.5`}
                      >
                        <div className="flex items-start gap-2">
                          <span
                            className={`text-[10px] font-medium px-1.5 py-0.5 rounded-md shrink-0 ${typeBadgeClass(item.entryType)}`}
                          >
                            {typeLabel(item.entryType, t)}
                          </span>
                          <div className="min-w-0 flex-1">
                            <p className="text-sm font-medium text-lebi-ink leading-snug">
                              {item.title}
                            </p>
                            {item.summary && (
                              <p
                                className={`text-xs text-lebi-ink-muted mt-0.5 whitespace-pre-wrap ${open ? "" : "line-clamp-2"}`}
                              >
                                {item.summary}
                              </p>
                            )}
                            {item.sourceRef && (
                              <p
                                className="text-[10px] text-lebi-ink-muted mt-1 truncate"
                                title={item.sourceRef}
                              >
                                {item.sourceRef}
                              </p>
                            )}
                          </div>
                        </div>
                        <div className="flex flex-wrap items-center gap-2 pt-0.5">
                          {item.summary.length > 80 && (
                            <button
                              type="button"
                              className="text-[11px] text-emerald-700 dark:text-emerald-400 hover:underline"
                              onClick={() =>
                                setExpandedId(open ? null : item.id)
                              }
                            >
                              {open
                                ? t("kb.collapseBody")
                                : t("expLib.more")}
                            </button>
                          )}
                          <button
                            type="button"
                            className="text-[11px] text-red-500/80 hover:text-red-600 hover:underline ml-auto"
                            onClick={() => void handleDelete(item.id)}
                          >
                            {t("memory.delete")}
                          </button>
                        </div>
                      </article>
                    );
                  })}
                </div>
              )}
            </section>
          </>
        )}
      </div>

      {/* Playbook preview modal — U3 visual language */}
      {preview && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center p-3 sm:p-4 bg-black/45"
          role="dialog"
          aria-modal="true"
        >
          <div className="bg-lebi-surface rounded-2xl shadow-2xl max-w-lg w-full max-h-[85vh] flex flex-col border border-lebi-line overflow-hidden">
            <div className="px-4 py-3 border-b border-lebi-line flex items-start justify-between gap-2">
              <div className="min-w-0">
                <p className="text-sm font-semibold text-lebi-ink">
                  {preview.draftTitle}
                </p>
                <p className="text-[11px] text-lebi-ink-muted mt-0.5">
                  {preview.draftSummary}
                </p>
              </div>
              <button
                type="button"
                onClick={() => setPreview(null)}
                className="p-1.5 rounded-lg text-lebi-ink-muted hover:bg-lebi-paper"
                aria-label={t("memory.cancel")}
              >
                <X size={16} />
              </button>
            </div>
            <pre className="flex-1 overflow-y-auto p-4 text-xs whitespace-pre-wrap font-sans text-lebi-ink leading-relaxed">
              {preview.draftContent}
            </pre>
            <div className="px-4 py-3 border-t border-lebi-line flex gap-2 justify-end bg-lebi-paper">
              <Button
                type="button"
                variant="secondary"
                onClick={() => setPreview(null)}
              >
                {t("memory.cancel")}
              </Button>
              <Button
                type="button"
                disabled={busyKey === preview.matterKey}
                onClick={() => void confirmPlaybook(preview)}
              >
                <Check size={14} />
                {preview.alreadySaved
                  ? t("playbook.update")
                  : t("playbook.confirm")}
              </Button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function SectionHead({
  icon,
  title,
  count,
}: {
  icon: ReactNode;
  title: string;
  count: number;
}) {
  return (
    <div className="flex items-center gap-2">
      {icon}
      <h3 className="text-sm font-semibold text-lebi-ink">
        {title}
      </h3>
      <span className="text-[11px] text-lebi-ink-muted">{count}</span>
    </div>
  );
}

function EmptyGuide({
  t,
}: {
  t: ReturnType<typeof useUiStore.getState>["t"];
}) {
  return (
    <div className="max-w-md mx-auto py-10 px-2 text-center space-y-4">
      <div className="mx-auto w-12 h-12 rounded-2xl bg-emerald-50 dark:bg-emerald-950/40 flex items-center justify-center text-emerald-600 dark:text-emerald-400">
        <BookOpen size={22} />
      </div>
      <div className="space-y-1.5">
        <h3 className="text-sm font-semibold text-lebi-ink">
          {t("expLib.emptyTitle")}
        </h3>
        <p className="text-xs text-lebi-ink-muted leading-relaxed">
          {t("expLib.emptyBody")}
        </p>
      </div>
      <ol className="text-left text-xs text-lebi-ink-muted space-y-2 bg-lebi-paper rounded-xl p-4 border border-lebi-line">
        <li className="flex gap-2">
          <span className="text-emerald-600 font-semibold shrink-0">1.</span>
          <span>{t("expLib.step1")}</span>
        </li>
        <li className="flex gap-2">
          <span className="text-emerald-600 font-semibold shrink-0">2.</span>
          <span>{t("expLib.step2")}</span>
        </li>
        <li className="flex gap-2">
          <span className="text-emerald-600 font-semibold shrink-0">3.</span>
          <span>{t("expLib.step3")}</span>
        </li>
      </ol>
    </div>
  );
}

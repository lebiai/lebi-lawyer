/**
 * 法规库 browse + search panel (read-only national corpus).
 * Distinct from 知识与笔记 (user case knowledge).
 */

import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeft,
  BookOpen,
  Check,
  Copy,
  Loader2,
  MessageSquarePlus,
  Search,
} from "lucide-react";
import { useChatStore } from "../../store/chatStore";
import { useUiStore } from "../../store/uiStore";
import { toast } from "../../utils/toast";
import { Button } from "../ui";

interface Status {
  available: boolean;
  packVersion: string;
  name: string;
  lawCount: number;
  articleCount: number;
  builtAt: string;
  message: string;
}

interface Hit {
  articleId: string;
  lawId: string;
  lawTitle: string;
  category: string;
  articleLabel: string;
  snippet: string;
  charCount: number;
}

interface LawRow {
  lawId: string;
  title: string;
  category: string;
  docNumber: string;
  promulgateDate: string;
  articleCount: number;
}

interface ArticleBrief {
  articleId: string;
  lawId: string;
  articleLabel: string;
  seq: number;
  charCount: number;
  preview: string;
}

interface ArticleFull {
  articleId: string;
  lawId: string;
  lawTitle: string;
  category: string;
  articleLabel: string;
  content: string;
  docNumber: string;
  promulgateDate: string;
  seq: number;
  cites: { lawId: string; title: string; category: string }[];
  citeLine: string;
}

type CatFilter = "" | "law" | "interpretation" | "regulation";

type View =
  | { kind: "home" }
  | { kind: "search"; q: string }
  | { kind: "law"; lawId: string; title: string }
  | { kind: "article"; articleId: string };

function catZh(c: string): string {
  switch (c) {
    case "law":
      return "法律";
    case "interpretation":
      return "司法解释";
    case "regulation":
      return "监管法规";
    default:
      return c || "规范";
  }
}

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    try {
      const ta = document.createElement("textarea");
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand("copy");
      document.body.removeChild(ta);
      return ok;
    } catch {
      return false;
    }
  }
}

export function StatutePanel() {
  const t = useUiStore((s) => s.t);
  const setPendingInputDraft = useChatStore((s) => s.setPendingInputDraft);
  const newSession = useChatStore((s) => s.newSession);

  const [status, setStatus] = useState<Status | null>(null);
  const [cat, setCat] = useState<CatFilter>("");
  const [query, setQuery] = useState("");
  const [view, setView] = useState<View>({ kind: "home" });
  const [laws, setLaws] = useState<LawRow[]>([]);
  const [hits, setHits] = useState<Hit[]>([]);
  const [articles, setArticles] = useState<ArticleBrief[]>([]);
  const [detail, setDetail] = useState<ArticleFull | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const loadStatus = useCallback(async () => {
    try {
      const s = await invoke<Status>("statute_status");
      setStatus(s);
    } catch (e) {
      setStatus({
        available: false,
        packVersion: "",
        name: "法规库",
        lawCount: 0,
        articleCount: 0,
        builtAt: "",
        message: String(e),
      });
    }
  }, []);

  const loadLaws = useCallback(async (category: CatFilter, titleQ?: string) => {
    setLoading(true);
    setError(null);
    try {
      const rows = await invoke<LawRow[]>("statute_ui_list_laws", {
        category: category || null,
        titleQuery: titleQ?.trim() || null,
        limit: 60,
      });
      setLaws(rows);
    } catch (e) {
      setError(String(e));
      setLaws([]);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadStatus();
    void loadLaws("");
  }, [loadStatus, loadLaws]);

  useEffect(() => {
    if (view.kind === "home") {
      void loadLaws(cat);
    }
  }, [cat, view.kind, loadLaws]);

  const runSearch = async () => {
    const q = query.trim();
    if (!q) {
      setView({ kind: "home" });
      void loadLaws(cat);
      return;
    }
    setView({ kind: "search", q });
    setLoading(true);
    setError(null);
    setDetail(null);
    try {
      const rows = await invoke<Hit[]>("statute_ui_search", {
        query: q,
        category: cat || null,
        limit: 30,
      });
      setHits(rows);
    } catch (e) {
      setError(String(e));
      setHits([]);
    } finally {
      setLoading(false);
    }
  };

  const openLaw = async (law: LawRow) => {
    setView({ kind: "law", lawId: law.lawId, title: law.title });
    setDetail(null);
    setLoading(true);
    setError(null);
    try {
      const rows = await invoke<ArticleBrief[]>("statute_ui_list_articles", {
        lawId: law.lawId,
        limit: 400,
        offset: 0,
      });
      setArticles(rows);
    } catch (e) {
      setError(String(e));
      setArticles([]);
    } finally {
      setLoading(false);
    }
  };

  const openArticle = async (articleId: string) => {
    setView({ kind: "article", articleId });
    setLoading(true);
    setError(null);
    try {
      const a = await invoke<ArticleFull>("statute_ui_get", {
        articleId,
        lawTitle: null,
        articleLabel: null,
      });
      setDetail(a);
    } catch (e) {
      setError(String(e));
      setDetail(null);
    } finally {
      setLoading(false);
    }
  };

  const goBack = () => {
    if (view.kind === "article") {
      // Prefer return to law TOC if we know lawId
      if (detail?.lawId) {
        setView({
          kind: "law",
          lawId: detail.lawId,
          title: detail.lawTitle,
        });
        setDetail(null);
        void (async () => {
          setLoading(true);
          try {
            const rows = await invoke<ArticleBrief[]>("statute_ui_list_articles", {
              lawId: detail.lawId,
              limit: 400,
              offset: 0,
            });
            setArticles(rows);
          } finally {
            setLoading(false);
          }
        })();
        return;
      }
      setView({ kind: "home" });
      setDetail(null);
      return;
    }
    if (view.kind === "law" || view.kind === "search") {
      setView({ kind: "home" });
      setDetail(null);
      setHits([]);
      void loadLaws(cat);
      return;
    }
  };

  const onCopyCite = async () => {
    if (!detail) return;
    const ok = await copyText(detail.citeLine);
    if (ok) {
      setCopied(true);
      toast.success(t("statute.copied"));
      setTimeout(() => setCopied(false), 1500);
    } else toast.error(t("statute.copyFail"));
  };

  const onCopyFull = async () => {
    if (!detail) return;
    const full = `【法规库】《${detail.lawTitle}》${detail.articleLabel}\n${detail.content}`;
    const ok = await copyText(full);
    if (ok) toast.success(t("statute.copied"));
    else toast.error(t("statute.copyFail"));
  };

  const onAskChat = async () => {
    if (!detail) return;
    const draft = `请结合以下法条说明适用要点（注意时效，重大争议核对官方文本）：\n\n【法规库】《${detail.lawTitle}》${detail.articleLabel}\n${detail.content}\n\n我的问题：`;
    setPendingInputDraft(draft);
    await newSession();
    toast.success(t("statute.sentToChat"));
  };

  const catBtn = (id: CatFilter, label: string) => (
    <button
      key={id || "all"}
      type="button"
      onClick={() => setCat(id)}
      className={`px-2.5 py-1 rounded-full text-xs transition-colors ${
        cat === id
          ? "bg-lebi-primary text-white"
          : "bg-lebi-paper text-lebi-ink-muted hover:bg-lebi-primary-soft"
      }`}
    >
      {label}
    </button>
  );

  return (
    <div className="flex-1 flex flex-col h-full min-h-0">
      <header className="shrink-0 px-4 pt-3 pb-2 border-b border-lebi-line">
        <div className="flex items-start gap-2">
          <BookOpen size={18} className="text-indigo-600 dark:text-indigo-400 mt-0.5 shrink-0" />
          <div className="min-w-0 flex-1">
            <h1 className="text-sm font-semibold text-lebi-ink">
              {t("statute.title")}
            </h1>
            <p className="text-[11px] text-lebi-ink-muted mt-0.5 leading-relaxed">
              {status?.available
                ? status.message
                : t("statute.unavailable")}
              {status?.packVersion ? ` · ${status.packVersion}` : ""}
            </p>
            <p className="text-[11px] text-lebi-ink-muted mt-0.5">{t("statute.hint")}</p>
          </div>
        </div>

        <div className="mt-2 flex gap-1.5 flex-wrap">
          {catBtn("", t("statute.catAll"))}
          {catBtn("law", t("statute.catLaw"))}
          {catBtn("interpretation", t("statute.catInterp"))}
          {catBtn("regulation", t("statute.catReg"))}
        </div>

        <form
          className="mt-2 flex gap-2"
          onSubmit={(e) => {
            e.preventDefault();
            void runSearch();
          }}
        >
          <div className="flex-1 relative">
            <Search
              size={14}
              className="absolute left-2.5 top-1/2 -translate-y-1/2 text-lebi-ink-muted"
            />
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t("statute.searchPlaceholder")}
              className="w-full pl-8 pr-3 py-2 text-sm rounded-lg border border-lebi-line bg-lebi-surface focus:outline-none focus:ring-2 focus:ring-lebi-primary/30"
            />
          </div>
          <Button type="submit" size="md" className="shrink-0">
            {t("statute.search")}
          </Button>
        </form>
      </header>

      {(view.kind === "law" || view.kind === "article" || view.kind === "search") && (
        <div className="shrink-0 px-3 py-1.5 border-b border-lebi-line">
          <button
            type="button"
            onClick={goBack}
            className="inline-flex items-center gap-1 text-xs text-indigo-700 dark:text-indigo-300 hover:underline"
          >
            <ArrowLeft size={12} />
            {t("statute.back")}
            {view.kind === "law" && (
              <span className="text-lebi-ink-muted truncate max-w-[14rem]">
                · {view.title}
              </span>
            )}
            {view.kind === "search" && (
              <span className="text-lebi-ink-muted">· “{view.q}”</span>
            )}
          </button>
        </div>
      )}

      <div className="flex-1 min-h-0 overflow-y-auto">
        {error && (
          <div className="m-3 text-xs text-red-600 dark:text-red-400 bg-red-50 dark:bg-red-950/30 rounded-lg px-3 py-2">
            {error}
          </div>
        )}

        {loading && (
          <div className="flex items-center justify-center gap-2 py-12 text-sm text-lebi-ink-muted">
            <Loader2 size={16} className="animate-spin" />
            {t("statute.loading")}
          </div>
        )}

        {!loading && view.kind === "article" && detail && (
          <article className="px-4 py-3 space-y-3">
            <div>
              <div className="text-[11px] text-indigo-600 dark:text-indigo-400">
                {catZh(detail.category)}
                {detail.docNumber ? ` · ${detail.docNumber}` : ""}
              </div>
              <h2 className="text-base font-semibold text-lebi-ink mt-0.5">
                《{detail.lawTitle}》{detail.articleLabel}
              </h2>
            </div>
            <pre className="text-sm whitespace-pre-wrap font-sans leading-relaxed text-lebi-ink bg-lebi-paper rounded-xl px-3 py-3 border border-lebi-line">
              {detail.content}
            </pre>
            {detail.cites.length > 0 && (
              <div className="text-xs text-lebi-ink-muted">
                <div className="font-medium mb-1">{t("statute.related")}</div>
                <ul className="space-y-0.5">
                  {detail.cites.map((c) => (
                    <li key={c.lawId}>· 《{c.title}》</li>
                  ))}
                </ul>
              </div>
            )}
            <div className="flex flex-wrap gap-2 pt-1">
              <button
                type="button"
                onClick={() => void onCopyCite()}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium border border-lebi-line text-lebi-ink hover:bg-lebi-paper"
              >
                {copied ? <Check size={13} /> : <Copy size={13} />}
                {copied ? t("statute.copied") : t("statute.copyCite")}
              </button>
              <button
                type="button"
                onClick={() => void onCopyFull()}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs border border-lebi-line hover:bg-lebi-paper"
              >
                <Copy size={13} />
                {t("statute.copyFull")}
              </button>
              <Button type="button" onClick={() => void onAskChat()}>
                <MessageSquarePlus size={13} />
                {t("statute.askChat")}
              </Button>
            </div>
            <p className="text-[11px] text-lebi-ink-muted">{t("statute.disclaimer")}</p>
          </article>
        )}

        {!loading && view.kind === "search" && (
          <ul className="divide-y divide-gray-100 dark:divide-gray-800">
            {hits.length === 0 ? (
              <li className="px-4 py-8 text-sm text-lebi-ink-muted text-center">
                {t("statute.emptySearch")}
              </li>
            ) : (
              hits.map((h) => (
                <li key={h.articleId}>
                  <button
                    type="button"
                    onClick={() => void openArticle(h.articleId)}
                    className="w-full text-left px-4 py-2.5 hover:bg-lebi-paper transition-colors"
                  >
                    <div className="text-xs text-lebi-ink-muted">
                      {catZh(h.category)} · 《{h.lawTitle}》
                    </div>
                    <div className="text-sm font-medium text-lebi-ink">
                      {h.articleLabel}
                    </div>
                    <div className="text-xs text-lebi-ink-muted mt-0.5 line-clamp-2">
                      {h.snippet.replace(/\n/g, " ")}
                    </div>
                  </button>
                </li>
              ))
            )}
          </ul>
        )}

        {!loading && view.kind === "law" && (
          <ul className="divide-y divide-gray-100 dark:divide-gray-800">
            {articles.length === 0 ? (
              <li className="px-4 py-8 text-sm text-lebi-ink-muted text-center">
                {t("statute.emptyArticles")}
              </li>
            ) : (
              articles.map((a) => (
                <li key={a.articleId}>
                  <button
                    type="button"
                    onClick={() => void openArticle(a.articleId)}
                    className="w-full text-left px-4 py-2 hover:bg-lebi-paper"
                  >
                    <span className="text-sm font-medium text-lebi-ink">
                      {a.articleLabel}
                    </span>
                    <span className="block text-xs text-lebi-ink-muted mt-0.5 line-clamp-1">
                      {a.preview.replace(/\n/g, " ")}
                    </span>
                  </button>
                </li>
              ))
            )}
          </ul>
        )}

        {!loading && view.kind === "home" && (
          <ul className="divide-y divide-gray-100 dark:divide-gray-800">
            {laws.length === 0 ? (
              <li className="px-4 py-8 text-sm text-lebi-ink-muted text-center">
                {status?.available === false
                  ? t("statute.unavailable")
                  : t("statute.emptyLaws")}
              </li>
            ) : (
              laws.map((law) => (
                <li key={law.lawId}>
                  <button
                    type="button"
                    onClick={() => void openLaw(law)}
                    className="w-full text-left px-4 py-2.5 hover:bg-lebi-paper"
                  >
                    <div className="flex items-baseline justify-between gap-2">
                      <span className="text-sm font-medium text-lebi-ink truncate">
                        {law.title}
                      </span>
                      <span className="text-[11px] text-lebi-ink-muted shrink-0">
                        {law.articleCount}
                        {t("statute.articleUnit")}
                      </span>
                    </div>
                    <div className="text-[11px] text-lebi-ink-muted mt-0.5">
                      {catZh(law.category)}
                      {law.docNumber ? ` · ${law.docNumber}` : ""}
                    </div>
                  </button>
                </li>
              ))
            )}
          </ul>
        )}
      </div>
    </div>
  );
}

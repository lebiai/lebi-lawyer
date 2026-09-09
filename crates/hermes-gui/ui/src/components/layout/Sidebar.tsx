import { useMemo, useState, useRef, useEffect } from "react";
import {
  Plus,
  MessageSquare,
  Trash2,
  Brain,
  Zap,
  Plug,
  Settings,
  Sparkles,
  FolderOpen,
  BookOpen,
  Scale,
  ChevronDown,
  ChevronRight,
  Search,
  X,
  MoreHorizontal,
  Pencil,
} from "lucide-react";
import { useChatStore, isNewSessionTitle } from "../../store/chatStore";
import { useNavStore, type Panel } from "../../store/navStore";
import { useUiStore } from "../../store/uiStore";
import type { TranslationKey } from "../../i18n";
import { appConfirm } from "../../utils/appDialog";
import { toast } from "../../utils/toast";
import { promptRenameWorkRecord } from "../../utils/workRecord";
import { partitionByToday } from "../../utils/workRecordGroups";
import { Button, fieldControlClass } from "../ui";
import type { SessionSummary } from "../../types";
import { BrandMark } from "./BrandMark";
import { useLicenseStore, formatRemaining } from "../../store/licenseStore";
import { useCaseStore } from "../../store/caseStore";

/** Primary nav for lawyers — work first, not skills. */
const primaryNav: { panel: Panel; icon: typeof Brain; labelKey: TranslationKey }[] = [
  { panel: "work", icon: MessageSquare, labelKey: "nav.work" },
  { panel: "case", icon: Scale, labelKey: "nav.case" },
  { panel: "files", icon: FolderOpen, labelKey: "nav.files" },
  { panel: "statute", icon: BookOpen, labelKey: "nav.statute" },
  { panel: "settings", icon: Settings, labelKey: "nav.settings" },
];

/** Capability / developer surfaces — not the lawyer home. */
const advancedNav: { panel: Panel; icon: typeof Brain; labelKey: TranslationKey }[] = [
  { panel: "skills", icon: Zap, labelKey: "nav.skills" },
  { panel: "memory", icon: Brain, labelKey: "nav.memories" },
  { panel: "reflect", icon: Sparkles, labelKey: "nav.reflect" },
  { panel: "mcp", icon: Plug, labelKey: "nav.mcp" },
];

export function Sidebar() {
  const {
    sessions,
    activeSessionId,
    newSession,
    loadSession,
    deleteSession,
    sessionsLoading,
    sessionsError,
    loadError,
    clearLoadError,
  } = useChatStore();
  const { activePanel, setPanel } = useNavStore();
  const openCase = useCaseStore((s) => s.openCase);
  const setCaseTab = useCaseStore((s) => s.setCaseTab);
  const t = useUiStore((s) => s.t);
  const license = useLicenseStore((s) => s.status);
  const [advancedOpen, setAdvancedOpen] = useState(
    () => activePanel === "mcp" || activePanel === "reflect"
  );
  const [query, setQuery] = useState("");
  const [searchOpen, setSearchOpen] = useState(false);
  /** Which session's ⋯ menu is open */
  const [menuSessionId, setMenuSessionId] = useState<string | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!menuSessionId) return;
    const onDoc = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuSessionId(null);
      }
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, [menuSessionId]);

  useEffect(() => {
    if (searchOpen) searchRef.current?.focus();
  }, [searchOpen]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return sessions;
    return sessions.filter((s) => {
      const title = isNewSessionTitle(s.title)
        ? t("chat.defaultTitle")
        : s.title;
      return title.toLowerCase().includes(q);
    });
  }, [sessions, query, t]);

  const grouped = useMemo(() => partitionByToday(filtered), [filtered]);

  const openSession = (path: string) => {
    setPanel("chat");
    void loadSession(path);
  };

  const closeSearch = () => {
    setSearchOpen(false);
    setQuery("");
  };

  const navActive = (panel: Panel) => activePanel === panel;

  const onNav = (panel: Panel) => {
    if (panel === "files" && activePanel === "case") {
      const selectedId = useCaseStore.getState().selectedId;
      if (selectedId) {
        setCaseTab("materials");
        return;
      }
    }
    if (panel === "case") {
      const { selectedId, cases } = useCaseStore.getState();
      if (selectedId) {
        setPanel("case");
        return;
      }
      if (cases[0]) {
        openCase(cases[0].id);
        return;
      }
    }
    setPanel(panel);
  };

  const navButton = (
    panel: Panel,
    Icon: typeof Brain,
    labelKey: TranslationKey
  ) => (
    <button
      key={panel}
      type="button"
      onClick={() => onNav(panel)}
      className={`w-full flex items-center gap-2 px-3 py-2 rounded-md text-sm transition-colors duration-150 ${
        navActive(panel)
          ? "bg-lebi-primary-soft text-lebi-primary font-medium"
          : "text-lebi-ink hover:bg-lebi-primary-soft"
      }`}
    >
      <Icon size={16} />
      <span>{t(labelKey)}</span>
    </button>
  );

  const renderRow = (session: SessionSummary) => (
    <div
      key={session.id}
      className={`group relative flex items-center gap-1.5 pl-2.5 pr-1 py-1.5 rounded-md cursor-pointer text-sm mb-0.5 text-lebi-ink ${
        activePanel === "chat" && activeSessionId === session.id
          ? "bg-lebi-primary-soft"
          : "hover:bg-lebi-primary-soft/70"
      }`}
      onClick={() => openSession(session.path)}
    >
      <MessageSquare size={14} className="shrink-0 text-lebi-ink-muted" />
      <span
        className={`truncate flex-1 min-w-0 py-0.5 ${
          session.status === "done" ? "text-lebi-ink-muted" : ""
        }`}
      >
        {isNewSessionTitle(session.title)
          ? t("chat.defaultTitle")
          : session.title}
        {session.status === "done" ? (
          <span className="ml-1 text-[10px]">{t("work.done")}</span>
        ) : null}
      </span>
      <button
        type="button"
        className="shrink-0 p-1.5 rounded-md text-lebi-ink-muted hover:bg-lebi-paper hover:text-lebi-ink"
        title={t("chat.sessionMenu")}
        aria-label={t("chat.sessionMenu")}
        onClick={(e) => {
          e.stopPropagation();
          setMenuSessionId((id) => (id === session.id ? null : session.id));
        }}
      >
        <MoreHorizontal size={14} />
      </button>
      {menuSessionId === session.id && (
        <div
          ref={menuRef}
          className="absolute right-1 top-full z-20 mt-0.5 min-w-[8rem] rounded-md border border-lebi-line bg-lebi-surface shadow-lg py-1"
          onClick={(e) => e.stopPropagation()}
        >
          <button
            type="button"
            className="w-full flex items-center gap-2 px-3 py-2 text-left text-xs text-lebi-ink hover:bg-lebi-primary-soft"
            onClick={async () => {
              setMenuSessionId(null);
              await promptRenameWorkRecord(session.path, session.title, t);
            }}
          >
            <Pencil size={12} />
            {t("chat.renameSession")}
          </button>
          <button
            type="button"
            className="w-full flex items-center gap-2 px-3 py-2 text-left text-xs text-red-600 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-950/40"
            onClick={async () => {
              setMenuSessionId(null);
              const ok = await appConfirm(t("chat.deleteSessionConfirm"), {
                title: t("chat.deleteSession"),
                confirmLabel: t("files.dialogConfirm"),
                cancelLabel: t("files.dialogCancel"),
              });
              if (!ok) return;
              try {
                await deleteSession(session.path);
                toast.success(t("files.opOk"));
              } catch (err) {
                toast.error(String(err));
              }
            }}
          >
            <Trash2 size={12} />
            {t("chat.deleteSession")}
          </button>
        </div>
      )}
    </div>
  );

  const section = (label: string, items: SessionSummary[]) => {
    if (items.length === 0) return null;
    return (
      <div className="mb-2">
        <p className="px-2.5 pt-1 pb-0.5 text-[10px] uppercase tracking-wide text-lebi-ink-muted">
          {label}
        </p>
        {items.map(renderRow)}
      </div>
    );
  };

  const banner = sessionsError || loadError;

  return (
    <aside className="w-64 h-full flex flex-col border-r border-lebi-line bg-lebi-paper">
      <div className="px-3 pt-3 pb-2 shrink-0">
        <div className="flex items-center gap-2 px-0.5 mb-3">
          <BrandMark
            status={license}
            alt={t("app.logoAlt")}
            title={
              license
                ? `${t("license.ringHint")} · ${formatRemaining(
                    license.remainingSecs,
                    t as (k: string, p?: Record<string, string | number>) => string
                  )}`
                : t("license.ringHint")
            }
            onClick={() => setPanel("settings")}
          />
          <div className="min-w-0">
            <div className="text-[13px] font-semibold tracking-tight text-lebi-ink leading-snug truncate">
              {t("app.brand")}
            </div>
            <div className="text-[10px] text-lebi-ink-muted tracking-wide mt-0.5 truncate">
              {t("app.brandSub")}
            </div>
          </div>
        </div>
        <div className="flex items-center gap-1.5">
          <Button
            variant="primary"
            size="md"
            className="flex-1 shadow-sm"
            onClick={() => {
              setPanel("chat");
              void newSession();
            }}
          >
            <Plus size={16} strokeWidth={2.25} />
            {t("today.start")}
          </Button>
          <Button
            variant={searchOpen ? "secondary" : "ghost"}
            size="icon"
            className="shrink-0 border border-lebi-line w-9 h-9"
            onClick={() => {
              if (searchOpen) closeSearch();
              else setSearchOpen(true);
            }}
            title={searchOpen ? t("chat.closeSearch") : t("chat.searchRecords")}
            aria-label={searchOpen ? t("chat.closeSearch") : t("chat.searchRecords")}
            aria-expanded={searchOpen}
          >
            {searchOpen ? <X size={16} /> : <Search size={16} />}
          </Button>
        </div>
        {searchOpen && (
          <div className="mt-2">
            <input
              ref={searchRef}
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape") closeSearch();
              }}
              placeholder={t("chat.searchSessions")}
              className={`${fieldControlClass} py-1.5 text-xs`}
            />
          </div>
        )}
      </div>

      {banner && (
        <div className="mx-2 mb-1 flex items-start gap-1 rounded-md border border-red-200 dark:border-red-800 bg-red-50 dark:bg-red-900/30 px-2 py-1.5 text-[11px] text-red-700 dark:text-red-300 shrink-0">
          <span className="flex-1 leading-snug break-all">{banner}</span>
          <button type="button" onClick={clearLoadError} className="shrink-0 p-0.5">
            <X size={12} />
          </button>
        </div>
      )}

      <div className="flex-1 min-h-0 overflow-y-auto px-2 pb-2">
        {sessionsLoading && (
          <p className="px-3 py-2 text-xs text-lebi-ink-muted">{t("chat.loadingSessions")}</p>
        )}
        {!sessionsLoading && filtered.length === 0 && (
          <p className="px-3 py-2 text-xs text-lebi-ink-muted">
            {query.trim() ? t("chat.noSearchResults") : t("chat.noSessions")}
          </p>
        )}
        {!sessionsLoading && (
          <>
            {section(t("chat.recordsToday"), grouped.today)}
            {section(t("chat.recordsHistory"), grouped.history)}
          </>
        )}
      </div>

      <nav className="border-t border-lebi-line p-2 space-y-0.5 shrink-0">
        {primaryNav.map(({ panel, icon, labelKey }) =>
          navButton(panel, icon, labelKey)
        )}

        <div className="pt-1">
          <button
            type="button"
            onClick={() => setAdvancedOpen((v) => !v)}
            className="w-full flex items-center gap-1.5 px-3 py-1.5 text-[11px] uppercase tracking-wide text-lebi-ink-muted hover:text-lebi-ink"
          >
            {advancedOpen ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
            {t("nav.advanced")}
          </button>
          {advancedOpen &&
            advancedNav.map(({ panel, icon, labelKey }) =>
              navButton(panel, icon, labelKey)
            )}
        </div>
      </nav>
    </aside>
  );
}

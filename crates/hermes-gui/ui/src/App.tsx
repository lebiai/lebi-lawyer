import { useEffect, useState, type ReactNode } from "react";
import { X } from "lucide-react";
import { Button, PageHeader } from "./components/ui";
import { Sidebar } from "./components/layout/Sidebar";
import { ChatView } from "./components/chat/ChatView";
import { TodayWork } from "./components/work/TodayWork";
import { MemoryPanel } from "./components/memory/MemoryPanel";
import { SkillPanel } from "./components/skills/SkillPanel";
import { ErrorBoundary } from "./ErrorBoundary";
import { McpPanel } from "./components/mcp/McpPanel";
import { SettingsPanel } from "./components/settings/SettingsPanel";
import { ReflectPanel } from "./components/reflect/ReflectPanel";
import { FilePanel } from "./components/files/FilePanel";
import { CaseWorkspace } from "./components/case/CaseWorkspace";
import { StatutePanel } from "./components/statute/StatutePanel";
import { SetupWizard } from "./components/setup/SetupWizard";
import { LicenseLockScreen } from "./components/license/LicenseLockScreen";
import { useLicenseStore } from "./store/licenseStore";
import { AppDialogHost } from "./components/common/AppDialogHost";
import { ToastHost } from "./components/common/ToastHost";
import { useChatStore } from "./store/chatStore";
import { useCaseStore } from "./store/caseStore";
import { useNavStore, type Panel } from "./store/navStore";
import { useUiStore } from "./store/uiStore";
import type { TranslationKey } from "./i18n";
import { invoke } from "@tauri-apps/api/core";

function hideLoading() {
  try {
    window.__LEBI_UI_MOUNTED__ = true;
    window.__LEBI_HIDE_LOADING__?.();
  } catch {
    /* ignore */
  }
  const el = document.getElementById("loading-screen");
  if (el) {
    el.classList.add("hidden");
    setTimeout(() => {
      try {
        el.remove();
      } catch {
        /* ignore */
      }
    }, 300);
  }
}

type WorkDrawer = Exclude<Panel, "chat" | "settings" | "work" | "case">;

function isWorkDrawer(panel: Panel): panel is WorkDrawer {
  return (
    panel !== "chat" &&
    panel !== "settings" &&
    panel !== "work" &&
    panel !== "case"
  );
}

const PANEL_TITLE_KEY: Record<WorkDrawer, TranslationKey> = {
  files: "nav.files",
  statute: "nav.statute",
  memory: "nav.memories",
  skills: "nav.skills",
  mcp: "nav.mcp",
  reflect: "nav.reflect",
};

function renderDrawerPanel(panel: WorkDrawer): ReactNode {
  switch (panel) {
    case "files":
      return <FilePanel />;
    case "statute":
      return <StatutePanel />;
    case "memory":
      return <MemoryPanel />;
    case "skills":
      return <SkillPanel />;
    case "mcp":
      return <McpPanel />;
    case "reflect":
      return <ReflectPanel />;
  }
}

/**
 * Secondary work sits in a right column. Chat stays visible and usable
 * (session / stream / scroll are not torn down, and not covered).
 */
function SecondaryColumn({ panel }: { panel: WorkDrawer }) {
  const setPanel = useNavStore((s) => s.setPanel);
  const t = useUiStore((s) => s.t);
  const activeSessionId = useChatStore((s) => s.activeSessionId);
  const back = () => setPanel(activeSessionId ? "chat" : "work");

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        back();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [activeSessionId, setPanel]);

  const close = () => back();

  return (
    <aside
      className="w-[min(28rem,46%)] min-w-[18rem] max-w-[32rem] h-full min-h-0 flex flex-col bg-lebi-surface border-l border-lebi-line shrink-0"
      role="complementary"
      aria-label={t(PANEL_TITLE_KEY[panel])}
    >
      <header className="shrink-0 border-b border-lebi-line bg-lebi-paper">
        <PageHeader
          title={t(PANEL_TITLE_KEY[panel])}
          description={t("nav.drawerHint")}
          actions={
            <Button
              variant="ghost"
              size="icon"
              onClick={close}
              aria-label={t("nav.closePanel")}
              title={t("nav.closePanel")}
            >
              <X size={16} />
            </Button>
          }
        />
      </header>
      <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
        <ErrorBoundary>{renderDrawerPanel(panel)}</ErrorBoundary>
      </div>
    </aside>
  );
}

function SettingsPage() {
  const setPanel = useNavStore((s) => s.setPanel);
  const t = useUiStore((s) => s.t);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        setPanel("work");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setPanel]);
  return (
    <div className="flex-1 min-h-0 flex flex-col bg-lebi-surface">
      <header className="shrink-0 border-b border-lebi-line bg-lebi-paper">
        <PageHeader
          title={t("nav.settings")}
          description={t("settings.pageHint")}
          actions={
            <Button variant="secondary" onClick={() => setPanel("work")}>
              {t("settings.backToWork")}
            </Button>
          }
        />
      </header>
      <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
        <ErrorBoundary>
          <SettingsPanel />
        </ErrorBoundary>
      </div>
    </div>
  );
}

export default function App() {
  const { fetchSessions } = useChatStore();
  const fetchCases = useCaseStore((s) => s.fetchCases);
  const { activePanel } = useNavStore();
  const setLanguage = useUiStore((s) => s.setLanguage);
  const needsSetup = useUiStore((s) => s.needsSetup);
  const setNeedsSetup = useUiStore((s) => s.setNeedsSetup);
  const [bootError, setBootError] = useState<string | null>(null);
  const refreshLicense = useLicenseStore((s) => s.refresh);

  const settingsOpen = activePanel === "settings";
  const workHome = activePanel === "work";
  const caseOpen = activePanel === "case";
  const drawerOpen = isWorkDrawer(activePanel);
  const hideChat = settingsOpen || workHome || caseOpen;

  useEffect(() => {
    // First successful App mount → safe to dismiss splash (sidebar is in tree).
    hideLoading();
    setLanguage("zh-CN");

    // Defer IPC so first paint is never blocked by backend.
    const t = window.setTimeout(() => {
      fetchSessions().catch(() => {
        /* sessionsError lives in chatStore */
      });
      void fetchCases();
      void refreshLicense();
      invoke<{ uiLanguage: string; needsSetup: boolean }>("get_config")
        .then((config) => {
          setLanguage(config.uiLanguage || "zh-CN");
          setNeedsSetup(!!config.needsSetup);
          setBootError(null);
        })
        .catch((e) => {
          setLanguage("zh-CN");
          setNeedsSetup(false);
          setBootError(
            String(e instanceof Error ? e.message : e) ||
              "无法读取配置，界面可能功能受限"
          );
        });
    }, 0);
    return () => window.clearTimeout(t);
  }, []);

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-lebi-paper text-lebi-ink">
      <Sidebar />
      <main className="flex-1 flex flex-col min-w-0 min-h-0">
        {bootError && (
          <div className="shrink-0 px-4 py-2 bg-amber-50 dark:bg-amber-900/40 border-b border-amber-200 dark:border-amber-800 text-xs text-amber-900 dark:text-amber-100 flex items-start gap-2">
            <span className="flex-1">
              启动时配置读取异常：{bootError}。请打开「设置」检查 API Key，或重启应用。
            </span>
            <button
              type="button"
              className="underline shrink-0"
              onClick={() => setBootError(null)}
            >
              关闭
            </button>
          </div>
        )}
        {/*
          Chat stays mounted (stream / scroll). Settings is a full page.
          「今天的工作」 is home. A case is a full page of tabs.
          Work happens in chat, switched from the sidebar list.
        */}
        {caseOpen && !settingsOpen && (
          <div className="flex-1 min-h-0 flex flex-col">
            <ErrorBoundary>
              <CaseWorkspace />
            </ErrorBoundary>
          </div>
        )}
        <div className={hideChat ? "hidden" : "flex-1 min-h-0 flex"}>
          <div className="flex-1 min-w-0 min-h-0 h-full">
            <ErrorBoundary>
              <ChatView />
            </ErrorBoundary>
          </div>
          {drawerOpen && <SecondaryColumn panel={activePanel} />}
        </div>
        {workHome && !settingsOpen && (
          <div className="flex-1 min-h-0 flex flex-col">
            <ErrorBoundary>
              <TodayWork />
            </ErrorBoundary>
          </div>
        )}
        {settingsOpen && <SettingsPage />}
      </main>
      {needsSetup === true && (
        <SetupWizard
          onComplete={() => {
            setNeedsSetup(false);
            setBootError(null);
            fetchSessions();
          }}
        />
      )}
      {/* In-app prompt/confirm — browser dialogs fail in Tauri macOS WebView */}
      <AppDialogHost />
      {/* Global floating toasts — toast.success / toast.error from any panel */}
      <ToastHost />
      <LicenseLockScreen />
    </div>
  );
}

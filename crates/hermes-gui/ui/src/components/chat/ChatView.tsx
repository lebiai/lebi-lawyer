import { useRef, useEffect, useState, useMemo } from "react";
import { useChatStore, isNewSessionTitle } from "../../store/chatStore";
import { MessageBubble } from "./MessageBubble";
import { InputArea } from "./InputArea";
import { StreamingBubble } from "./StreamingBubble";
import { ConfirmModal } from "./ConfirmModal";
import { ProposedSkillModal } from "./ProposedSkillModal";
import { WelcomeScenes } from "./WelcomeScenes";
import {
  AnalysisProgress,
  inferAnalysisPhase,
} from "./AnalysisProgress";
import { Pencil, Sparkles, X } from "lucide-react";
import { useUiStore } from "../../store/uiStore";
import { ErrorBoundary } from "../../ErrorBoundary";
import { promptRenameWorkRecord } from "../../utils/workRecord";
import { attachmentsFromFiles } from "../../utils/browserFiles";
import { isLegacyDocName } from "../../utils/attachmentRead";
import { toast } from "../../utils/toast";
import { Button } from "../ui";

/** Only paint recent messages by default — long threads stay scrollable without freezing. */
const INITIAL_VISIBLE = 30;

function lastUserText(messages: { role: string; content: { type: string; text?: string }[] }[]): string {
  for (let i = messages.length - 1; i >= 0; i--) {
    if (messages[i].role !== "user") continue;
    const parts = messages[i].content
      .filter((b) => b.type === "text" && b.text)
      .map((b) => b.text as string);
    return parts.join("\n");
  }
  return "";
}

function looksLikeCaseTurn(userText: string, streaming: string): boolean {
  const q = userText + "\n" + streaming.slice(0, 500);
  const markers = [
    "判决书",
    "裁定书",
    "调解书",
    "裁判文书",
    "分析这份",
    "分析这个案子",
    "案件分析",
    "文书分析",
    "帮我分析",
    "争议焦点",
    "证据链",
    "法律路径",
    "案件深度分析",
  ];
  return markers.some((m) => q.includes(m));
}

/**
 * Single chat shell: header + (guide | messages) + one Composer.
 * Draft (no session id) and empty session share the same blank guide UI.
 */
export function ChatView() {
  const {
    activeSessionId,
    sessions,
    messages,
    isStreaming,
    streamingText,
    streamingThinking,
    activeToolCalls,
    lastReflection,
    clearReflection,
    setPendingInputDraft,
  } = useChatStore();
  const t = useUiStore((s) => s.t);
  const bottomRef = useRef<HTMLDivElement>(null);
  const [showAll, setShowAll] = useState(false);

  useEffect(() => {
    setShowAll(false);
  }, [activeSessionId]);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "auto" });
  }, [messages.length, streamingText]);

  const hiddenCount = Math.max(0, messages.length - INITIAL_VISIBLE);
  const visibleMessages = useMemo(() => {
    if (showAll || messages.length <= INITIAL_VISIBLE) return messages;
    return messages.slice(messages.length - INITIAL_VISIBLE);
  }, [messages, showAll]);

  const activeSession = useMemo(
    () => sessions.find((x) => x.id === activeSessionId) ?? null,
    [activeSessionId, sessions]
  );

  const sessionTitle = useMemo(() => {
    if (!activeSessionId) return t("chat.defaultTitle");
    if (!activeSession || isNewSessionTitle(activeSession.title)) {
      return t("chat.defaultTitle");
    }
    return activeSession.title;
  }, [activeSessionId, activeSession, t]);

  /** Unified “not chatting yet” — draft or empty session */
  const showGuide =
    messages.length === 0 && !isStreaming && !streamingText.trim();

  const queuePendingAttachments = useChatStore((s) => s.queuePendingAttachments);

  const onPickScene = async (start: {
    prompt: string;
    files?: File[];
    missingFile?: boolean;
  }) => {
    if (start.files && start.files.length > 0) {
      const { ok, tooLarge, failed } = await attachmentsFromFiles(start.files);
      const marked = ok.map((a) =>
        isLegacyDocName(a.name)
          ? { ...a, readWarn: t("chat.legacyDocWarn") }
          : a
      );
      if (marked.length > 0) queuePendingAttachments(marked);
      for (const a of marked) {
        if (a.readWarn) {
          toast.info(t("chat.legacyDocWarnNamed", { name: a.name }));
        }
      }
      if (tooLarge.length > 0) {
        toast.error(
          t("chat.fileTooLarge", { names: tooLarge.join("、"), limit: "10" })
        );
      }
      if (failed.length > 0) {
        toast.error(t("chat.fileReadFailed", { names: failed.join("、") }));
      }
      if (marked.length > 0 && marked.every((a) => !a.readWarn)) {
        toast.success(
          t("welcome.fileReady", { name: marked.map((f) => f.name).join("、") })
        );
      }
    } else if (start.missingFile) {
      toast.info(t("welcome.needFile"));
    }
    setPendingInputDraft(start.prompt);
  };

  return (
    <div className="flex flex-col h-full min-h-0 bg-lebi-surface">
      <header className="shrink-0 flex items-center justify-between gap-3 px-4 py-2.5 border-b border-lebi-line">
        <div className="flex items-center gap-1 min-w-0">
          <h1 className="text-sm font-medium text-lebi-ink truncate min-w-0">
            {sessionTitle}
          </h1>
          {activeSession && (
            <Button
              variant="ghost"
              size="icon"
              className="shrink-0"
              title={t("chat.renameSession")}
              aria-label={t("chat.renameSession")}
              onClick={() =>
                void promptRenameWorkRecord(
                  activeSession.path,
                  activeSession.title,
                  t
                )
              }
            >
              <Pencil size={14} />
            </Button>
          )}
        </div>
      </header>

      <div className="flex-1 min-h-0 overflow-y-auto px-4 py-4">
        <div className="max-w-[48rem] mx-auto space-y-5 pb-2">
          {showGuide ? (
            <WelcomeScenes onPick={onPickScene} disabled={isStreaming} />
          ) : (
            <>
              {!showAll && hiddenCount > 0 && (
                <div className="flex justify-center py-1">
                  <button
                    type="button"
                    onClick={() => setShowAll(true)}
                    className="text-[12px] text-lebi-ink-muted hover:text-lebi-ink px-3 py-1 rounded-md bg-lebi-paper border border-lebi-line"
                  >
                    {t("chat.showEarlier", { count: hiddenCount })}
                  </button>
                </div>
              )}
              {visibleMessages.map((msg, i) => {
                const idx =
                  showAll || messages.length <= INITIAL_VISIBLE
                    ? i
                    : i + hiddenCount;
                return (
                  <ErrorBoundary
                    key={`${activeSessionId ?? "draft"}-${idx}`}
                  >
                    <MessageBubble message={msg} />
                  </ErrorBoundary>
                );
              })}
              {isStreaming && (
                <>
                  {(() => {
                    const userText = lastUserText(
                      messages as {
                        role: string;
                        content: { type: string; text?: string }[];
                      }[]
                    );
                    const caseLike = looksLikeCaseTurn(userText, streamingText);
                    const { phase, hint } = inferAnalysisPhase({
                      isStreaming,
                      streamingText,
                      toolNames: activeToolCalls.map((tc) => tc.name),
                      caseLike,
                    });
                    return <AnalysisProgress phase={phase} hint={hint} />;
                  })()}
                  <StreamingBubble
                    text={streamingText}
                    thinking={streamingThinking}
                    toolCalls={activeToolCalls}
                  />
                </>
              )}
            </>
          )}
          <div ref={bottomRef} />
        </div>
      </div>

      {lastReflection && (
        <div className="mx-4 mb-1 flex items-center gap-2 px-3 py-2 rounded-lg bg-purple-50 dark:bg-purple-900/20 border border-purple-200 dark:border-purple-700 text-sm shrink-0">
          <Sparkles size={14} className="text-purple-500 shrink-0" />
          <span className="flex-1 text-purple-700 dark:text-purple-300">
            {lastReflection.summary}
            {(lastReflection.memoryCount > 0 ||
              lastReflection.skillCount > 0) && (
              <span className="text-xs text-purple-500 ml-2">
                {t("chat.reflectionCounts", {
                  memory: lastReflection.memoryCount,
                  skill: lastReflection.skillCount,
                })}
              </span>
            )}
          </span>
          <button
            type="button"
            onClick={clearReflection}
            className="p-0.5 hover:bg-purple-100 dark:hover:bg-purple-800 rounded"
          >
            <X size={12} className="text-purple-400" />
          </button>
        </div>
      )}

      <InputArea />
      <ConfirmModal />
      <ProposedSkillModal />
    </div>
  );
}

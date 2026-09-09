import { useState, useMemo, useRef, type ReactNode, type Ref } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useUiStore } from "../../store/uiStore";
import { useChatStore, isNewSessionTitle } from "../../store/chatStore";
import { Database, FileText, RefreshCw } from "lucide-react";
import { formatSentAt } from "../../utils/messageTime";
import type { MessageData } from "../../types";
import { ReportBody } from "./ReportBody";
import { ProcessTrail } from "./ProcessTrail";
import { DeliverableCard } from "./DeliverableCard";
import { StatuteCiteCard } from "./StatuteCiteCard";
import { SourceStrip } from "./SourceStrip";
import { collectSourceKinds } from "../../utils/sourceTags";
import {
  PersistPreviewModal,
  type PersistPreview,
} from "../knowledge/PersistPreviewModal";
import { extractDeliverablesFromMessage } from "../../utils/deliverables";
import { extractStatuteCitesFromTools } from "../../utils/statuteCites";
import { toast } from "../../utils/toast";
import { visibleUserNote } from "../../utils/userMessage";
import { UNREAD_MARKER } from "../../utils/attachmentRead";
import {
  canPersistWorkProduct,
  looksLikeCaseAnalysisReport,
} from "../../utils/persistGate";
import { Button } from "../ui";

/** Keep in sync with case_analysis_gate + experience ammo markers */
const USER_CONTINUE_PROMPT =
  "请继续补全上一份裁判文书深度分析：从断点写起，不要重写已写的速览。须补全证据链、法律路径（若仍缺），并以【经验弹药】experience-ammo-v1 结尾。不要声称已入库或已导出。";

interface Props {
  message: MessageData;
}

interface PersistResult {
  caseId: string;
  ruleId: string;
  caseNumber: string;
  updatedExisting: boolean;
  message: string;
}

export function MessageBubble({ message }: Props) {
  const t = useUiStore((s) => s.t);
  const sendMessage = useChatStore((s) => s.sendMessage);
  const isStreaming = useChatStore((s) => s.isStreaming);
  const activeSessionId = useChatStore((s) => s.activeSessionId);
  const workTitle = useChatStore((s) => {
    const cur = s.sessions.find((x) => x.id === s.activeSessionId);
    if (!cur || isNewSessionTitle(cur.title)) return "";
    return cur.title;
  });
  const [exporting, setExporting] = useState(false);
  const [persisting, setPersisting] = useState(false);
  const [persistInfo, setPersistInfo] = useState<string | null>(null);
  const [persistError, setPersistError] = useState<string | null>(null);
  const [preview, setPreview] = useState<PersistPreview | null>(null);
  const [focusCite, setFocusCite] = useState<string | null>(null);
  const [userExpanded, setUserExpanded] = useState(false);
  const bodyRef = useRef<HTMLDivElement>(null);

  const isUser = message.role === "user";
  const textBlocks = message.content.filter((b) => b.type === "text");
  const textContent = textBlocks
    .map((b) => (b.type === "text" ? b.text : ""))
    .join("\n");

  const thinkingContent = message.content
    .filter((b) => b.type === "thinking")
    .map((b) => (b.type === "thinking" ? b.thinking : ""))
    .join("\n");

  const toolUses = message.content.filter((b) => b.type === "toolUse");
  const toolResults = message.content.filter((b) => b.type === "toolResult");

  if (isUser) {
    const { text, fileNames } = visibleUserNote(message);

    const unread =
      text.includes(UNREAD_MARKER) ||
      (message.files ?? []).some((f) => Boolean(f.readWarn));

    const attachmentBlocks = fileNames.map((name, i) => (
      <div
        key={i}
        className={`inline-flex items-center gap-1 mr-1.5 mb-1 text-[11px] ${
          unread ? "text-amber-800" : "text-lebi-ink-muted"
        }`}
      >
        <FileText size={12} className="shrink-0" />
        <span className="truncate max-w-[14rem]">{name}</span>
      </div>
    ));

    if (!text && fileNames.length === 0) return null;

    const userChars = Array.from(text);
    const userLong = userChars.length > 360;
    const userShown =
      !userLong || userExpanded ? text : userChars.slice(0, 280).join("") + "…";
    const sentLabel = formatSentAt(message.sentAt);

    return (
      <div className="flex justify-end">
        <div className="max-w-[36rem]">
          <div className="border-l-2 border-lebi-primary/50 bg-lebi-paper px-3 py-2 text-[13px] leading-6 text-lebi-ink whitespace-pre-wrap">
            {attachmentBlocks.length > 0 && (
              <div className="mb-1">{attachmentBlocks}</div>
            )}
            {unread && (
              <p className="mb-1.5 text-[12px] text-amber-900 leading-snug whitespace-normal">
                {t("chat.unreadBanner")}
              </p>
            )}
            {userShown}
            {userLong && (
              <button
                type="button"
                className="block mt-1 text-[11px] text-lebi-primary hover:underline"
                onClick={() => setUserExpanded((v) => !v)}
              >
                {userExpanded ? t("statute.collapse") : t("statute.expand")}
              </button>
            )}
          </div>
          {sentLabel ? (
            <p className="mt-0.5 text-right text-[10px] text-lebi-ink-muted tabular-nums">
              {sentLabel}
            </p>
          ) : null}
        </div>
      </div>
    );
  }

  const isCaseReport = useMemo(
    () => looksLikeCaseAnalysisReport(textContent),
    [textContent]
  );
  const canPersistKb = useMemo(
    () => canPersistWorkProduct(textContent),
    [textContent]
  );

  const reportGate = useMemo(
    () => evaluateReportGate(textContent),
    [textContent]
  );

  const deliverables = useMemo(
    () => extractDeliverablesFromMessage(message),
    [message]
  );

  const processTools = useMemo(() => {
    return toolUses
      .filter((b): b is Extract<typeof b, { type: "toolUse" }> => b.type === "toolUse")
      .map((tool) => {
        const result = toolResults.find(
          (r) => r.type === "toolResult" && r.toolUseId === tool.id
        );
        return {
          id: tool.id,
          name: tool.name,
          result:
            result?.type === "toolResult" ? result.content : undefined,
          isError: result?.type === "toolResult" ? result.isError : false,
          // Finished messages are never "running" (even if result missing before project)
          running: false,
        };
      });
  }, [toolUses, toolResults]);

  const statuteCites = useMemo(
    () => extractStatuteCitesFromTools(processTools),
    [processTools]
  );

  const sourceKinds = useMemo(
    () => collectSourceKinds({ tools: processTools, text: textContent }),
    [processTools, textContent]
  );

  const persistBlocked =
    isCaseReport && !reportGate.hasAmmo && !reportGate.complete;

  const openPersistPreview = async () => {
    if (!textContent.trim() || persisting || persistBlocked) return;
    setPersisting(true);
    setPersistError(null);
    setPersistInfo(null);
    try {
      const p = await invoke<PersistPreview>("preview_case_persist", {
        markdown: textContent,
      });
      setPreview(p);
    } catch (e) {
      const msg = String(e instanceof Error ? e.message : e);
      setPersistError(msg);
      toast.error(msg);
    } finally {
      setPersisting(false);
    }
  };

  const commitPersist = async () => {
    if (!preview || persisting) return;
    setPersisting(true);
    setPersistError(null);
    try {
      const result = await invoke<PersistResult>("commit_case_persist", {
        drafts: preview.drafts,
      });
      setPersistInfo(result.message);
      toast.success(result.message);
      setPreview(null);
    } catch (e) {
      const msg = String(e instanceof Error ? e.message : e);
      setPersistError(msg);
      toast.error(msg);
    } finally {
      setPersisting(false);
    }
  };

  const onContinueReport = async () => {
    if (isStreaming) return;
    await sendMessage(USER_CONTINUE_PROMPT);
  };

  const onArchiveWord = async () => {
    if (!textContent.trim() || exporting) return;
    setExporting(true);
    try {
      const r = await invoke<{
        path: string;
        fileName: string;
        materialsRelative?: string;
      }>("export_to_docx", {
        markdown: textContent,
        title: workTitle || null,
        sessionId: activeSessionId,
      });
      toast.success(
        r.fileName
          ? t("chat.exportOkNamed", { name: r.fileName })
          : t("chat.exportOk")
      );
      try {
        await invoke("reveal_in_folder", { path: r.path });
      } catch {
        /* desktop copy is enough */
      }
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    } finally {
      setExporting(false);
    }
  };

  /** After body: continue incomplete reports / persist cards / archive Word. */
  const renderFooterBar = () => {
    const showContinue = isCaseReport && !reportGate.complete;
    const showDisclaimer =
      sourceKinds.some((k) => k !== "ai") || textContent.trim().length >= 400;
    const canArchive = textContent.trim().length >= 400;
    if (!textContent.trim()) return null;
    if (!showDisclaimer && !showContinue && !canArchive && !canPersistKb) return null;
    return (
      <div className="space-y-2">
        {showDisclaimer && <SourceStrip kinds={[]} showDisclaimer t={t} />}
        {showContinue && (
          <div className="rounded-md border border-amber-200/90 bg-amber-50/70 px-3 py-2 space-y-2">
            <p className="text-xs text-amber-950 leading-relaxed">
              {t("report.incomplete").replace(
                "{missing}",
                reportGate.missing.join("、") || "部分章节"
              )}
            </p>
            <Button
              variant="primary"
              onClick={() => void onContinueReport()}
              disabled={isStreaming}
            >
              <RefreshCw size={13} className={isStreaming ? "animate-spin" : ""} />
              {t("report.continue")}
            </Button>
          </div>
        )}
        {(canPersistKb || canArchive) && (
          <div className="flex flex-wrap items-center gap-2 py-0.5">
            {canPersistKb && (
              <Button
                variant="secondary"
                onClick={() => void openPersistPreview()}
                disabled={persisting || isStreaming || persistBlocked}
                title={persistBlocked ? t("kb.needAmmo") : t("kb.persistTitle")}
              >
                <Database size={13} />
                {persisting ? t("kb.persisting") : t("kb.persist")}
              </Button>
            )}
            {canArchive && (
              <Button
                variant="primary"
                onClick={() => void onArchiveWord()}
                disabled={exporting || isStreaming}
                title={t("chat.exportWord")}
              >
                <FileText size={13} />
                {exporting ? t("chat.exporting") : t("chat.exportWord")}
              </Button>
            )}
            {persistInfo && (
              <span className="text-xs text-lebi-ink-muted truncate">
                {persistInfo}
              </span>
            )}
            {persistError && (
              <span className="text-xs text-red-600 truncate">{persistError}</span>
            )}
          </div>
        )}
      </div>
    );
  };

  return (
    <div className="w-full space-y-2">
      <ProcessTrail
        thinking={thinkingContent}
        tools={processTools}
        thinkingLabel={t("message.thinking")}
        processLabel={t("chat.process")}
        runningLabel={t("message.toolRunning")}
        doneLabel={t("message.toolDone")}
        failedLabel={t("message.toolFailed")}
      />

      {deliverables.length > 0 && (
        <DeliverableCard
          items={deliverables}
          title={t("chat.deliverableTitle")}
          openLabel={t("chat.openFile")}
          revealLabel={t("chat.revealFile")}
        />
      )}

      {sourceKinds.length > 0 && (
        <SourceStrip
          kinds={sourceKinds}
          t={t}
          onKindClick={(k) => {
            const el = bodyRef.current?.querySelector<HTMLElement>(
              `[data-src="${k}"]`
            );
            el?.scrollIntoView({ behavior: "smooth", block: "center" });
            if (k === "statute") {
              setFocusCite(el?.getAttribute("data-cite") || "");
            }
          }}
        />
      )}

      {statuteCites.length > 0 && (
        <StatuteCiteCard
          items={statuteCites}
          title={t("statute.citeTitle")}
          copyLabel={t("statute.copyCite")}
          copiedLabel={t("statute.copied")}
          expandLabel={t("statute.expand")}
          collapseLabel={t("statute.collapse")}
          focusHint={focusCite}
        />
      )}

      {textContent && (
        <AssistantDocument
          bodyRef={bodyRef}
          footer={renderFooterBar()}
        >
          <ReportBody
            text={textContent}
            onStatuteClick={(hint) => setFocusCite(hint || "")}
          />
        </AssistantDocument>
      )}

      {preview && (
        <PersistPreviewModal
          preview={preview}
          busy={persisting}
          onChange={setPreview}
          onCancel={() => setPreview(null)}
          onConfirm={() => void commitPersist()}
          t={t}
        />
      )}
    </div>
  );
}

function AssistantDocument({
  bodyRef,
  footer,
  children,
}: {
  bodyRef: Ref<HTMLDivElement>;
  footer: ReactNode;
  children: ReactNode;
}) {
  return (
    <div ref={bodyRef} className="w-full">
      <div>{children}</div>
      {footer ? <div className="mt-3">{footer}</div> : null}
    </div>
  );
}

function evaluateReportGate(text: string): {
  complete: boolean;
  hasAmmo: boolean;
  missing: string[];
} {
  if (!text || text.length < 200) {
    return { complete: true, hasAmmo: false, missing: [] };
  }
  // Only score when it already looks like case analysis
  if (!looksLikeCaseAnalysisReport(text) && text.length < 800) {
    return { complete: true, hasAmmo: false, missing: [] };
  }
  const hasFocus = text.includes("争议焦点") || text.includes("核心争议");
  const hasEvidence =
    text.includes("证据链") ||
    (text.includes("证据") &&
      (text.includes("采信") || text.includes("原告") || text.includes("被告")));
  const hasLaw =
    text.includes("法律路径") ||
    text.includes("引用法条") ||
    (text.includes("法条") &&
      (text.includes("民法典") || text.includes("诉讼法") || text.includes("适用")));
  const hasAmmo =
    text.includes("【经验弹药】") ||
    text.includes("experience-ammo-v1");
  const missing: string[] = [];
  if (!hasFocus) missing.push("争议焦点");
  if (!hasEvidence) missing.push("证据链");
  if (!hasLaw) missing.push("法律路径");
  if (!hasAmmo) missing.push("文末【经验弹药】");
  const looksCase =
    hasFocus || hasEvidence || hasLaw || text.includes("判决") || text.includes("案号");
  if (!looksCase) {
    return { complete: true, hasAmmo, missing: [] };
  }
  return {
    complete: missing.length === 0 && text.length >= 500,
    hasAmmo,
    missing,
  };
}



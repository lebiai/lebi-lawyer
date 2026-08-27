import { memo, useMemo } from "react";
import { useUiStore } from "../../store/uiStore";
import { renderMarkdown } from "../../utils/markdown";
import { extractDeliverablesFromToolCalls } from "../../utils/deliverables";
import { extractStatuteCitesFromTools } from "../../utils/statuteCites";
import { collectSourceKinds } from "../../utils/sourceTags";
import { ProcessTrail } from "./ProcessTrail";
import { DeliverableCard } from "./DeliverableCard";
import { StatuteCiteCard } from "./StatuteCiteCard";
import { SourceStrip } from "./SourceStrip";

interface ToolCall {
  id: string;
  name: string;
  result?: string;
  isError?: boolean;
}

interface Props {
  text: string;
  thinking: string;
  toolCalls: ToolCall[];
}

/** Streaming: light shell; long text plain; tools collapsed. */
const STREAM_MD_LIMIT = 3500;

const StreamingBubble = memo(function StreamingBubble({
  text,
  thinking,
  toolCalls,
}: Props) {
  const t = useUiStore((s) => s.t);
  const heavy = text.length > STREAM_MD_LIMIT;
  const html = !heavy && text ? renderMarkdown(text) : "";
  const deliverables = useMemo(
    () => extractDeliverablesFromToolCalls(toolCalls),
    [toolCalls]
  );
  const statuteCites = useMemo(
    () => extractStatuteCitesFromTools(toolCalls),
    [toolCalls]
  );
  const sourceKinds = useMemo(
    () => collectSourceKinds({ tools: toolCalls, text }),
    [toolCalls, text]
  );

  if (!text && !thinking && toolCalls.length === 0) {
    return null;
  }

  return (
    <div className="w-full space-y-2">
      <ProcessTrail
        thinking={thinking}
        tools={toolCalls.map((tc) => ({
          id: tc.id,
          name: tc.name,
          result: tc.result,
          isError: tc.isError,
          // Live stream only: no result yet means still executing
          running: tc.result === undefined,
        }))}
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

      {sourceKinds.length > 0 && <SourceStrip kinds={sourceKinds} t={t} />}

      {statuteCites.length > 0 && (
        <StatuteCiteCard
          items={statuteCites}
          title={t("statute.citeTitle")}
          copyLabel={t("statute.copyCite")}
          copiedLabel={t("statute.copied")}
          expandLabel={t("statute.expand")}
          collapseLabel={t("statute.collapse")}
        />
      )}

      {text && (
        <div className="w-full rounded-lg border border-lebi-line bg-lebi-surface px-5 py-4">
          {heavy ? (
            <>
              <p className="text-[11px] text-lebi-ink-muted mb-2">
                生成中 · {text.length.toLocaleString()} 字
              </p>
              <div className="lebi-doc whitespace-pre-wrap max-h-[22rem] overflow-y-auto">
                {text}
              </div>
            </>
          ) : (
            <div
              className="lebi-doc max-w-none"
              dangerouslySetInnerHTML={{ __html: html }}
            />
          )}
          <span className="inline-block w-1.5 h-4 bg-lebi-primary/50 animate-pulse ml-0.5 align-middle" />
        </div>
      )}
    </div>
  );
});

export { StreamingBubble };

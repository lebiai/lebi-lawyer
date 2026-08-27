/**
 * Collapsed “过程” trail: thinking + tools as lawyer-facing progress,
 * not a stack of API consoles.
 */

import { useState } from "react";
import {
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Loader2,
  XCircle,
  Wrench,
  Brain,
} from "lucide-react";
import { toolLabel } from "../../utils/toolLabels";

export interface ProcessTool {
  id: string;
  name: string;
  result?: string;
  isError?: boolean;
  /** streaming: still running */
  running?: boolean;
}

interface Props {
  thinking?: string;
  tools: ProcessTool[];
  thinkingLabel: string;
  processLabel: string;
  runningLabel: string;
  doneLabel: string;
  failedLabel: string;
  /** Default collapsed for lawyers */
  defaultOpen?: boolean;
}

function isHardError(isError: boolean | undefined, result?: string): boolean {
  if (!isError) return false;
  if (!result) return true;
  if (
    result.includes("限流") ||
    result.includes("暂时不可用") ||
    result.includes("429")
  ) {
    return false;
  }
  return true;
}

export function ProcessTrail({
  thinking,
  tools,
  thinkingLabel,
  processLabel,
  runningLabel,
  doneLabel,
  failedLabel,
  defaultOpen = false,
}: Props) {
  const [open, setOpen] = useState(defaultOpen);
  const hasThinking = !!(thinking && thinking.trim());
  if (!hasThinking && tools.length === 0) return null;

  const anyRunning = tools.some((t) => t.running === true);
  const anyHard = tools.some((t) => isHardError(t.isError, t.result));
  const summaryParts: string[] = [];
  if (hasThinking) summaryParts.push(thinkingLabel);
  if (tools.length > 0) {
    const names = tools.slice(0, 3).map((t) => toolLabel(t.name));
    summaryParts.push(
      tools.length <= 3
        ? names.join("、")
        : `${names.join("、")} 等 ${tools.length} 步`
    );
  }

  return (
    <div className="py-0.5">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="w-full flex items-center gap-2 py-1.5 text-xs text-left text-gray-500 hover:text-gray-700 dark:hover:text-gray-300"
      >
        {anyRunning ? (
          <Loader2 size={14} className="text-blue-500 animate-spin shrink-0" />
        ) : anyHard ? (
          <XCircle size={14} className="text-red-500 shrink-0" />
        ) : (
          <Wrench size={14} className="text-gray-400 shrink-0" />
        )}
        <span className="font-medium text-gray-600 dark:text-gray-300">
          {processLabel}
        </span>
        <span className="text-gray-400 truncate flex-1 min-w-0">
          {anyRunning ? runningLabel : summaryParts.join(" · ")}
        </span>
        {open ? (
          <ChevronDown size={12} className="text-gray-400 shrink-0" />
        ) : (
          <ChevronRight size={12} className="text-gray-400 shrink-0" />
        )}
      </button>
      {open && (
        <div className="pl-5 pb-1 space-y-1 border-l border-gray-200 dark:border-gray-700 ml-1.5">
          {hasThinking && (
            <details className="text-[11px]">
              <summary className="cursor-pointer list-none flex items-center gap-2 py-1 text-gray-500">
                <Brain size={12} className="text-purple-400" />
                {thinkingLabel}
              </summary>
              <pre className="py-1 text-[11px] whitespace-pre-wrap text-gray-500 max-h-28 overflow-y-auto leading-relaxed">
                {thinking!.length > 800 ? "…" + thinking!.slice(-800) : thinking}
              </pre>
            </details>
          )}
          {tools.map((tc) => {
            // Only explicit running:true (live stream). Missing result in history ≠ running.
            const running = tc.running === true;
            const hard = isHardError(tc.isError, tc.result);
            const statusLabel = running
              ? runningLabel
              : hard
                ? failedLabel
                : doneLabel;
            return (
              <details key={tc.id} className="text-[11px]">
                <summary className="cursor-pointer list-none flex items-center gap-2 py-1">
                  {running ? (
                    <Loader2 size={12} className="text-blue-500 animate-spin" />
                  ) : hard ? (
                    <XCircle size={12} className="text-red-500" />
                  ) : (
                    <CheckCircle2 size={12} className="text-emerald-500" />
                  )}
                  <span className="font-medium text-gray-600 dark:text-gray-300">
                    {toolLabel(tc.name)}
                  </span>
                  <span
                    className={`ml-auto ${
                      hard ? "text-red-400" : "text-gray-400"
                    }`}
                  >
                    {statusLabel}
                  </span>
                </summary>
                {tc.result ? (
                  <pre className="py-1 pl-5 text-[11px] whitespace-pre-wrap text-gray-500 max-h-28 overflow-y-auto leading-relaxed">
                    {tc.result.length > 800
                      ? tc.result.slice(0, 800) + "\n…"
                      : tc.result}
                  </pre>
                ) : (
                  !running && (
                    <p className="py-1 pl-5 text-[11px] text-gray-400">
                      （无详细记录）
                    </p>
                  )
                )}
              </details>
            );
          })}
        </div>
      )}
    </div>
  );
}

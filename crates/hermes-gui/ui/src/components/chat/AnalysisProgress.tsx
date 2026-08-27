import { Check, Loader2 } from "lucide-react";

export type AnalysisPhase = "idle" | "reading" | "brief" | "deep" | "done";

const STEPS: { id: AnalysisPhase; label: string }[] = [
  { id: "reading", label: "读取文书" },
  { id: "brief", label: "速览" },
  { id: "deep", label: "深度分析" },
  { id: "done", label: "完成" },
];

interface Props {
  phase: AnalysisPhase;
  /** Optional missing labels when incomplete */
  hint?: string | null;
}

/**
 * Lawyer-facing progress for case-analysis turns.
 * Phases are derived from tools + streaming text (no extra backend required).
 */
export function AnalysisProgress({ phase, hint }: Props) {
  if (phase === "idle") return null;

  const order: AnalysisPhase[] = ["reading", "brief", "deep", "done"];
  const currentIdx = order.indexOf(phase);

  return (
    <div className="rounded-xl border border-blue-200 dark:border-blue-800 bg-blue-50/80 dark:bg-blue-950/40 px-3 py-2.5 mb-2">
      <p className="text-[11px] font-medium text-blue-800 dark:text-blue-200 mb-2">
        裁判文书分析进度
      </p>
      <div className="flex flex-wrap gap-1.5">
        {STEPS.map((step, i) => {
          const stepIdx = order.indexOf(step.id);
          const done = stepIdx < currentIdx || phase === "done";
          const active = step.id === phase && phase !== "done";
          return (
            <div
              key={step.id}
              className={`inline-flex items-center gap-1 text-[11px] px-2 py-1 rounded-full border ${
                done
                  ? "bg-emerald-100 dark:bg-emerald-900/40 border-emerald-300 dark:border-emerald-700 text-emerald-800 dark:text-emerald-200"
                  : active
                    ? "bg-white dark:bg-gray-900 border-blue-400 text-blue-700 dark:text-blue-300"
                    : "bg-transparent border-gray-200 dark:border-gray-700 text-gray-400"
              }`}
            >
              {done ? (
                <Check size={11} />
              ) : active ? (
                <Loader2 size={11} className="animate-spin" />
              ) : (
                <span className="w-[11px] text-center opacity-50">{i + 1}</span>
              )}
              {step.label}
            </div>
          );
        })}
      </div>
      {hint && (
        <p className="text-[11px] text-amber-700 dark:text-amber-300 mt-1.5">{hint}</p>
      )}
    </div>
  );
}

/** Infer phase from streaming state (case-analysis turns). */
export function inferAnalysisPhase(args: {
  isStreaming: boolean;
  streamingText: string;
  toolNames: string[];
  /** Last user text / heuristic that this is case analysis */
  caseLike: boolean;
}): { phase: AnalysisPhase; hint: string | null } {
  const { isStreaming, streamingText, toolNames, caseLike } = args;
  if (!caseLike) return { phase: "idle", hint: null };

  if (!isStreaming) {
    // After done, parent may still want to show complete briefly — caller sets idle.
    return { phase: "idle", hint: null };
  }

  const t = streamingText;
  const tools = toolNames.join(" ");
  const readingTool =
    tools.includes("convert") ||
    tools.includes("read") ||
    tools.includes("file_");

  const hasBrief =
    t.includes("争议焦点") ||
    t.includes("案件基本信息") ||
    t.includes("案号") ||
    t.includes("核心争议");
  const hasDeep =
    t.includes("证据链") ||
    t.includes("法律路径") ||
    t.includes("自动续写") ||
    t.includes("深度分析未完整");
  const continuing = t.includes("正在自动续写") || t.includes("系统）深度");

  if (hasDeep && !continuing) {
    return { phase: "deep", hint: null };
  }
  if (continuing) {
    return {
      phase: "deep",
      hint: "上一轮偏概要，系统正在补全证据链与法律路径…",
    };
  }
  if (hasBrief) {
    return { phase: "brief", hint: "速览生成中，随后应输出证据与法律路径…" };
  }
  if (readingTool || t.length < 40) {
    return { phase: "reading", hint: null };
  }
  return { phase: "brief", hint: null };
}

import { useEffect, useRef, useState } from "react";
import {
  BookOpen,
  ChevronDown,
  ChevronRight,
  FileText,
  Scale,
  ScrollText,
  ShieldCheck,
  Swords,
} from "lucide-react";
import { useUiStore } from "../../store/uiStore";

export type SceneStart = {
  prompt: string;
  files?: File[];
  /** True when the scene needs a document but the picker was cancelled. */
  missingFile?: boolean;
};

const SCENE_FILE_ACCEPT = ".pdf,.doc,.docx,.txt";

const scenarios = [
  {
    icon: FileText,
    titleKey: "welcome.contract.title" as const,
    descKey: "welcome.contract.desc" as const,
    promptKey: "welcome.contract.prompt" as const,
    needsFile: true,
  },
  {
    icon: Scale,
    titleKey: "welcome.case.title" as const,
    descKey: "welcome.case.desc" as const,
    promptKey: "welcome.case.prompt" as const,
    needsFile: true,
  },
  {
    icon: BookOpen,
    titleKey: "welcome.statute.title" as const,
    descKey: "welcome.statute.desc" as const,
    promptKey: "welcome.statute.prompt" as const,
    needsFile: false,
  },
  {
    icon: ScrollText,
    titleKey: "welcome.memo.title" as const,
    descKey: "welcome.memo.desc" as const,
    promptKey: "welcome.memo.prompt" as const,
    needsFile: false,
  },
  {
    icon: ShieldCheck,
    titleKey: "welcome.compliance.title" as const,
    descKey: "welcome.compliance.desc" as const,
    promptKey: "welcome.compliance.prompt" as const,
    needsFile: false,
  },
  {
    icon: Swords,
    titleKey: "welcome.litigation.title" as const,
    descKey: "welcome.litigation.desc" as const,
    promptKey: "welcome.litigation.prompt" as const,
    needsFile: false,
  },
];

/**
 * Center guide for “not started chatting yet” — used by ChatView blank state.
 * Composer is owned by ChatView (single InputArea).
 */
export function WelcomeScenes({
  onPick,
  disabled,
}: {
  onPick: (start: SceneStart) => void;
  disabled?: boolean;
}) {
  const t = useUiStore((s) => s.t);
  const [askOpen, setAskOpen] = useState(false);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const pendingPrompt = useRef<string | null>(null);

  const pickScene = (prompt: string, needsFile: boolean) => {
    if (!needsFile) {
      onPick({ prompt });
      return;
    }
    pendingPrompt.current = prompt;
    fileInputRef.current?.click();
  };

  const onSceneFiles = (list: FileList | null) => {
    const prompt = pendingPrompt.current;
    pendingPrompt.current = null;
    if (!prompt) return;
    const files = list ? Array.from(list) : [];
    if (files.length === 0) {
      onPick({ prompt, missingFile: true });
      return;
    }
    onPick({ prompt, files });
  };

  useEffect(() => {
    const el = fileInputRef.current;
    if (!el) return;
    const onCancel = () => onSceneFiles(null);
    el.addEventListener("cancel", onCancel);
    return () => el.removeEventListener("cancel", onCancel);
  });

  return (
    <div className="flex flex-col items-center justify-center px-4 py-8 min-h-[40vh]">
      <div className="max-w-2xl w-full">
        <h1 className="text-xl sm:text-[1.35rem] font-semibold text-lebi-ink text-left mb-1.5 tracking-tight">
          {t("welcome.title")}
        </h1>
        <p className="text-sm text-lebi-ink-muted text-left mb-6 leading-relaxed">
          {t("welcome.subtitle")}
        </p>

        <input
          ref={fileInputRef}
          type="file"
          accept={SCENE_FILE_ACCEPT}
          className="hidden"
          onChange={(e) => {
            onSceneFiles(e.target.files);
            e.target.value = "";
          }}
        />

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 mb-5">
          {scenarios.map(({ icon: Icon, titleKey, descKey, promptKey, needsFile }) => (
            <button
              key={titleKey}
              type="button"
              disabled={disabled}
              onClick={() => pickScene(t(promptKey), needsFile)}
              className="text-left p-3 rounded-lg border border-lebi-line bg-lebi-surface hover:border-lebi-primary/35 hover:bg-lebi-primary-soft transition-colors duration-150 group disabled:opacity-50"
            >
              <div className="flex items-start gap-2.5">
                <div className="p-1.5 rounded-md bg-lebi-primary-soft text-lebi-primary">
                  <Icon size={16} strokeWidth={1.75} />
                </div>
                <div className="min-w-0">
                  <div className="text-sm font-medium text-lebi-ink mb-0.5">
                    {t(titleKey)}
                  </div>
                  <div className="text-xs text-lebi-ink-muted leading-relaxed">
                    {t(descKey)}
                  </div>
                </div>
              </div>
            </button>
          ))}
        </div>

        <div className="border border-lebi-line rounded-lg bg-lebi-paper mb-4">
          <button
            type="button"
            className="w-full flex items-center gap-1.5 px-3 py-2 text-left text-xs text-lebi-ink-muted hover:text-lebi-ink"
            onClick={() => setAskOpen((v) => !v)}
            aria-expanded={askOpen}
          >
            {askOpen ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            {t("welcome.askBetter.title")}
          </button>
          {askOpen && (
            <div className="px-3 pb-3 space-y-2">
              <p className="text-[11px] text-lebi-ink-muted leading-relaxed">
                {t("welcome.askBetter.hint")}
              </p>
              {(
                [
                  {
                    bad: "welcome.askBetter.bad1" as const,
                    good: "welcome.askBetter.good1" as const,
                    prompt: "welcome.askBetter.prompt1" as const,
                  },
                  {
                    bad: "welcome.askBetter.bad2" as const,
                    good: "welcome.askBetter.good2" as const,
                    prompt: "welcome.askBetter.prompt2" as const,
                  },
                  {
                    bad: "welcome.askBetter.bad3" as const,
                    good: "welcome.askBetter.good3" as const,
                    prompt: "welcome.askBetter.prompt3" as const,
                  },
                ] as const
              ).map((row) => (
                <button
                  key={row.prompt}
                  type="button"
                  disabled={disabled}
                  onClick={() => onPick({ prompt: t(row.prompt) })}
                  className="w-full text-left rounded-md border border-lebi-line bg-lebi-surface px-2.5 py-2 hover:border-lebi-primary/35 transition-colors duration-150 disabled:opacity-50"
                >
                  <p className="text-[11px] text-lebi-ink-muted line-through decoration-lebi-line">
                    {t(row.bad)}
                  </p>
                  <p className="text-xs text-lebi-ink mt-0.5 leading-snug">
                    {t(row.good)}
                  </p>
                </button>
              ))}
            </div>
          )}
        </div>

        <p className="text-left text-[11px] text-lebi-ink-muted">{t("welcome.dropHint")}</p>
      </div>
    </div>
  );
}

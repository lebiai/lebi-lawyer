import { useState, useRef, useCallback, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Send,
  Square,
  Paperclip,
  X,
  BookOpen,
  FileText,
  FileSpreadsheet,
  File,
  Image as ImageIcon,
} from "lucide-react";
import { useChatStore } from "../../store/chatStore";
import { useUiStore } from "../../store/uiStore";
import type { FileAttachment } from "../../types";
import { toast } from "../../utils/toast";
import { attachmentsFromFiles } from "../../utils/browserFiles";
import { isLegacyDocName } from "../../utils/attachmentRead";
import { Button } from "../ui";
import { shouldSubmitOnEnter } from "../../utils/composerEnter";

/** ~text-sm leading-6 */
const TEXTAREA_LINE_PX = 24;
const TEXTAREA_MAX_LINES = 5;
const TEXTAREA_MAX_H = TEXTAREA_LINE_PX * TEXTAREA_MAX_LINES;

type FileKind = "image" | "pdf" | "word" | "excel" | "other";

function fileKind(att: FileAttachment): FileKind {
  const n = att.name.toLowerCase();
  if (att.mediaType.startsWith("image/") || /\.(png|jpe?g|gif|webp|bmp)$/.test(n))
    return "image";
  if (att.mediaType.includes("pdf") || n.endsWith(".pdf")) return "pdf";
  if (/\.(docx?|dotx?)$/.test(n) || att.mediaType.includes("word")) return "word";
  if (/\.(xlsx?|csv)$/.test(n) || att.mediaType.includes("sheet") || att.mediaType.includes("excel"))
    return "excel";
  return "other";
}

function FileTypeBadge({ kind }: { kind: FileKind }) {
  const base =
    "w-8 h-8 rounded-lg flex items-center justify-center shrink-0 shadow-sm";
  switch (kind) {
    case "pdf":
      return (
        <div className={`${base} bg-red-50 dark:bg-red-950/50 text-red-600 dark:text-red-400`}>
          <FileText size={16} strokeWidth={1.75} />
        </div>
      );
    case "word":
      return (
        <div className={`${base} bg-blue-50 dark:bg-blue-950/50 text-blue-600 dark:text-blue-400`}>
          <FileText size={16} strokeWidth={1.75} />
        </div>
      );
    case "excel":
      return (
        <div
          className={`${base} bg-emerald-50 dark:bg-emerald-950/50 text-emerald-600 dark:text-emerald-400`}
        >
          <FileSpreadsheet size={16} strokeWidth={1.75} />
        </div>
      );
    case "image":
      return (
        <div className={`${base} bg-violet-50 dark:bg-violet-950/50 text-violet-600 dark:text-violet-400`}>
          <ImageIcon size={16} strokeWidth={1.75} />
        </div>
      );
    default:
      return (
        <div className={`${base} bg-gray-100 dark:bg-gray-800 text-gray-500`}>
          <File size={16} strokeWidth={1.75} />
        </div>
      );
  }
}

function extLabel(name: string): string {
  const i = name.lastIndexOf(".");
  if (i <= 0 || i === name.length - 1) return "";
  return name.slice(i + 1).toUpperCase();
}

/**
 * Unified floating composer: attachments + textarea + tools + send in one card.
 * Shared by ChatView and WelcomePanel.
 */
export function InputArea() {
  const [input, setInput] = useState("");
  const [attachments, setAttachments] = useState<FileAttachment[]>([]);
  const [isDragOver, setIsDragOver] = useState(false);
  const [referenceKnowledge, setReferenceKnowledge] = useState(false);
  const [kbEmpty, setKbEmpty] = useState<boolean | null>(null);
  const [focused, setFocused] = useState(false);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const composingRef = useRef(false);
  /** compositionend can fire before the Enter keydown that confirmed a candidate. */
  const justComposedRef = useRef(false);
  const {
    isStreaming,
    sendMessage,
    cancelStream,
    takePendingAttachments,
    takePendingInputDraft,
  } = useChatStore();
  const pendingCount = useChatStore((s) => s.pendingAttachments.length);
  const pendingDraft = useChatStore((s) => s.pendingInputDraft);
  const composerEpoch = useChatStore((s) => s.composerEpoch);
  const t = useUiStore((s) => s.t);

  const fitTextarea = useCallback(() => {
    const el = textareaRef.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = Math.min(el.scrollHeight, TEXTAREA_MAX_H) + "px";
  }, []);

  // New-chat / draft reset — clear local composer without remount races
  useEffect(() => {
    setInput("");
    setAttachments([]);
    setReferenceKnowledge(false);
    if (textareaRef.current) {
      textareaRef.current.style.height = "auto";
    }
  }, [composerEpoch]);

  useEffect(() => {
    if (pendingCount === 0) return;
    const pending = takePendingAttachments();
    if (pending.length === 0) return;
    setAttachments((prev) => {
      const names = new Set(prev.map((a) => a.name));
      const merged = [...prev];
      for (const a of pending) {
        if (!names.has(a.name)) {
          merged.push(a);
          names.add(a.name);
        }
      }
      return merged;
    });
  }, [pendingCount, takePendingAttachments]);

  useEffect(() => {
    if (!pendingDraft) return;
    const draft = takePendingInputDraft();
    if (!draft) return;
    setInput(draft);
    requestAnimationFrame(() => {
      fitTextarea();
      textareaRef.current?.focus();
    });
  }, [pendingDraft, takePendingInputDraft, fitTextarea]);

  const refreshKbEmpty = useCallback(async (toastIfEmpty = false) => {
    try {
      const list = await invoke<{ id: string }[]>("list_knowledge");
      const empty = list.length === 0;
      setKbEmpty(empty);
      if (toastIfEmpty && empty) {
        toast.info(t("chat.refKbEmptyToast"));
      }
    } catch {
      setKbEmpty(null);
    }
  }, [t]);

  useEffect(() => {
    void refreshKbEmpty();
  }, [refreshKbEmpty, composerEpoch]);

  const toggleRefKb = () => {
    const next = !referenceKnowledge;
    setReferenceKnowledge(next);
    if (next) void refreshKbEmpty(true);
  };

  const addFiles = useCallback(
    async (files: FileList | File[]) => {
      const { ok, tooLarge, failed } = await attachmentsFromFiles(files);
      const marked = ok.map((a) =>
        isLegacyDocName(a.name)
          ? { ...a, readWarn: t("chat.legacyDocWarn") }
          : a
      );
      if (marked.length > 0) {
        setAttachments((prev) => [...prev, ...marked]);
        for (const a of marked) {
          if (a.readWarn) {
            toast.info(t("chat.legacyDocWarnNamed", { name: a.name }));
          }
        }
      }
      if (tooLarge.length > 0) {
        toast.error(
          t("chat.fileTooLarge", {
            names: tooLarge.join("、"),
            limit: "10",
          })
        );
      }
      if (failed.length > 0) {
        toast.error(t("chat.fileReadFailed", { names: failed.join("、") }));
      }
    },
    [t]
  );

  const removeAttachment = useCallback((index: number) => {
    setAttachments((prev) => prev.filter((_, i) => i !== index));
  }, []);

  const handleSubmit = useCallback(async () => {
    const trimmed = input.trim();
    if (!trimmed && attachments.length === 0) return;
    if (isStreaming) return;
    const filesToSend = attachments.length > 0 ? [...attachments] : undefined;
    const refKb = referenceKnowledge;
    // Optimistic clear; restore if session create / send did not start
    setInput("");
    setAttachments([]);
    if (textareaRef.current) {
      textareaRef.current.style.height = "auto";
    }
    // First message creates session on disk (draft → real); do not pre-create on「新建」
    const ok = await sendMessage(trimmed, filesToSend, {
      referenceKnowledge: refKb,
    });
    if (!ok) {
      setInput(trimmed);
      setAttachments(filesToSend ?? []);
      requestAnimationFrame(fitTextarea);
    }
  }, [input, attachments, isStreaming, sendMessage, referenceKnowledge, fitTextarea]);

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (
      !shouldSubmitOnEnter(e, composingRef.current || justComposedRef.current)
    ) {
      return;
    }
    e.preventDefault();
    void handleSubmit();
  };

  const handleInput = (e: React.ChangeEvent<HTMLTextAreaElement>) => {
    setInput(e.target.value);
    fitTextarea();
  };

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files.length > 0) {
      void addFiles(e.target.files);
    }
    e.target.value = "";
  };

  const handlePaste = useCallback(
    (e: React.ClipboardEvent) => {
      const items = e.clipboardData?.items;
      if (!items) return;
      const fileItems: File[] = [];
      for (let i = 0; i < items.length; i++) {
        const item = items[i];
        if (item.kind === "file") {
          const file = item.getAsFile();
          if (file) fileItems.push(file);
        }
      }
      if (fileItems.length > 0) {
        e.preventDefault();
        void addFiles(fileItems);
      }
    },
    [addFiles]
  );

  const canSend = (input.trim().length > 0 || attachments.length > 0) && !isStreaming;

  return (
    <div className="shrink-0 px-4 pb-4 pt-1">
      <div
        className={[
          "max-w-[48rem] mx-auto relative rounded-lg border bg-lebi-surface shadow-sm transition-shadow duration-150",
          focused
            ? "border-lebi-primary ring-2 ring-lebi-primary/20"
            : "border-lebi-line",
          isDragOver ? "ring-2 ring-lebi-primary/30 border-lebi-primary" : "",
        ].join(" ")}
        onDragOver={(e) => {
          e.preventDefault();
          e.stopPropagation();
          setIsDragOver(true);
        }}
        onDragLeave={(e) => {
          e.preventDefault();
          e.stopPropagation();
          setIsDragOver(false);
        }}
        onDrop={(e) => {
          e.preventDefault();
          e.stopPropagation();
          setIsDragOver(false);
          if (e.dataTransfer.files?.length) void addFiles(e.dataTransfer.files);
        }}
      >
        {/* Horizontal large attachment cards */}
        {attachments.length > 0 && (
          <div className="px-3 pt-2.5 pb-1 border-b border-lebi-line">
            <div className="flex gap-2 overflow-x-auto pb-0.5">
              {attachments.map((att, i) => {
                const kind = fileKind(att);
                const ext = extLabel(att.name);
                return (
                  <div
                    key={`${att.name}-${i}`}
                    className={`relative group shrink-0 w-[5.25rem] rounded-md border bg-lebi-paper px-1.5 pt-1.5 pb-1.5 transition-colors duration-150 ${
                      att.readWarn
                        ? "border-amber-400"
                        : "border-lebi-line hover:border-lebi-primary/40"
                    }`}
                    title={att.readWarn || att.name}
                  >
                    <button
                      type="button"
                      onClick={() => removeAttachment(i)}
                      className="absolute -top-1 -right-1 z-10 w-4 h-4 rounded-full bg-gray-600 text-white flex items-center justify-center shadow hover:bg-red-500"
                      title={t("files.dismiss")}
                    >
                      <X size={9} strokeWidth={2.5} />
                    </button>

                    <div className="flex flex-col items-center gap-1">
                      {kind === "image" ? (
                        <div className="w-8 h-8 rounded-lg overflow-hidden ring-1 ring-black/5">
                          <img
                            src={`data:${att.mediaType};base64,${att.data}`}
                            alt=""
                            className="w-full h-full object-cover"
                          />
                        </div>
                      ) : (
                        <FileTypeBadge kind={kind} />
                      )}
                      <div className="w-full text-center min-w-0">
                        <div
                          className="text-[10px] font-medium text-gray-800 dark:text-gray-100 leading-tight line-clamp-2 break-all"
                          title={att.name}
                        >
                          {att.name}
                        </div>
                        {att.readWarn ? (
                          <div className="text-[9px] text-amber-800 leading-none mt-0.5">
                            {t("chat.unreadChip")}
                          </div>
                        ) : ext ? (
                          <div className="text-[9px] text-gray-400 tracking-wide leading-none mt-0.5">
                            {ext}
                          </div>
                        ) : null}
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {/* U5: quick chips when file attached (case analysis path) */}
        {attachments.length > 0 && !isStreaming && (
          <div className="px-3 pt-2 flex flex-wrap gap-1.5">
            {(
              [
                {
                  label: "chat.chip.fullAnalysis" as const,
                  fill: "chat.chip.fullAnalysis.fill" as const,
                },
                {
                  label: "chat.chip.evidenceOnly" as const,
                  fill: "chat.chip.evidenceOnly.fill" as const,
                },
                {
                  label: "chat.chip.focusRisk" as const,
                  fill: "chat.chip.focusRisk.fill" as const,
                },
              ] as const
            ).map((chip) => (
              <button
                key={chip.label}
                type="button"
                onClick={() => {
                  setInput(t(chip.fill));
                  requestAnimationFrame(fitTextarea);
                  textareaRef.current?.focus();
                }}
                className="text-[11px] px-2 py-1 rounded-md border border-lebi-line bg-lebi-primary-soft text-lebi-primary hover:border-lebi-primary/40"
              >
                {t(chip.label)}
              </button>
            ))}
          </div>
        )}

        {/* Textarea — max 5 lines, then scroll */}
        <textarea
          ref={textareaRef}
          value={input}
          onChange={handleInput}
          onKeyDown={handleKeyDown}
          onCompositionStart={() => {
            composingRef.current = true;
          }}
          onCompositionEnd={() => {
            composingRef.current = false;
            justComposedRef.current = true;
            window.setTimeout(() => {
              justComposedRef.current = false;
            }, 80);
          }}
          onPaste={handlePaste}
          onFocus={() => setFocused(true)}
          onBlur={() => setFocused(false)}
          placeholder={
            referenceKnowledge
              ? t("chat.placeholderRefKb")
              : t("chat.placeholder")
          }
          rows={1}
          disabled={isStreaming}
          className="w-full resize-none bg-transparent px-4 pt-3 pb-1 text-sm leading-6 text-lebi-ink focus:outline-none placeholder:text-lebi-ink-muted disabled:opacity-60 overflow-y-auto"
          style={{
            minHeight: TEXTAREA_LINE_PX + 8,
            maxHeight: TEXTAREA_MAX_H,
          }}
        />

        {referenceKnowledge && (
          <p className="px-4 pb-1 text-[11px] text-lebi-ink-muted leading-relaxed">
            {kbEmpty
              ? t("chat.refKbEmpty")
              : t("chat.refKbNarrowHint")}
          </p>
        )}

        <div className="flex items-center gap-1 px-2 pb-2 pt-0.5">
          <input
            ref={fileInputRef}
            type="file"
            multiple
            className="hidden"
            onChange={handleFileChange}
          />
          <Button
            variant="ghost"
            disabled={isStreaming}
            onClick={() => fileInputRef.current?.click()}
            title={t("chat.attachFile")}
          >
            <Paperclip size={15} />
            <span className="hidden sm:inline">{t("chat.attachFile")}</span>
          </Button>

          <button
            type="button"
            onClick={toggleRefKb}
            disabled={isStreaming}
            aria-pressed={referenceKnowledge}
            title={t("chat.refKbTitle")}
            className={[
              "inline-flex items-center gap-1 text-xs px-2.5 py-1.5 rounded-md border select-none transition-colors duration-150 disabled:opacity-40",
              referenceKnowledge
                ? "border-lebi-primary/50 bg-lebi-primary-soft text-lebi-primary font-medium"
                : "border-lebi-line text-lebi-ink bg-lebi-surface hover:bg-lebi-paper",
            ].join(" ")}
          >
            <BookOpen size={14} />
            <span>
              {t("chat.refKb")}
              {" · "}
              {referenceKnowledge ? t("chat.refKbOn") : t("chat.refKbOff")}
            </span>
          </button>

          <div className="flex-1" />

          {isStreaming ? (
            <Button
              variant="danger"
              size="md"
              onClick={cancelStream}
              aria-label={t("chat.stop")}
              title={t("chat.stop")}
            >
              <Square size={14} fill="currentColor" />
              <span className="hidden sm:inline">{t("chat.stop")}</span>
            </Button>
          ) : (
            <Button
              variant="primary"
              size="md"
              onClick={() => void handleSubmit()}
              disabled={!canSend}
              aria-label={t("chat.send")}
              title={t("chat.send")}
            >
              <Send size={14} />
              <span className="hidden sm:inline">{t("chat.send")}</span>
            </Button>
          )}
        </div>

        {isDragOver && (
          <div className="absolute inset-0 flex items-center justify-center rounded-lg bg-lebi-primary-soft pointer-events-none">
            <div className="rounded-md border border-dashed border-lebi-primary px-5 py-3 text-sm text-lebi-primary bg-lebi-surface">
              {t("chat.dropHere")}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

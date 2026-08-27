import { create } from "zustand";
import { invoke, Channel } from "@tauri-apps/api/core";
import type {
  ChatStreamEvent,
  ConfirmAction,
  ContentBlock,
  FileAttachment,
  LoadedSessionData,
  MessageData,
  PendingConfirm,
  SessionSummary,
} from "../types";
import { useUiStore } from "./uiStore";
import { projectMessagesForUi } from "../utils/sessionMessages";
import { titleFromQuestion } from "../utils/userMessage";
import { toast } from "../utils/toast";
import { useLicenseStore } from "./licenseStore";

interface ToolCall {
  id: string;
  name: string;
  result?: string;
  isError?: boolean;
}

interface ChatState {
  sessions: SessionSummary[];
  activeSessionId: string | null;
  messages: MessageData[];
  streamingText: string;
  streamingThinking: string;
  activeToolCalls: ToolCall[];
  isStreaming: boolean;
  inputTokens: number;
  outputTokens: number;
  lastReflection: { summary: string; memoryCount: number; skillCount: number } | null;
  pendingConfirm: PendingConfirm | null;
  proposedSkills: { name: string; description: string; body: string; triggers: string[] }[];
  sessionsLoading: boolean;
  sessionsError: string | null;
  loadError: string | null;
  /** Attachments queued from 材料「用此材料提问」for InputArea to pick up. */
  pendingAttachments: FileAttachment[];
  /** Prefill input box (e.g. from 文件模板「用此模板生成」). */
  pendingInputDraft: string | null;
  /**
   * Bumps when entering draft / new-chat UI so local Composer state resets
   * (input + attachments live in InputArea, not the store).
   */
  composerEpoch: number;

  fetchSessions: () => Promise<void>;
  /**
   * Enter blank chat UI without writing a session file.
   * Session is created on first sendMessage (ensurePersistedSession).
   * Reuses current empty session if already blank.
   */
  newSession: () => Promise<void>;
  loadSession: (path: string) => Promise<void>;
  deleteSession: (path: string) => Promise<void>;
  renameSession: (path: string, title: string) => Promise<void>;
  /** Returns false if session could not be created / send did not start. */
  sendMessage: (
    content: string,
    attachments?: FileAttachment[],
    opts?: { referenceKnowledge?: boolean }
  ) => Promise<boolean>;
  /** Load a workspace-relative file into pending chat attachments. */
  attachFromWorkspace: (relativePath: string) => Promise<void>;
  /** Queue already-read files for InputArea (welcome scene picker). */
  queuePendingAttachments: (files: FileAttachment[]) => void;
  /** Consume and clear pending attachments (for InputArea). */
  takePendingAttachments: () => FileAttachment[];
  setPendingInputDraft: (text: string) => void;
  takePendingInputDraft: () => string | null;
  cancelStream: () => void;
  clearReflection: () => void;
  clearLoadError: () => void;
  respondConfirm: (action: ConfirmAction, reason?: string) => Promise<void>;
  acceptProposedSkill: (name: string) => Promise<void>;
  dismissProposedSkill: (name: string) => void;
}

/** Empty title from backend = new chat; also accept legacy English title. */
export function isNewSessionTitle(title: string | undefined | null): boolean {
  if (!title) return true;
  const t = title.trim();
  return t === "" || t === "New Chat";
}

export const useChatStore = create<ChatState>((set, get) => ({
  sessions: [],
  activeSessionId: null,
  messages: [],
  streamingText: "",
  streamingThinking: "",
  activeToolCalls: [],
  isStreaming: false,
  inputTokens: 0,
  outputTokens: 0,
  lastReflection: null,
  pendingConfirm: null,
  proposedSkills: [],
  sessionsLoading: false,
  sessionsError: null,
  loadError: null,
  pendingAttachments: [],
  pendingInputDraft: null,
  composerEpoch: 0,

  fetchSessions: async () => {
    set({ sessionsLoading: true, sessionsError: null });
    try {
      const sessions = await invoke<SessionSummary[]>("list_sessions");
      set({ sessions, sessionsLoading: false });
    } catch (e) {
      set({
        sessionsLoading: false,
        sessionsError: String(e instanceof Error ? e.message : e),
      });
    }
  },

  newSession: async () => {
    set({ loadError: null });
    const s = get();

    // Already on draft welcome (no session) — just clear composer
    if (!s.activeSessionId) {
      set((st) => ({
        messages: [],
        streamingText: "",
        streamingThinking: "",
        activeToolCalls: [],
        isStreaming: false,
        pendingConfirm: null,
        lastReflection: null,
        composerEpoch: st.composerEpoch + 1,
        // keep pendingInputDraft if caller set it after; bump clears input
      }));
      return;
    }

    // Already on empty persisted session — reuse, no second empty file
    const cur = s.sessions.find((x) => x.id === s.activeSessionId);
    if (
      s.messages.length === 0 &&
      !s.isStreaming &&
      cur &&
      isNewSessionTitle(cur.title)
    ) {
      set((st) => ({
        streamingText: "",
        streamingThinking: "",
        activeToolCalls: [],
        pendingConfirm: null,
        lastReflection: null,
        composerEpoch: st.composerEpoch + 1,
      }));
      return;
    }

    // Leave a real conversation → draft mode (Welcome). No disk write yet.
    set((st) => ({
      activeSessionId: null,
      messages: [],
      streamingText: "",
      streamingThinking: "",
      activeToolCalls: [],
      inputTokens: 0,
      outputTokens: 0,
      isStreaming: false,
      pendingConfirm: null,
      lastReflection: null,
      composerEpoch: st.composerEpoch + 1,
    }));
  },

  loadSession: async (path: string) => {
    set({ loadError: null });
    try {
      const data = await invoke<LoadedSessionData>("load_session", { path });
      set((s) => ({
        activeSessionId: data.id,
        messages: projectMessagesForUi(data.messages),
        inputTokens: data.inputTokens,
        outputTokens: data.outputTokens,
        streamingText: "",
        streamingThinking: "",
        activeToolCalls: [],
        isStreaming: false,
        loadError: null,
        sessions: data.title
          ? s.sessions.map((sess) =>
              sess.id === data.id ? { ...sess, title: data.title as string } : sess
            )
          : s.sessions,
      }));
    } catch (e) {
      set({ loadError: String(e instanceof Error ? e.message : e) });
    }
  },

  renameSession: async (path: string, title: string) => {
    const name = await invoke<string>("rename_session", { path, title });
    set((s) => ({
      sessions: s.sessions.map((sess) =>
        sess.path === path ? { ...sess, title: name } : sess
      ),
    }));
  },

  deleteSession: async (path: string) => {
    try {
      await invoke("delete_session", { path });
      set((s) => {
        const removed = s.sessions.find((sess) => sess.path === path);
        const wasActive = removed?.id === s.activeSessionId;
        const remaining = s.sessions.filter((sess) => sess.path !== path);
        if (!wasActive) {
          return { sessions: remaining };
        }
        // Deleted current → draft welcome (null), not a random session
        return {
          sessions: remaining,
          activeSessionId: null,
          messages: [],
          streamingText: "",
          streamingThinking: "",
          activeToolCalls: [],
          isStreaming: false,
          inputTokens: 0,
          outputTokens: 0,
          composerEpoch: s.composerEpoch + 1,
        };
      });
    } catch (e) {
      set({ loadError: String(e instanceof Error ? e.message : e) });
    }
  },

  sendMessage: async (
    content: string,
    attachments?: FileAttachment[],
    opts?: { referenceKnowledge?: boolean }
  ) => {
    const lic = useLicenseStore.getState().status;
    if (lic && !lic.canUseMain) {
      toast.info(useUiStore.getState().t("license.toastLocked"));
      return false;
    }
    // First user message creates the session on disk (draft → real).
    let activeSessionId = get().activeSessionId;
    if (!activeSessionId) {
      try {
        const session = await invoke<SessionSummary>("new_session");
        set((s) => ({
          sessions: [session, ...s.sessions.filter((x) => x.id !== session.id)],
          activeSessionId: session.id,
          // keep any draft messages empty; first user msg added below
          messages: [],
          inputTokens: 0,
          outputTokens: 0,
          isStreaming: false,
        }));
        activeSessionId = session.id;
      } catch (e) {
        set({ loadError: String(e instanceof Error ? e.message : e) });
        return false;
      }
    }
    if (!activeSessionId) return false;

    const userMsg: MessageData = {
      role: "user",
      content: [{ type: "text", text: content }],
      files: attachments,
      sentAt: new Date().toISOString(),
    };
    set((s) => {
      const isFirstTurn = s.messages.length === 0;
      const derivedTitle = titleFromQuestion(content);
      const nowIso = new Date().toISOString();
      const current = s.sessions.find((sess) => sess.id === activeSessionId);
      const rest = s.sessions.filter((sess) => sess.id !== activeSessionId);
      const bumped = current
        ? {
            ...current,
            updatedAt: nowIso,
            title:
              isFirstTurn && isNewSessionTitle(current.title)
                ? derivedTitle || current.title
                : current.title,
          }
        : null;
      return {
        messages: [...s.messages, userMsg],
        isStreaming: true,
        streamingText: "",
        streamingThinking: "",
        activeToolCalls: [],
        sessions: bumped ? [bumped, ...rest] : s.sessions,
      };
    });

    // Debounce buffer: accumulate text deltas and flush to state at most every 150ms.
    // This prevents ReactMarkdown from re-parsing the entire accumulated text on
    // every tiny character-level delta, which caused severe UI stutter and the
    // "The object can not be found here" React error.
    let textBuffer = "";
    let thinkingBuffer = "";
    let flushTimer: ReturnType<typeof setTimeout> | null = null;
    let thinkingFlushTimer: ReturnType<typeof setTimeout> | null = null;

    const flushText = () => {
      flushTimer = null;
      if (textBuffer) {
        const chunk = textBuffer;
        textBuffer = "";
        set((s) => ({ streamingText: s.streamingText + chunk }));
      }
    };

    const scheduleFlush = () => {
      if (flushTimer) return;
      flushTimer = setTimeout(() => {
        flushText();
      }, 150);
    };

    const flushThinking = () => {
      thinkingFlushTimer = null;
      if (thinkingBuffer) {
        const chunk = thinkingBuffer;
        thinkingBuffer = "";
        set((s) => ({ streamingThinking: s.streamingThinking + chunk }));
      }
    };

    const scheduleThinkingFlush = () => {
      if (thinkingFlushTimer) return;
      thinkingFlushTimer = setTimeout(() => {
        flushThinking();
      }, 150);
    };

    const onEvent = new Channel<ChatStreamEvent>();
    onEvent.onmessage = (event) => {
      switch (event.event) {
        case "textDelta":
          textBuffer += event.data.text;
          scheduleFlush();
          break;
        case "thinkingDelta":
          thinkingBuffer += event.data.text;
          scheduleThinkingFlush();
          break;
        case "toolUseStart":
          set((s) => ({
            activeToolCalls: [
              ...s.activeToolCalls,
              { id: event.data.id, name: event.data.name },
            ],
          }));
          break;
        case "toolUseResult":
          set((s) => ({
            activeToolCalls: s.activeToolCalls.map((tc) =>
              tc.id === event.data.id
                ? {
                    ...tc,
                    result: event.data.content,
                    isError: event.data.isError,
                  }
                : tc
            ),
          }));
          break;
        case "confirmRequired":
          set({
            pendingConfirm: {
              id: event.data.id,
              toolName: event.data.toolName,
              summary: event.data.summary,
            },
          });
          break;
        case "usageUpdate":
          set((s) => ({
            inputTokens: s.inputTokens + event.data.inputTokens,
            outputTokens: s.outputTokens + event.data.outputTokens,
          }));
          break;
        case "fileUnread":
          toast.info(event.data.hint);
          set((s) => {
            const messages = s.messages.map((m, _idx, arr) => {
              const lastUser = [...arr].reverse().find((x) => x.role === "user");
              if (m !== lastUser) return m;
              const hint = event.data.hint;
              const has = m.content.some(
                (b) => b.type === "text" && b.text.includes(hint)
              );
              return {
                ...m,
                content: has
                  ? m.content
                  : [...m.content, { type: "text" as const, text: hint }],
                files: (m.files ?? []).map((f) =>
                  f.name === event.data.name ? { ...f, readWarn: hint } : f
                ),
              };
            });
            return { messages };
          });
          break;
        case "error":
          set((s) => ({
            streamingText:
              s.streamingText +
              `\n\n**${useUiStore.getState().t("chat.errorPrefix")}:** ${event.data.message}`,
          }));
          break;
        case "microReflection":
          set({ lastReflection: event.data });
          break;
        case "skillCandidateProposed":
          set((s) => {
            if (s.proposedSkills.some((p) => p.name === event.data.name)) {
              return {};
            }
            return { proposedSkills: [...s.proposedSkills, event.data] };
          });
          break;
        case "done": {
          // Flush any remaining buffered text and thinking before processing the final message
          flushText();
          flushThinking();
          const state = get();
          const blocks: ContentBlock[] = [];
          if (state.streamingThinking) {
            blocks.push({ type: "thinking", thinking: state.streamingThinking });
          }
          for (const tc of state.activeToolCalls) {
            blocks.push({
              type: "toolUse",
              id: tc.id,
              name: tc.name,
              input: {},
            });
            if (tc.result !== undefined) {
              blocks.push({
                type: "toolResult",
                toolUseId: tc.id,
                content: tc.result,
                isError: tc.isError ?? false,
              });
            }
          }
          // Only add text block if there's actual content (not just whitespace)
          if (state.streamingText.trim()) {
            blocks.push({ type: "text", text: state.streamingText });
          }
          // Don't add an empty assistant message (e.g. after a failed turn)
          if (blocks.length === 0) {
            set({ isStreaming: false });
            break;
          }
          const assistantMsg: MessageData = {
            role: "assistant",
            content: blocks,
          };
          set((s) => ({
            messages: [...s.messages, assistantMsg],
            isStreaming: false,
            streamingText: "",
            streamingThinking: "",
            activeToolCalls: [],
            pendingConfirm: null,
          }));
          break;
        }
      }
    };

    const atts = (attachments ?? []).map((a) => ({
      name: a.name,
      media_type: a.mediaType,
      data: a.data,
    }));
    try {
      await invoke("send_message", {
        sessionId: activeSessionId,
        content,
        attachments: atts,
        referenceKnowledge: opts?.referenceKnowledge ?? false,
        onEvent,
      });
    } catch (err) {
      console.error("send_message invoke failed:", err);
      // Clean up streaming state on error
      const state = get();
      if (state.streamingText.trim()) {
        const errorBlock: ContentBlock = {
          type: "text",
          text: state.streamingText + "\n\n**Error:** " + String(err),
        };
        set((s) => ({
          messages: [...s.messages, { role: "assistant", content: [errorBlock] }],
          isStreaming: false,
          streamingText: "",
          streamingThinking: "",
          activeToolCalls: [],
          pendingConfirm: null,
        }));
      } else {
        const errText = `**${useUiStore.getState().t("chat.errorPrefix")}:** ${String(err)}`;
        set((s) => ({
          messages: [
            ...s.messages,
            { role: "assistant", content: [{ type: "text", text: errText }] },
          ],
          isStreaming: false,
          streamingText: "",
          streamingThinking: "",
          activeToolCalls: [],
          pendingConfirm: null,
        }));
      }
    }
    return true;
  },

  attachFromWorkspace: async (relativePath: string) => {
    const att = await invoke<{
      name: string;
      mediaType: string;
      data: string;
    }>("files_as_attachment", {
      path: relativePath.replace(/\\/g, "/"),
    });
    const normalized: FileAttachment = {
      name: att.name,
      mediaType: att.mediaType || "application/octet-stream",
      data: att.data,
      workspacePath: relativePath.replace(/\\/g, "/"),
    };
    set((s) => ({
      pendingAttachments: [...s.pendingAttachments, normalized],
    }));
  },

  queuePendingAttachments: (files) => {
    if (files.length === 0) return;
    set((s) => ({
      pendingAttachments: [...s.pendingAttachments, ...files],
    }));
  },

  takePendingAttachments: () => {
    const pending = get().pendingAttachments;
    if (pending.length === 0) return [];
    set({ pendingAttachments: [] });
    return pending;
  },

  setPendingInputDraft: (text: string) => {
    set({ pendingInputDraft: text });
  },

  takePendingInputDraft: () => {
    const draft = get().pendingInputDraft;
    if (draft == null) return null;
    set({ pendingInputDraft: null });
    return draft;
  },

  cancelStream: () => {
    const { activeSessionId, streamingText, streamingThinking, activeToolCalls } =
      get();
    if (activeSessionId) {
      // Fire-and-forget cancel; UI must unlock immediately so the lawyer can type again.
      void invoke("cancel_stream", { sessionId: activeSessionId }).catch(() => {});
    }

    // If any partial output exists, keep it as an assistant message so the user
    // does not lose what they already saw.
    const blocks: ContentBlock[] = [];
    if (streamingThinking.trim()) {
      blocks.push({ type: "thinking", thinking: streamingThinking });
    }
    for (const tc of activeToolCalls) {
      blocks.push({
        type: "toolUse",
        id: tc.id,
        name: tc.name,
        input: {},
      });
      if (tc.result !== undefined) {
        blocks.push({
          type: "toolResult",
          toolUseId: tc.id,
          content: tc.result,
          isError: tc.isError ?? false,
        });
      }
    }
    if (streamingText.trim()) {
      blocks.push({ type: "text", text: streamingText });
    }

    set((s) => ({
      messages:
        blocks.length > 0
          ? [...s.messages, { role: "assistant" as const, content: blocks }]
          : s.messages,
      isStreaming: false,
      streamingText: "",
      streamingThinking: "",
      activeToolCalls: [],
      pendingConfirm: null,
    }));
  },

  clearReflection: () => set({ lastReflection: null }),

  clearLoadError: () => set({ loadError: null, sessionsError: null }),

  respondConfirm: async (action, reason) => {
    const pending = get().pendingConfirm;
    if (!pending) return;
    set({ pendingConfirm: null });
    await invoke("respond_confirm", {
      id: pending.id,
      action,
      toolName: pending.toolName,
      reason: reason && reason.trim() ? reason : null,
    });
  },

  acceptProposedSkill: async (name) => {
    const candidate = get().proposedSkills.find((p) => p.name === name);
    if (!candidate) return;
    try {
      await invoke("accept_skill_candidate", {
        name: candidate.name,
        description: candidate.description,
        triggers: candidate.triggers,
        body: candidate.body,
      });
    } finally {
      set((s) => ({ proposedSkills: s.proposedSkills.filter((p) => p.name !== name) }));
    }
  },

  dismissProposedSkill: (name) =>
    set((s) => ({ proposedSkills: s.proposedSkills.filter((p) => p.name !== name) })),
}));

import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import type { CaseSummary, SessionSummary } from "../types";
import { useChatStore } from "./chatStore";
import { useNavStore } from "./navStore";

export type CaseTab =
  | "overview"
  | "tasks"
  | "facts"
  | "timeline"
  | "materials"
  | "evidence"
  | "issues"
  | "basis"
  | "strategy"
  | "decisions"
  | "outputs"
  | "comms";

interface CaseState {
  cases: CaseSummary[];
  selectedId: string | null;
  caseTab: CaseTab;
  loading: boolean;
  fetchCases: () => Promise<void>;
  createCase: (title: string, cause?: string, parties?: string) => Promise<CaseSummary>;
  attachCurrentWork: (caseId: string) => Promise<void>;
  openCase: (id: string) => void;
  setCaseTab: (tab: CaseTab) => void;
  startWorkInCase: (caseId: string) => Promise<void>;
}

export const useCaseStore = create<CaseState>((set, get) => ({
  cases: [],
  selectedId: null,
  caseTab: "overview",
  loading: false,

  fetchCases: async () => {
    set({ loading: true });
    try {
      const cases = await invoke<CaseSummary[]>("list_cases");
      set({ cases, loading: false });
    } catch {
      set({ loading: false });
    }
  },

  createCase: async (title, cause, parties) => {
    const cse = await invoke<CaseSummary>("create_case", {
      title,
      cause: cause || null,
      parties: parties || null,
    });
    set((s) => ({ cases: [cse, ...s.cases.filter((c) => c.id !== cse.id)] }));
    return cse;
  },

  attachCurrentWork: async (caseId) => {
    const chat = useChatStore.getState();
    let path = chat.sessions.find((s) => s.id === chat.activeSessionId)?.path;
    if (!path) {
      const session = await invoke<SessionSummary>("new_session");
      useChatStore.setState((s) => ({
        sessions: [session, ...s.sessions.filter((x) => x.id !== session.id)],
        activeSessionId: session.id,
        messages: [],
      }));
      path = session.path;
    }
    await invoke("attach_work_to_case", { sessionPath: path, caseId });
    useChatStore.setState((s) => ({
      sessions: s.sessions.map((w) =>
        w.path === path ? { ...w, caseId } : w
      ),
    }));
    await get().fetchCases();
  },

  openCase: (id) => {
    set({ selectedId: id, caseTab: "overview" });
    useNavStore.getState().setPanel("case");
  },

  setCaseTab: (tab) => set({ caseTab: tab }),

  startWorkInCase: async (caseId) => {
    const session = await invoke<SessionSummary>("new_session");
    await invoke("attach_work_to_case", {
      sessionPath: session.path,
      caseId,
    });
    session.caseId = caseId;
    useChatStore.setState((s) => ({
      sessions: [{ ...session, caseId }, ...s.sessions.filter((x) => x.id !== session.id)],
      activeSessionId: session.id,
      messages: [],
      composerEpoch: s.composerEpoch + 1,
    }));
    set({ selectedId: caseId });
    useNavStore.getState().setPanel("chat");
  },
}));

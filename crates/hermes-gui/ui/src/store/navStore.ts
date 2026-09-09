import { create } from "zustand";

export type Panel =
  | "work"
  | "chat"
  | "files"
  | "case"
  | "statute"
  | "memory"
  | "skills"
  | "mcp"
  | "settings"
  | "reflect";

interface NavState {
  activePanel: Panel;
  setPanel: (panel: Panel) => void;
}

export const useNavStore = create<NavState>((set) => ({
  activePanel: "work",
  setPanel: (panel) => set({ activePanel: panel }),
}));

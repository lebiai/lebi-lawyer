import { create } from "zustand";
import { normalizeLanguage, translate, type Language, type TranslationKey } from "../i18n";

interface UiState {
  language: Language;
  setLanguage: (language: string) => void;
  t: (key: TranslationKey, params?: Record<string, string | number>) => string;
  /** First-run / after deleting API key. */
  needsSetup: boolean;
  setNeedsSetup: (v: boolean) => void;
}

const makeTranslator =
  (language: Language) =>
  (key: TranslationKey, params?: Record<string, string | number>) =>
    translate(language, key, params);

export const useUiStore = create<UiState>((set) => ({
  language: "zh-CN",
  setLanguage: (language) => {
    const normalized = normalizeLanguage(language);
    set({ language: normalized, t: makeTranslator(normalized) });
  },
  t: makeTranslator("zh-CN"),
  needsSetup: false,
  setNeedsSetup: (v) => set({ needsSetup: v }),
}));

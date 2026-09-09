import { useEffect, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useUiStore } from "../../store/uiStore";
import type { Language } from "../../i18n";
import { toast } from "../../utils/toast";
import { appConfirm } from "../../utils/appDialog";
import { Button, Field, fieldControlClass } from "../ui";
import { LicenseSettingsCard } from "../license/LicenseSettingsCard";
import { UpdateCard } from "../settings/UpdateCard";

interface ConfigView {
  defaultProvider: string;
  model: string;
  maxTokens: number;
  apiKeyMasked: string;
  baseUrl: string;
  reflectMinTurns: number;
  reflectAutoAcceptMemories: boolean;
  contextModelLimit: number;
  permissionsAllow: string[];
  permissionsDeny: string[];
  workspaceRoot: string;
  uiLanguage: Language;
  needsSetup?: boolean;
}

function Section({
  title,
  hint,
  children,
}: {
  title: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <section className="py-5 first:pt-0 border-b border-lebi-line last:border-b-0">
      <h3 className="text-sm font-semibold text-lebi-ink">{title}</h3>
      {hint ? (
        <p className="mt-1 text-xs text-lebi-ink-muted leading-relaxed max-w-2xl">
          {hint}
        </p>
      ) : null}
      <div className="mt-3">{children}</div>
    </section>
  );
}

export function SettingsPanel() {
  const [config, setConfig] = useState<ConfigView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [apiKey, setApiKey] = useState("");
  const [editingKey, setEditingKey] = useState(false);
  const [savingKey, setSavingKey] = useState(false);
  const [language, setLang] = useState<Language>("zh-CN");
  const t = useUiStore((s) => s.t);
  const setLanguage = useUiStore((s) => s.setLanguage);
  const setNeedsSetup = useUiStore((s) => s.setNeedsSetup);

  const load = async () => {
    try {
      const c = await invoke<ConfigView>("get_config");
      setConfig(c);
      setLang(c.uiLanguage === "en-US" ? "en-US" : "zh-CN");
      setApiKey("");
      setEditingKey(!!c.needsSetup);
      setLanguage(c.uiLanguage);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  };

  useEffect(() => {
    void load();
  }, []);

  const saveKey = async () => {
    const key = apiKey.trim();
    if (!key) {
      toast.error(t("setup.error.emptyKey"));
      return;
    }
    setSavingKey(true);
    try {
      await invoke("update_config", {
        update: {
          apiKey: key,
          defaultProvider: "anthropic",
          model: "deepseek-chat",
          baseUrl: "https://api.deepseek.com/anthropic",
        },
      });
      setApiKey("");
      setEditingKey(false);
      setNeedsSetup(false);
      await load();
      toast.success(t("settings.saved"));
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    } finally {
      setSavingKey(false);
    }
  };

  const deleteKey = async () => {
    const ok = await appConfirm(t("settings.deleteKeyConfirm"), {
      title: t("settings.deleteKey"),
      confirmLabel: t("files.dialogConfirm"),
      cancelLabel: t("files.dialogCancel"),
    });
    if (!ok) return;
    try {
      const c = await invoke<ConfigView>("clear_api_key");
      setConfig(c);
      setApiKey("");
      setEditingKey(true);
      setNeedsSetup(true);
      toast.success(t("settings.keyCleared"));
    } catch (e) {
      toast.error(String(e));
    }
  };

  const saveLanguage = async (next: Language) => {
    setLang(next);
    try {
      await invoke("update_config", { update: { uiLanguage: next } });
      setLanguage(next);
      toast.success(t("settings.saved"));
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  if (error && !config) {
    return (
      <div className="flex-1 flex items-center p-8">
        <p className="text-sm text-red-500">{error}</p>
      </div>
    );
  }
  if (!config) {
    return (
      <div className="flex-1 flex items-center p-8">
        <p className="text-sm text-lebi-ink-muted">{t("settings.loading")}</p>
      </div>
    );
  }

  return (
    <div className="flex-1 overflow-y-auto bg-lebi-surface">
      <div className="w-full px-8 py-6">
        <Section title={t("settings.aiTitle")} hint={t("settings.aiHint")}>
          <div className="flex items-center justify-between gap-4 flex-wrap">
            <p className="text-sm text-lebi-ink">
              {config.needsSetup
                ? t("settings.keyEmpty")
                : t("settings.keySet", { key: config.apiKeyMasked })}
            </p>
            <div className="flex items-center gap-2 shrink-0">
              {!config.needsSetup && (
                <Button
                  variant="secondary"
                  onClick={() => setEditingKey((v) => !v)}
                >
                  {editingKey ? t("settings.cancelEdit") : t("settings.changeKey")}
                </Button>
              )}
              <Button
                variant="danger"
                disabled={!!config.needsSetup}
                onClick={() => void deleteKey()}
              >
                {t("settings.deleteKey")}
              </Button>
            </div>
          </div>
          {editingKey && (
            <div className="mt-3 max-w-lg space-y-2">
              <Field label={t("settings.apiKey")}>
                <input
                  type="password"
                  autoFocus
                  value={apiKey}
                  onChange={(e) => setApiKey(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") void saveKey();
                  }}
                  placeholder={t("settings.apiKeyPlaceholder")}
                  className={fieldControlClass}
                />
              </Field>
              <Button
                onClick={() => void saveKey()}
                disabled={savingKey || !apiKey.trim()}
              >
                {savingKey ? t("settings.saving") : t("settings.saveKey")}
              </Button>
            </div>
          )}
        </Section>

        <Section title={t("license.settingsTitle")}>
          <LicenseSettingsCard />
        </Section>

        <Section title={t("update.title")} hint={t("update.hint")}>
          <UpdateCard />
        </Section>

        <details className="py-5">
          <summary className="text-sm font-medium text-lebi-ink-muted cursor-pointer select-none">
            {t("settings.more")}
          </summary>
          <div className="mt-4 space-y-4 max-w-lg">
            <Field label={t("settings.language")} hint={t("settings.languageHint")}>
              <select
                value={language}
                onChange={(e) => void saveLanguage(e.target.value as Language)}
                className={fieldControlClass}
              >
                <option value="zh-CN">简体中文</option>
                <option value="en-US">English</option>
              </select>
            </Field>
            <Field label={t("settings.root")} hint={t("settings.workspaceHelp")}>
              <p className="text-sm font-mono break-all text-lebi-ink-muted">
                {config.workspaceRoot}
              </p>
            </Field>
          </div>
        </details>
      </div>
    </div>
  );
}

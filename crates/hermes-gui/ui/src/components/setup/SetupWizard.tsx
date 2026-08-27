import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useUiStore } from "../../store/uiStore";
import type { Language } from "../../i18n";
import { Button, Field, fieldControlClass } from "../ui";

interface SetupResult {
  needsSetup: boolean;
  uiLanguage: string;
}

const PROVIDERS = [
  {
    id: "anthropic",
    label: "Anthropic (Claude)",
    defaultModel: "claude-sonnet-4-20250514",
    defaultBaseUrl: "https://api.anthropic.com",
  },
  {
    id: "openai",
    label: "OpenAI / 兼容接口",
    defaultModel: "gpt-4o-mini",
    defaultBaseUrl: "https://api.openai.com",
  },
] as const;

interface Props {
  onComplete: () => void;
}

export function SetupWizard({ onComplete }: Props) {
  const t = useUiStore((s) => s.t);
  const setLanguage = useUiStore((s) => s.setLanguage);

  const [provider, setProvider] = useState<(typeof PROVIDERS)[number]["id"]>("anthropic");
  const [apiKey, setApiKey] = useState("");
  const [model, setModel] = useState<string>(PROVIDERS[0].defaultModel);
  const [baseUrl, setBaseUrl] = useState<string>(PROVIDERS[0].defaultBaseUrl);
  const [showAdvanced, setShowAdvanced] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const selectProvider = (id: (typeof PROVIDERS)[number]["id"]) => {
    const p = PROVIDERS.find((x) => x.id === id)!;
    setProvider(id);
    setModel(p.defaultModel);
    setBaseUrl(p.defaultBaseUrl);
  };

  const submit = async () => {
    const key = apiKey.trim();
    if (!key) {
      setError(t("setup.error.emptyKey"));
      return;
    }
    setSaving(true);
    setError(null);
    try {
      const result = await invoke<SetupResult>("complete_setup", {
        setup: {
          apiKey: key,
          defaultProvider: provider,
          model: model.trim() || undefined,
          baseUrl: baseUrl.trim() || undefined,
          uiLanguage: "zh-CN" satisfies Language,
        },
      });
      setLanguage(result.uiLanguage || "zh-CN");
      onComplete();
    } catch (e) {
      setError(String(e instanceof Error ? e.message : e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 z-[100] flex items-center justify-center bg-gray-900/50 backdrop-blur-sm">
      <div className="m-auto w-full max-w-lg rounded-lg bg-lebi-surface shadow-2xl border border-lebi-line p-8">
        <div className="mb-6 text-center">
          <div className="text-2xl font-semibold text-lebi-ink mb-2">
            {t("setup.title")}
          </div>
          <p className="text-sm text-lebi-ink-muted leading-relaxed">
            {t("setup.subtitle")}
          </p>
        </div>

        <div className="space-y-4">
          <Field label={t("setup.provider")}>
            <div className="grid grid-cols-2 gap-2">
              {PROVIDERS.map((p) => (
                <Button
                  key={p.id}
                  variant={provider === p.id ? "primary" : "secondary"}
                  size="md"
                  onClick={() => selectProvider(p.id)}
                >
                  {p.label}
                </Button>
              ))}
            </div>
          </Field>

          <Field
            label={t("setup.apiKey")}
            required
            hint={t("setup.apiKeyHint")}
          >
            <input
              type="password"
              autoFocus
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !saving) submit();
              }}
              placeholder={t("setup.apiKeyPlaceholder")}
              className={fieldControlClass}
            />
          </Field>

          <Button
            variant="ghost"
            size="sm"
            onClick={() => setShowAdvanced((v) => !v)}
          >
            {showAdvanced ? t("setup.hideAdvanced") : t("setup.showAdvanced")}
          </Button>

          {showAdvanced && (
            <div className="space-y-3 pt-1">
              <Field label={t("setup.model")}>
                <input
                  value={model}
                  onChange={(e) => setModel(e.target.value)}
                  className={fieldControlClass}
                />
              </Field>
              <Field label={t("setup.baseUrl")}>
                <input
                  value={baseUrl}
                  onChange={(e) => setBaseUrl(e.target.value)}
                  className={fieldControlClass}
                />
              </Field>
            </div>
          )}

          {error && (
            <div className="text-sm text-red-600 dark:text-red-400 bg-red-50 dark:bg-red-900/20 rounded-lg px-3 py-2">
              {error}
            </div>
          )}

          <Button
            size="md"
            className="w-full"
            disabled={saving}
            onClick={submit}
          >
            {saving ? t("setup.saving") : t("setup.start")}
          </Button>

          <p className="text-xs text-center text-gray-400 leading-relaxed">
            {t("setup.privacy")}
          </p>
        </div>
      </div>
    </div>
  );
}

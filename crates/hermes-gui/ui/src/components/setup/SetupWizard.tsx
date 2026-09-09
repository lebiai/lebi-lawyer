import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useUiStore } from "../../store/uiStore";
import type { Language } from "../../i18n";
import { Button, Field, fieldControlClass } from "../ui";

interface SetupResult {
  needsSetup: boolean;
  uiLanguage: string;
}

interface Props {
  onComplete: () => void;
}

export function SetupWizard({ onComplete }: Props) {
  const t = useUiStore((s) => s.t);
  const setLanguage = useUiStore((s) => s.setLanguage);
  const [apiKey, setApiKey] = useState("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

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
      <div className="m-auto w-full max-w-md rounded-lg bg-lebi-surface shadow-2xl border border-lebi-line p-8">
        <div className="mb-6 text-center">
          <img
            src="./app-logo.png"
            alt=""
            className="mx-auto mb-3 h-12 w-12 rounded-lg ring-1 ring-lebi-line object-cover"
          />
          <div className="text-xl font-semibold text-lebi-ink mb-2">
            {t("setup.title")}
          </div>
          <p className="text-sm text-lebi-ink-muted leading-relaxed">
            {t("setup.subtitle")}
          </p>
        </div>

        <div className="space-y-4">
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
                if (e.key === "Enter" && !saving) void submit();
              }}
              placeholder={t("setup.apiKeyPlaceholder")}
              className={fieldControlClass}
            />
          </Field>

          {error && (
            <div className="text-sm text-red-600 bg-red-50 rounded-md px-3 py-2">
              {error}
            </div>
          )}

          <Button
            size="md"
            className="w-full"
            disabled={saving}
            onClick={() => void submit()}
          >
            {saving ? t("setup.saving") : t("setup.start")}
          </Button>

          <p className="text-xs text-center text-lebi-ink-muted leading-relaxed">
            {t("setup.privacy")}
          </p>
        </div>
      </div>
    </div>
  );
}

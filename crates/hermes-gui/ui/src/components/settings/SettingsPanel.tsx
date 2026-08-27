import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Save, RefreshCw, Plus, X, ChevronDown, ChevronRight } from "lucide-react";
import { useUiStore } from "../../store/uiStore";
import type { Language } from "../../i18n";
import { toast } from "../../utils/toast";
import { appConfirm } from "../../utils/appDialog";
import { Button } from "../ui";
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

interface Form {
  model: string;
  maxTokens: string;
  baseUrl: string;
  apiKey: string;
  reflectMinTurns: string;
  reflectAutoAcceptMemories: boolean;
  contextModelLimit: string;
  permissionsAllow: string[];
  permissionsDeny: string[];
  uiLanguage: Language;
}

function toForm(c: ConfigView): Form {
  return {
    model: c.model,
    maxTokens: String(c.maxTokens),
    baseUrl: c.baseUrl,
    apiKey: "",
    reflectMinTurns: String(c.reflectMinTurns),
    reflectAutoAcceptMemories: c.reflectAutoAcceptMemories,
    contextModelLimit: String(c.contextModelLimit),
    permissionsAllow: [...c.permissionsAllow],
    permissionsDeny: [...c.permissionsDeny],
    uiLanguage: c.uiLanguage === "zh-CN" ? "zh-CN" : "en-US",
  };
}

export function SettingsPanel() {
  const [config, setConfig] = useState<ConfigView | null>(null);
  const [form, setForm] = useState<Form | null>(null);
  const [error, setError] = useState<string | null>(null);

  const [saving, setSaving] = useState(false);
  const [showAdvanced, setShowAdvanced] = useState(false);
  const t = useUiStore((s) => s.t);
  const setLanguage = useUiStore((s) => s.setLanguage);
  const setNeedsSetup = useUiStore((s) => s.setNeedsSetup);

  const load = async () => {
    try {
      const c = await invoke<ConfigView>("get_config");
      setConfig(c);
      setForm(toForm(c));
      setLanguage(c.uiLanguage);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  };

  useEffect(() => {
    load();
  }, []);

  const update = <K extends keyof Form>(k: K, v: Form[K]) => {
    setForm((f) => (f ? { ...f, [k]: v } : f));
  };

  const save = async () => {
    if (!form) return;
    setSaving(true);
    setError(null);
    try {
      const maxTokens = Number(form.maxTokens);
      const minTurns = Number(form.reflectMinTurns);
      const ctxLimit = Number(form.contextModelLimit);
      if (!Number.isFinite(maxTokens) || maxTokens <= 0) {
        throw new Error(t("settings.error.maxTokens"));
      }
      if (!Number.isFinite(minTurns) || minTurns < 0) {
        throw new Error(t("settings.error.minTurns"));
      }
      if (!Number.isFinite(ctxLimit) || ctxLimit <= 0) {
        throw new Error(t("settings.error.contextLimit"));
      }
      await invoke("update_config", {
        update: {
          model: form.model,
          maxTokens,
          baseUrl: form.baseUrl,
          apiKey: form.apiKey.trim() ? form.apiKey : null,
          reflectMinTurns: minTurns,
          reflectAutoAcceptMemories: form.reflectAutoAcceptMemories,
          contextModelLimit: ctxLimit,
          permissionsAllow: form.permissionsAllow,
          permissionsDeny: form.permissionsDeny,
          uiLanguage: form.uiLanguage,
        },
      });
      setLanguage(form.uiLanguage);
      update("apiKey", "");
      toast.success(t("settings.saved"));
    } catch (e) {
      const msg = String(e instanceof Error ? e.message : e);
      setError(msg);
      toast.error(msg);
    } finally {
      setSaving(false);
    }
  };

  if (error && !config) {
    return (
      <div className="flex-1 flex items-center justify-center">
        <p className="text-sm text-red-500">{error}</p>
      </div>
    );
  }
  if (!config || !form) {
    return (
      <div className="flex-1 flex items-center justify-center">
        <p className="text-sm text-lebi-ink-muted">{t("settings.loading")}</p>
      </div>
    );
  }

  return (
    <div className="flex-1 overflow-y-auto">
      <div className="max-w-2xl mx-auto p-6 space-y-6">
        <div className="flex items-center justify-end">
          <div className="flex items-center gap-2">
            <Button
              variant="secondary"
              onClick={load}
              title={t("settings.reloadTitle")}
            >
              <RefreshCw size={12} />
              {t("settings.reload")}
            </Button>
            <Button onClick={save} disabled={saving}>
              <Save size={12} />
              {saving ? t("settings.saving") : t("settings.save")}
            </Button>
          </div>
        </div>

        <section className="space-y-3">
          <h3 className="text-xs font-medium text-lebi-ink-muted uppercase tracking-wide">
            {t("settings.interface")}
          </h3>
          <div className="grid grid-cols-2 gap-4">
            <SelectField
              label={t("settings.language")}
              value={form.uiLanguage}
              onChange={(v) => update("uiLanguage", v as Language)}
              options={[
                { value: "en-US", label: "English" },
                { value: "zh-CN", label: "简体中文" },
              ]}
            />
          </div>
          <p className="text-xs text-lebi-ink-muted">{t("settings.languageHint")}</p>
        </section>

        <LicenseSettingsCard />
        <UpdateCard />

        <section className="space-y-3">
          <h3 className="text-xs font-medium text-lebi-ink-muted uppercase tracking-wide">
            {t("settings.provider")}
          </h3>
          <p className="text-xs text-lebi-ink-muted">
            {t("settings.providerHint", { provider: config.defaultProvider })}
          </p>
          <div className="rounded-lg border border-lebi-line bg-lebi-paper px-3 py-2.5 space-y-2">
            <div className="flex items-center justify-between gap-2 flex-wrap">
              <div>
                <p className="text-sm font-medium text-lebi-ink">{t("settings.apiKey")}</p>
                <p className="text-xs text-lebi-ink-muted mt-0.5">
                  {config.needsSetup
                    ? t("settings.keyEmpty")
                    : t("settings.keySet", { key: config.apiKeyMasked })}
                </p>
              </div>
              <div className="flex items-center gap-1.5">
                <Button
                  variant="secondary"
                  onClick={() => {
                    const el = document.getElementById("settings-api-key");
                    el?.scrollIntoView({ behavior: "smooth", block: "center" });
                    (el as HTMLInputElement | null)?.focus();
                  }}
                >
                  {t("settings.changeKey")}
                </Button>
                <Button
                  variant="danger"
                  disabled={!!config.needsSetup}
                  onClick={async () => {
                    const ok = await appConfirm(t("settings.deleteKeyConfirm"), {
                      title: t("settings.deleteKey"),
                      confirmLabel: t("files.dialogConfirm"),
                      cancelLabel: t("files.dialogCancel"),
                    });
                    if (!ok) return;
                    try {
                      const c = await invoke<ConfigView>("clear_api_key");
                      setConfig(c);
                      setForm(toForm(c));
                      setNeedsSetup(true);
                      toast.success(t("settings.keyCleared"));
                    } catch (e) {
                      toast.error(String(e));
                    }
                  }}
                >
                  {t("settings.deleteKey")}
                </Button>
              </div>
            </div>
            <TextField
              id="settings-api-key"
              label={t("settings.changeKey")}
              value={form.apiKey}
              onChange={(v) => update("apiKey", v)}
              placeholder={t("settings.apiKeyPlaceholder", { key: config.apiKeyMasked })}
              type="password"
            />
            <p className="text-xs text-lebi-ink-muted">{t("settings.apiKeyHint")}</p>
          </div>
          <div className="grid grid-cols-2 gap-4">
            <TextField label={t("settings.model")} value={form.model} onChange={(v) => update("model", v)} />
            <TextField
              label={t("settings.baseUrl")}
              value={form.baseUrl}
              onChange={(v) => update("baseUrl", v)}
            />
          </div>
          <p className="text-xs text-lebi-ink-muted">{t("settings.permissionsHint")}</p>
        </section>

        <section className="space-y-2">
          <h3 className="text-xs font-medium text-lebi-ink-muted uppercase tracking-wide">{t("settings.workspace")}</h3>
          <ReadOnlyField label={t("settings.root")} value={config.workspaceRoot} />
          <p className="text-[11px] text-lebi-ink-muted">{t("settings.workspaceHelp")}</p>
        </section>

        <section className="space-y-3 border-t border-lebi-line pt-4">
          <button
            type="button"
            onClick={() => setShowAdvanced((v) => !v)}
            className="flex items-center gap-1.5 text-xs font-medium text-lebi-ink-muted hover:text-lebi-ink uppercase tracking-wide"
          >
            {showAdvanced ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            {t("settings.advanced")}
          </button>

          {showAdvanced && (
            <div className="space-y-6">
              <div className="grid grid-cols-2 gap-4">
                <TextField
                  label={t("settings.maxTokens")}
                  value={form.maxTokens}
                  onChange={(v) => update("maxTokens", v)}
                  type="number"
                />
                <TextField
                  label={t("settings.modelLimit")}
                  value={form.contextModelLimit}
                  onChange={(v) => update("contextModelLimit", v)}
                  type="number"
                />
              </div>

              <div className="space-y-3">
                <h3 className="text-xs font-medium text-lebi-ink-muted uppercase tracking-wide">
                  {t("settings.reflection")}
                </h3>
                <div className="grid grid-cols-2 gap-4">
                  <TextField
                    label={t("settings.minTurns")}
                    value={form.reflectMinTurns}
                    onChange={(v) => update("reflectMinTurns", v)}
                    type="number"
                  />
                  <div className="flex items-end pb-1">
                    <label className="flex items-center gap-2 text-sm">
                      <input
                        type="checkbox"
                        checked={form.reflectAutoAcceptMemories}
                        onChange={(e) => update("reflectAutoAcceptMemories", e.target.checked)}
                      />
                      {t("settings.autoAcceptMemories")}
                    </label>
                  </div>
                </div>
              </div>

              <div className="space-y-3">
                <h3 className="text-xs font-medium text-lebi-ink-muted uppercase tracking-wide">
                  {t("settings.toolPermissions")}
                </h3>
                <p className="text-xs text-lebi-ink-muted">{t("settings.permissionHelp")}</p>
                <RuleList
                  label={t("settings.allow")}
                  tone="green"
                  rules={form.permissionsAllow}
                  onChange={(rules) => update("permissionsAllow", rules)}
                />
                <RuleList
                  label={t("settings.deny")}
                  tone="red"
                  rules={form.permissionsDeny}
                  onChange={(rules) => update("permissionsDeny", rules)}
                />
              </div>
            </div>
          )}
        </section>
      </div>
    </div>
  );
}

interface TextFieldProps {
  id?: string;
  label: string;
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  type?: "text" | "number" | "password";
  className?: string;
}

function TextField({
  id,
  label,
  value,
  onChange,
  placeholder,
  type = "text",
  className = "",
}: TextFieldProps) {
  return (
    <div className={className}>
      <label className="block text-xs text-lebi-ink-muted mb-1">{label}</label>
      <input
        id={id}
        type={type}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        className="w-full px-3 py-1.5 text-sm rounded-md border border-lebi-line bg-lebi-surface font-mono focus:outline-none focus:ring-2 focus:ring-lebi-primary/30"
      />
    </div>
  );
}

interface SelectFieldProps {
  label: string;
  value: string;
  onChange: (v: string) => void;
  options: { value: string; label: string }[];
}

function SelectField({ label, value, onChange, options }: SelectFieldProps) {
  return (
    <div>
      <label className="block text-xs text-lebi-ink-muted mb-1">{label}</label>
      <select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="w-full px-3 py-1.5 text-sm rounded-md border border-lebi-line bg-lebi-surface focus:outline-none focus:ring-2 focus:ring-lebi-primary/30"
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </div>
  );
}

function ReadOnlyField({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <label className="block text-xs text-lebi-ink-muted mb-1">{label}</label>
      <div className="px-3 py-1.5 text-sm rounded-md border border-lebi-line bg-lebi-paper font-mono break-all">
        {value}
      </div>
    </div>
  );
}

interface RuleListProps {
  label: string;
  tone: "green" | "red";
  rules: string[];
  onChange: (rules: string[]) => void;
}

function RuleList({ label, tone, rules, onChange }: RuleListProps) {
  const [draft, setDraft] = useState("");
  const t = useUiStore((s) => s.t);
  const colors =
    tone === "green"
      ? "bg-green-100 dark:bg-green-900/40 text-green-700 dark:text-green-300"
      : "bg-red-100 dark:bg-red-900/40 text-red-700 dark:text-red-300";

  const add = () => {
    const v = draft.trim();
    if (!v) return;
    if (rules.includes(v)) {
      setDraft("");
      return;
    }
    onChange([...rules, v]);
    setDraft("");
  };

  const remove = (rule: string) => onChange(rules.filter((r) => r !== rule));

  return (
    <div>
      <label className="block text-xs text-lebi-ink-muted mb-1">{label}</label>
      <div className="space-y-1.5">
        {rules.length > 0 && (
          <div className="flex flex-wrap gap-1.5">
            {rules.map((r) => (
              <span
                key={r}
                className={`inline-flex items-center gap-1 text-xs font-mono px-2 py-0.5 rounded ${colors}`}
              >
                {r}
                <button
                  onClick={() => remove(r)}
                  className="opacity-60 hover:opacity-100"
                  title={t("settings.remove")}
                >
                  <X size={10} />
                </button>
              </span>
            ))}
          </div>
        )}
        <div className="flex gap-2">
          <input
            type="text"
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e: React.KeyboardEvent<HTMLInputElement>) => {
              if (e.key === "Enter") {
                e.preventDefault();
                add();
              }
            }}
            placeholder={`e.g. ${tone === "green" ? "read" : "bash:rm *"}`}
            className="flex-1 px-2.5 py-1 text-xs rounded-md border border-lebi-line bg-lebi-surface font-mono focus:outline-none focus:ring-2 focus:ring-lebi-primary/30"
          />
          <button
            onClick={add}
            disabled={!draft.trim()}
            className="inline-flex items-center gap-1 text-xs px-2 py-1 rounded border border-lebi-line hover:bg-lebi-paper disabled:opacity-50"
          >
            <Plus size={11} />
            {t("settings.add")}
          </button>
        </div>
      </div>
    </div>
  );
}

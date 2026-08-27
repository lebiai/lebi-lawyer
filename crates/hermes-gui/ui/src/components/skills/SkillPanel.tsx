import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Trash2,
  Plus,
  Pencil,
  Save,
  X,
  BookOpen,
  Lock,
  Sparkles,
} from "lucide-react";
import { useUiStore } from "../../store/uiStore";
import { Button } from "../ui";
import { toast } from "../../utils/toast";

interface SkillItem {
  name: string;
  description: string;
  triggers: string[];
  scope: string;
  /** industry | user */
  origin: string;
  editable: boolean;
  body: string;
  guide: string;
}

type Mode = "view" | "edit" | "create";

interface DraftSkill {
  name: string;
  description: string;
  triggers: string;
  body: string;
  scope: string;
}

const EMPTY_DRAFT: DraftSkill = {
  name: "",
  description: "",
  triggers: "",
  body: "",
  scope: "User",
};

function toDraft(s: SkillItem): DraftSkill {
  return {
    name: s.name,
    description: s.description,
    triggers: s.triggers.join(", "),
    body: s.body,
    scope: s.scope,
  };
}

/** Friendly labels for preinstalled + marketing skills. */
const SKILL_LABELS: Record<string, string> = {
  "contract-review": "合同审查",
  "case-analysis": "裁判文书分析",
  "legal-memo": "法律备忘录",
  "regulation-check": "合规检查",
  "litigation-strategy": "诉讼策略",
  "wechat-article": "公众号文章",
  "short-video-script": "短视频文案",
  "web-data-collect": "网页信息整理",
  "prompt-engineer": "提示词生成",
  "video-generate": "视频生成（流程）",
};

function skillLabel(name: string): string {
  return SKILL_LABELS[name] ?? name;
}

function isIndustry(s: SkillItem): boolean {
  return s.origin === "industry" || !s.editable;
}

export function SkillPanel() {
  const t = useUiStore((state) => state.t);
  const [skills, setSkills] = useState<SkillItem[]>([]);
  const [selected, setSelected] = useState<SkillItem | null>(null);
  const [mode, setMode] = useState<Mode>("view");
  const [draft, setDraft] = useState<DraftSkill>(EMPTY_DRAFT);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const fetchSkills = async () => {
    const items = await invoke<SkillItem[]>("list_skills");
    setSkills(items);
  };

  useEffect(() => {
    fetchSkills();
  }, []);

  const industrySkills = skills.filter(isIndustry);
  const userSkills = skills.filter((s) => !isIndustry(s));
  const marketingInstalled = userSkills.some((s) =>
    [
      "wechat-article",
      "short-video-script",
      "web-data-collect",
      "prompt-engineer",
      "video-generate",
    ].includes(s.name)
  );

  const installMarketing = async () => {
    setBusy(true);
    setError(null);
    try {
      const n = await invoke<number>("install_marketing_skills");
      await fetchSkills();
      toast.success(
        t("skills.marketingInstalled").replace("{n}", String(n))
      );
    } catch (e) {
      setError(String(e));
      toast.error(String(e));
    } finally {
      setBusy(false);
    }
  };

  const select = (s: SkillItem) => {
    setSelected(s);
    setMode("view");
    setError(null);
  };

  const startCreate = () => {
    setSelected(null);
    setDraft(EMPTY_DRAFT);
    setMode("create");
    setError(null);
  };

  const startEdit = () => {
    if (!selected || !selected.editable) return;
    setDraft(toDraft(selected));
    setMode("edit");
    setError(null);
  };

  const cancel = () => {
    setMode("view");
    setError(null);
  };

  const save = async () => {
    setError(null);
    const triggers = draft.triggers
      .split(",")
      .map((x) => x.trim())
      .filter((x) => x.length > 0);
    if (!draft.name.trim()) {
      setError(t("skills.nameRequired"));
      return;
    }
    setBusy(true);
    try {
      await invoke("save_skill", {
        name: draft.name.trim(),
        description: draft.description.trim(),
        triggers,
        body: draft.body,
        scope: draft.scope,
      });
      await fetchSkills();
      const next = await invoke<SkillItem | null>("get_skill", { name: draft.name.trim() });
      if (next) setSelected(next);
      setMode("view");
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (name: string, scope: string) => {
    try {
      await invoke("delete_skill", { name, scope });
      if (selected?.name === name) {
        setSelected(null);
        setMode("view");
      }
      fetchSkills();
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div className="flex-1 flex h-full">
      <div className="w-64 border-r border-lebi-line flex flex-col">
        <header className="flex items-center justify-between px-4 py-3 border-b border-lebi-line">
          <h2 className="text-lg font-semibold">{t("skills.title")}</h2>
          <button
            onClick={startCreate}
            className="p-1.5 rounded hover:bg-lebi-paper text-lebi-ink-muted"
            title={t("skills.newTitle")}
          >
            <Plus size={16} />
          </button>
        </header>
        <div className="flex-1 overflow-y-auto p-2 space-y-3">
          {skills.length === 0 && (
            <p className="text-sm text-lebi-ink-muted text-center mt-8">{t("skills.empty")}</p>
          )}

          {industrySkills.length > 0 && (
            <SkillGroup
              label={t("skills.groupPreinstalled")}
              skills={industrySkills}
              selected={selected}
              mode={mode}
              onSelect={select}
              showDelete={false}
              t={t}
            />
          )}

          {userSkills.length > 0 && (
            <SkillGroup
              label={t("skills.groupMine")}
              skills={userSkills}
              selected={selected}
              mode={mode}
              onSelect={select}
              showDelete
              onDelete={handleDelete}
              t={t}
            />
          )}

          {industrySkills.length > 0 && userSkills.length === 0 && mode === "view" && (
            <p className="text-[11px] text-lebi-ink-muted px-2 pt-1">{t("skills.mineHint")}</p>
          )}

          <div className="px-2 pt-2 pb-1 border-t border-lebi-line mt-2 space-y-1.5">
            <p className="text-[11px] text-lebi-ink-muted leading-relaxed">
              {t("skills.marketingHint")}
            </p>
            <Button
              type="button"
              className="w-full"
              disabled={busy}
              onClick={() => void installMarketing()}
            >
              <Sparkles size={13} />
              {marketingInstalled
                ? t("skills.marketingUpdate")
                : t("skills.marketingInstall")}
            </Button>
          </div>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-4">
        {error && mode === "view" && (
          <p className="text-sm text-red-500 bg-red-50 dark:bg-red-900/30 border border-red-200 dark:border-red-800 rounded px-3 py-2 mb-4">
            {error}
          </p>
        )}

        {mode === "view" && selected && isIndustry(selected) && (
          <PreinstalledDetail skill={selected} t={t} />
        )}

        {mode === "view" && selected && !isIndustry(selected) && (
          <UserSkillDetail skill={selected} onEdit={startEdit} t={t} />
        )}

        {mode === "view" && !selected && (
          <p className="text-sm text-lebi-ink-muted text-center mt-8">{t("skills.selectHint")}</p>
        )}

        {(mode === "edit" || mode === "create") && (
          <SkillEditor
            draft={draft}
            onChange={setDraft}
            mode={mode}
            busy={busy}
            error={error}
            onSave={save}
            onCancel={cancel}
          />
        )}
      </div>
    </div>
  );
}

function SkillGroup({
  label,
  skills,
  selected,
  mode,
  onSelect,
  showDelete,
  onDelete,
  t,
}: {
  label: string;
  skills: SkillItem[];
  selected: SkillItem | null;
  mode: Mode;
  onSelect: (s: SkillItem) => void;
  showDelete: boolean;
  onDelete?: (name: string, scope: string) => void;
  t: ReturnType<typeof useUiStore.getState>["t"];
}) {
  return (
    <div>
      <p className="px-2 mb-1 text-[11px] font-medium uppercase tracking-wide text-lebi-ink-muted">
        {label}
      </p>
      <div className="space-y-0.5">
        {skills.map((skill) => (
          <div
            key={`${skill.scope}/${skill.name}`}
            className={`group flex items-center gap-2 px-3 py-2 rounded-lg cursor-pointer text-sm ${
              selected?.name === skill.name && mode === "view"
                ? "bg-lebi-primary-soft"
                : "hover:bg-lebi-primary-soft"
            }`}
            onClick={() => onSelect(skill)}
          >
            <span className="truncate flex-1">{skillLabel(skill.name)}</span>
            {!skill.editable && (
              <Lock size={11} className="shrink-0 text-lebi-ink-muted" aria-hidden />
            )}
            {showDelete && onDelete && (
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onDelete(skill.name, skill.scope);
                }}
                className="opacity-0 group-hover:opacity-100 p-1 hover:text-red-500"
                title={t("skills.delete")}
              >
                <Trash2 size={12} />
              </button>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

function PreinstalledDetail({
  skill,
  t,
}: {
  skill: SkillItem;
  t: ReturnType<typeof useUiStore.getState>["t"];
}) {
  return (
    <div className="space-y-4 max-w-2xl">
      <div className="min-w-0">
        <div className="flex items-center gap-2 flex-wrap">
          <h3 className="text-lg font-semibold truncate">{skillLabel(skill.name)}</h3>
          <span className="text-[10px] px-1.5 py-0.5 rounded bg-amber-100 dark:bg-amber-900/40 text-amber-800 dark:text-amber-200">
            {t("skills.badgePreinstalled")}
          </span>
        </div>
        <p className="text-sm text-lebi-ink-muted mt-2 leading-relaxed">
          {skill.description}
        </p>
      </div>

      <div className="flex items-center gap-2 text-xs text-lebi-ink-muted">
        <BookOpen size={14} className="shrink-0" />
        <span>{t("skills.guideTitle")}</span>
      </div>

      <article className="text-sm leading-relaxed text-lebi-ink p-4 rounded-lg bg-lebi-paper border border-lebi-line whitespace-pre-wrap break-words min-h-[8rem]">
        {(skill.guide && skill.guide.trim()) || t("skills.guideMissing")}
      </article>

      <p className="text-xs text-lebi-ink-muted flex items-start gap-1.5">
        <Lock size={12} className="mt-0.5 shrink-0" />
        <span>{t("skills.preinstalledReadonly")}</span>
      </p>

      {skill.triggers.length > 0 && (
        <div>
          <p className="text-xs text-lebi-ink-muted mb-1.5">{t("skills.triggersHint")}</p>
          <div className="flex items-center gap-2 flex-wrap">
            {skill.triggers.map((tr) => (
              <span
                key={tr}
                className="text-xs px-1.5 py-0.5 rounded bg-blue-100 dark:bg-blue-900 text-blue-700 dark:text-blue-300"
              >
                {tr}
              </span>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

function UserSkillDetail({
  skill,
  onEdit,
  t,
}: {
  skill: SkillItem;
  onEdit: () => void;
  t: ReturnType<typeof useUiStore.getState>["t"];
}) {
  return (
    <div className="space-y-4">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <h3 className="text-lg font-semibold truncate">{skillLabel(skill.name)}</h3>
            <span className="text-[10px] px-1.5 py-0.5 rounded bg-lebi-primary-soft text-lebi-ink-muted">
              {t("skills.badgeMine")}
            </span>
          </div>
          <p className="text-sm text-lebi-ink-muted mt-1">{skill.description}</p>
        </div>
        <button
          onClick={onEdit}
          className="shrink-0 inline-flex items-center gap-1 text-xs px-2.5 py-1 rounded border border-lebi-line hover:bg-lebi-paper"
        >
          <Pencil size={12} />
          {t("skills.edit")}
        </button>
      </div>
      <div className="flex items-center gap-2 flex-wrap">
        <span className="text-xs text-lebi-ink-muted">{displayScope(skill.scope, t)}</span>
        {skill.triggers.map((tr) => (
          <span
            key={tr}
            className="text-xs px-1.5 py-0.5 rounded bg-blue-100 dark:bg-blue-900 text-blue-700 dark:text-blue-300"
          >
            {tr}
          </span>
        ))}
      </div>
      {skill.guide.trim() && (
        <div className="space-y-1.5">
          <div className="flex items-center gap-2 text-xs text-lebi-ink-muted">
            <BookOpen size={14} />
            <span>{t("skills.guideTitle")}</span>
          </div>
          <article className="text-sm leading-relaxed whitespace-pre-wrap p-3 rounded-lg bg-lebi-paper border border-lebi-line">
            {skill.guide}
          </article>
        </div>
      )}
      <div className="space-y-1.5">
        <p className="text-xs text-lebi-ink-muted">{t("skills.bodyTitle")}</p>
        <pre className="text-sm whitespace-pre-wrap font-mono p-3 rounded-lg bg-lebi-paper border border-lebi-line overflow-y-auto max-h-[50vh]">
          {skill.body}
        </pre>
      </div>
    </div>
  );
}

interface SkillEditorProps {
  draft: DraftSkill;
  onChange: (d: DraftSkill) => void;
  mode: Mode;
  busy: boolean;
  error: string | null;
  onSave: () => void;
  onCancel: () => void;
}

function SkillEditor({ draft, onChange, mode, busy, error, onSave, onCancel }: SkillEditorProps) {
  const t = useUiStore((state) => state.t);
  const set = <K extends keyof DraftSkill>(k: K, v: DraftSkill[K]) =>
    onChange({ ...draft, [k]: v });

  return (
    <div className="space-y-4 max-w-2xl">
      <div className="flex items-center justify-between">
        <h3 className="text-lg font-semibold">
          {mode === "create" ? t("skills.editorNew") : t("skills.editorEdit")}
        </h3>
        <div className="flex gap-2">
          <Button variant="secondary" onClick={onCancel} disabled={busy}>
            <X size={12} />
            {t("skills.cancel")}
          </Button>
          <Button onClick={onSave} disabled={busy}>
            <Save size={12} />
            {busy ? t("skills.saving") : t("skills.save")}
          </Button>
        </div>
      </div>

      {error && (
        <p className="text-sm text-red-500 bg-red-50 dark:bg-red-900/30 border border-red-200 dark:border-red-800 rounded px-3 py-2">
          {error}
        </p>
      )}

      <div className="space-y-1">
        <label className="block text-xs uppercase tracking-wide text-lebi-ink-muted">
          {t("skills.name")}
        </label>
        <input
          type="text"
          value={draft.name}
          onChange={(e) => set("name", e.target.value)}
          disabled={mode === "edit"}
          placeholder={t("skills.namePlaceholder")}
          className="w-full font-mono rounded-md border border-lebi-line bg-lebi-surface px-3 py-1.5 text-sm focus:outline-none focus:ring-2 focus:ring-lebi-primary/30 disabled:opacity-60"
        />
        <p className="text-[11px] text-lebi-ink-muted">{t("skills.nameHint")}</p>
      </div>

      <div className="space-y-1">
        <label className="block text-xs uppercase tracking-wide text-lebi-ink-muted">
          {t("skills.description")}
        </label>
        <input
          type="text"
          value={draft.description}
          onChange={(e) => set("description", e.target.value)}
          placeholder={t("skills.descriptionPlaceholder")}
          className="w-full rounded-md border border-lebi-line bg-lebi-surface px-3 py-1.5 text-sm focus:outline-none focus:ring-2 focus:ring-lebi-primary/30"
        />
      </div>

      <div className="space-y-1">
        <label className="block text-xs uppercase tracking-wide text-lebi-ink-muted">
          {t("skills.triggers")}
        </label>
        <input
          type="text"
          value={draft.triggers}
          onChange={(e) => set("triggers", e.target.value)}
          placeholder={t("skills.triggersPlaceholder")}
          className="w-full rounded-md border border-lebi-line bg-lebi-surface px-3 py-1.5 text-sm focus:outline-none focus:ring-2 focus:ring-lebi-primary/30"
        />
      </div>

      <div className="space-y-1">
        <label className="block text-xs uppercase tracking-wide text-lebi-ink-muted">
          {t("skills.scope")}
        </label>
        <select
          value={draft.scope}
          onChange={(e) => set("scope", e.target.value)}
          disabled={mode === "edit"}
          className="rounded-md border border-lebi-line bg-lebi-surface px-3 py-1.5 text-sm focus:outline-none focus:ring-2 focus:ring-lebi-primary/30 disabled:opacity-60"
        >
          <option value="User">{t("skills.userScopeOption")}</option>
          <option value="Project">{t("skills.projectScopeOption")}</option>
        </select>
      </div>

      <div className="space-y-1">
        <label className="block text-xs uppercase tracking-wide text-lebi-ink-muted">
          {t("skills.body")}
        </label>
        <textarea
          value={draft.body}
          onChange={(e) => set("body", e.target.value)}
          rows={16}
          className="w-full resize-y rounded-md border border-lebi-line bg-lebi-surface px-3 py-2 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-lebi-primary/30"
        />
      </div>
    </div>
  );
}

function displayScope(scope: string, t: ReturnType<typeof useUiStore.getState>["t"]) {
  return scope === "Project" ? t("scope.project") : t("scope.user");
}

import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Bookmark, BookmarkPlus, MessageSquarePlus, Upload } from "lucide-react";
import { Button, EmptyState } from "../ui";
import { useChatStore } from "../../store/chatStore";
import { useUiStore } from "../../store/uiStore";
import { toast } from "../../utils/toast";
import { askWithMaterial } from "../../utils/askWithMaterial";
import { appConfirm } from "../../utils/appDialog";
import type { MaterialItem } from "../../types";

export type MaterialScope = "work" | "case" | "unfiled";

export function MaterialScopeList({
  scope,
  caseId: caseIdProp,
  onUpload,
  onAsked,
}: {
  scope: MaterialScope;
  caseId?: string | null;
  onUpload: () => void;
  onAsked?: () => void;
}) {
  const t = useUiStore((s) => s.t);
  const activeSessionId = useChatStore((s) => s.activeSessionId);
  const sessionCaseId = useChatStore(
    (s) => s.sessions.find((x) => x.id === s.activeSessionId)?.caseId
  );
  const caseId = caseIdProp ?? sessionCaseId;
  const [items, setItems] = useState<MaterialItem[]>([]);
  const [loading, setLoading] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const list = await invoke<MaterialItem[]>("list_materials", {
        scope,
        sessionId: activeSessionId,
        caseId: caseId ?? null,
      });
      setItems(list);
    } catch (e) {
      toast.error(String(e));
      setItems([]);
    } finally {
      setLoading(false);
    }
  }, [scope, activeSessionId, caseId]);

  useEffect(() => {
    void load();
  }, [load]);

  if (loading) {
    return <p className="px-3 py-4 text-xs text-lebi-ink-muted">{t("chat.loadingSessions")}</p>;
  }
  if (items.length === 0) {
    const empty =
      scope === "work"
        ? t("files.matEmptyWork")
        : scope === "case"
          ? t("files.matEmptyCase")
          : t("files.matEmptyUnfiled");
    return (
      <EmptyState
        title={t("files.matEmptyTitle")}
        description={empty}
        action={
          <Button variant="secondary" size="sm" onClick={onUpload}>
            <Upload size={13} />
            {t("files.uploadHere")}
          </Button>
        }
      />
    );
  }

  return (
    <ul className="flex-1 min-h-0 overflow-y-auto px-1">
      {items.map((m) => (
        <li
          key={m.id}
          className="flex items-center gap-2 px-2 py-2 rounded-md hover:bg-lebi-primary-soft/60 text-sm"
        >
          <span className="flex-1 min-w-0 truncate" title={m.relPath}>
            {m.title}
            {m.persist === "temporary" ? (
              <span className="ml-1.5 text-[10px] text-lebi-ink-muted">{t("files.matTemp")}</span>
            ) : null}
          </span>
          <button
            type="button"
            className="shrink-0 p-1.5 rounded-md text-lebi-ink-muted hover:text-lebi-primary"
            title={t("files.rememberMaterial")}
            onClick={() => {
              void invoke("remember_material", { materialId: m.id, note: null })
                .then(() => toast.success(t("files.rememberedOk")))
                .catch((e) => toast.error(String(e)));
            }}
          >
            <Bookmark size={14} />
          </button>
          <button
            type="button"
            className="shrink-0 p-1.5 rounded-md text-lebi-ink-muted hover:text-lebi-primary text-[10px]"
            title={t("files.toKnowledge")}
            aria-label={t("files.toKnowledge")}
            onClick={() => {
              void (async () => {
                const ok = await appConfirm(t("files.toKnowledgeConfirm"), {
                  title: t("files.toKnowledgeConfirmTitle"),
                  confirmLabel: t("files.toKnowledge"),
                });
                if (!ok) return;
                try {
                  await invoke("confirm_material_knowledge", { materialId: m.id });
                  toast.success(t("files.toKnowledgeOk"));
                } catch (e) {
                  toast.error(String(e));
                }
              })();
            }}
          >
            {t("files.toKnowledge")}
          </button>
          {m.persist === "temporary" && caseId ? (
            <button
              type="button"
              className="shrink-0 p-1.5 rounded-md text-lebi-ink-muted hover:text-lebi-primary"
              title={t("files.promoteToCase")}
              onClick={() => {
                void invoke("promote_material_to_case", {
                  materialId: m.id,
                  caseId,
                })
                  .then(() => {
                    toast.success(t("files.promotedOk"));
                    void load();
                  })
                  .catch((e) => toast.error(String(e)));
              }}
            >
              <BookmarkPlus size={14} />
            </button>
          ) : null}
          <button
            type="button"
            className="shrink-0 p-1.5 rounded-md text-lebi-ink-muted hover:text-lebi-primary"
            title={t("files.askWith")}
            onClick={() => {
              void askWithMaterial(m.relPath, t).then(() => onAsked?.());
            }}
          >
            <MessageSquarePlus size={14} />
          </button>
        </li>
      ))}
    </ul>
  );
}

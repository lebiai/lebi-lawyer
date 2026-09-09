import { Button } from "../ui";
import { useChatStore, isNewSessionTitle } from "../../store/chatStore";
import { useCaseStore } from "../../store/caseStore";
import { useUiStore } from "../../store/uiStore";
import { appChoose, appPrompt } from "../../utils/appDialog";
import { toast } from "../../utils/toast";

function issueHint(json?: string): string {
  if (!json) return "";
  try {
    const o = JSON.parse(json) as { issues?: string[] };
    const n = o.issues?.length ?? 0;
    if (!n) return "";
    return o.issues![0];
  } catch {
    return "";
  }
}

export function CaseStrip() {
  const t = useUiStore((s) => s.t);
  const { sessions, activeSessionId } = useChatStore();
  const { cases, fetchCases, createCase, attachCurrentWork, openCase } =
    useCaseStore();
  const work = sessions.find((s) => s.id === activeSessionId);
  const cse = work?.caseId
    ? cases.find((c) => c.id === work.caseId)
    : undefined;

  const makeNew = async () => {
    const initial =
      work && !isNewSessionTitle(work.title) ? work.title : "";
    const name = await appPrompt(t("case.namePrompt"), initial, {
      title: t("case.makeNew"),
      required: true,
    });
    if (!name) return;
    const created = await createCase(name);
    await attachCurrentWork(created.id);
    toast.success(t("case.attachedOk"));
  };

  const relate = async () => {
    try {
      await fetchCases();
      const list = useCaseStore.getState().cases;
      if (list.length === 0) {
        await makeNew();
        return;
      }
      const choice = await appChoose(t("case.relateMsg"), {
        title: t("case.relateTitle"),
        choices: [
          ...list.slice(0, 12).map((c) => ({ id: c.id, label: c.title })),
          { id: "__new__", label: t("case.makeNew") },
        ],
        cancelLabel: t("files.dialogCancel"),
      });
      if (!choice) return;
      if (choice === "__new__") {
        await makeNew();
        return;
      }
      await attachCurrentWork(choice);
      toast.success(t("case.attachedOk"));
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  if (cse) {
    return (
      <div className="flex items-center gap-2 min-w-0">
        <button
          type="button"
          className="text-xs font-medium text-lebi-primary truncate hover:underline"
          onClick={() => openCase(cse.id)}
          title={t("case.open")}
        >
          {t("case.badge")} · {cse.title}
        </button>
        {issueHint(cse.stateJson) ? (
          <span className="text-[11px] text-lebi-ink-muted truncate max-w-[12rem]">
            {issueHint(cse.stateJson)}
          </span>
        ) : null}
      </div>
    );
  }

  if (!activeSessionId && !work) return null;

  return (
    <Button variant="ghost" size="sm" onClick={() => void relate()}>
      {t("case.relate")}
    </Button>
  );
}

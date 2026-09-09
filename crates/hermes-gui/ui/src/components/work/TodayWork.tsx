import { FolderOpen, Plus } from "lucide-react";
import { Button, PageHeader } from "../ui";
import { useEffect, type ReactNode } from "react";
import { useChatStore, isNewSessionTitle } from "../../store/chatStore";
import { useCaseStore } from "../../store/caseStore";
import { useNavStore } from "../../store/navStore";
import { useUiStore } from "../../store/uiStore";
import { toast } from "../../utils/toast";
import { partitionByToday } from "../../utils/workRecordGroups";
import { appPrompt } from "../../utils/appDialog";
import type { SessionSummary } from "../../types";

/**
 * Home: today's unfinished / finished work and cases.
 * Session switching lives in the sidebar — not duplicated here.
 */
export function TodayWork() {
  const t = useUiStore((s) => s.t);
  const { sessions, sessionsLoading, newSession, loadSession } = useChatStore();
  const setPanel = useNavStore((s) => s.setPanel);
  const { cases, fetchCases, createCase, openCase } = useCaseStore();
  const { today } = partitionByToday(sessions);

  useEffect(() => {
    void fetchCases();
  }, [fetchCases]);

  const startWork = () => {
    setPanel("chat");
    void newSession();
  };

  const newCase = async () => {
    const name = await appPrompt(t("case.namePrompt"), "", {
      title: t("case.new"),
      required: true,
    });
    if (!name) return;
    try {
      const cse = await createCase(name);
      openCase(cse.id);
      toast.success(t("case.createdOk"));
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const openWork = (path: string) => {
    setPanel("chat");
    void loadSession(path);
  };

  const namedToday = today.filter((s) => !isNewSessionTitle(s.title));
  const openToday = namedToday.filter((s) => s.status !== "done");
  const doneToday = namedToday.filter((s) => s.status === "done");

  return (
    <div className="flex flex-col h-full min-h-0 bg-lebi-paper">
      <header className="shrink-0 border-b border-lebi-line bg-lebi-paper">
        <PageHeader
          title={t("today.title")}
          description={t("today.hint")}
          actions={
            <div className="flex items-center gap-1">
              <Button variant="secondary" size="md" onClick={() => void newCase()}>
                {t("case.new")}
              </Button>
              <Button variant="primary" size="md" onClick={startWork}>
                <Plus size={16} strokeWidth={2.25} />
                {t("today.start")}
              </Button>
            </div>
          }
        />
      </header>
      <div className="flex-1 min-h-0 overflow-y-auto bg-lebi-paper text-left">
        <div className="w-full max-w-3xl mx-auto px-8 py-8 space-y-8">
          {sessionsLoading ? (
            <p className="text-sm text-lebi-ink-muted">{t("chat.loadingSessions")}</p>
          ) : (
            <>
              <Section title={t("today.open")}>
                {openToday.length === 0 ? (
                  <p className="text-sm text-lebi-ink-muted">
                    {doneToday.length > 0
                      ? t("today.allCaughtUp")
                      : t("today.noneToday")}
                  </p>
                ) : (
                  <div className="space-y-2">
                    {openToday.map((s) => (
                      <WorkCard
                        key={s.id}
                        session={s}
                        onOpen={openWork}
                        doneLabel={t("work.done")}
                        outputLabel={t("work.output")}
                      />
                    ))}
                  </div>
                )}
              </Section>
              {doneToday.length > 0 ? (
                <Section title={t("today.doneToday")}>
                  <div className="space-y-2">
                    {doneToday.map((s) => (
                      <WorkCard
                        key={s.id}
                        session={s}
                        onOpen={openWork}
                        doneLabel={t("work.done")}
                        outputLabel={t("work.output")}
                      />
                    ))}
                  </div>
                </Section>
              ) : null}
              <Section title={t("case.mine")}>
                {cases.length === 0 ? (
                  <p className="text-sm text-lebi-ink-muted">{t("case.emptyHint")}</p>
                ) : (
                  <div className="space-y-2">
                    {cases.map((c) => (
                      <button
                        key={c.id}
                        type="button"
                        onClick={() => openCase(c.id)}
                        className="w-full text-left bg-lebi-surface border border-lebi-line rounded-lg px-4 py-3.5 hover:border-lebi-primary/35 hover:bg-lebi-primary-soft transition-colors duration-150 flex items-center gap-3"
                      >
                        <FolderOpen
                          size={16}
                          className="text-lebi-ink-muted shrink-0"
                        />
                        <span className="truncate text-[15px] leading-snug text-lebi-ink">
                          {c.title}
                        </span>
                      </button>
                    ))}
                  </div>
                )}
              </Section>
            </>
          )}
        </div>
      </div>
    </div>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <h2 className="text-[13px] font-medium text-lebi-ink mb-3">{title}</h2>
      {children}
    </section>
  );
}

function WorkCard({
  session,
  onOpen,
  doneLabel,
  outputLabel,
}: {
  session: SessionSummary;
  onOpen: (path: string) => void;
  doneLabel: string;
  outputLabel: string;
}) {
  const done = session.status === "done";
  return (
    <button
      type="button"
      onClick={() => onOpen(session.path)}
      className="w-full text-left bg-lebi-surface border border-lebi-line rounded-lg px-4 py-3.5 hover:border-lebi-primary/35 hover:bg-lebi-primary-soft transition-colors duration-150"
    >
      <div
        className={`text-[15px] leading-snug ${
          done ? "text-lebi-ink-muted" : "text-lebi-ink"
        }`}
      >
        {session.title}
      </div>
      {done || session.outputTitle ? (
        <div className="mt-1.5 text-[12px] text-lebi-ink-muted">
          {done ? doneLabel : null}
          {session.outputTitle
            ? `${done ? " · " : ""}${outputLabel} · ${session.outputTitle}`
            : null}
        </div>
      ) : null}
    </button>
  );
}

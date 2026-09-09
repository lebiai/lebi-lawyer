import { useEffect, useRef, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Check,
  ChevronLeft,
  ExternalLink,
  FileText,
  FolderOpen,
  MessageSquarePlus,
  Plus,
  Trash2,
  Upload,
} from "lucide-react";
import { Button, EmptyState, fieldControlClass } from "../ui";
import { useCaseStore, type CaseTab } from "../../store/caseStore";
import { useChatStore, isNewSessionTitle } from "../../store/chatStore";
import { useNavStore } from "../../store/navStore";
import { useUiStore } from "../../store/uiStore";
import { toast } from "../../utils/toast";
import { askWithMaterial } from "../../utils/askWithMaterial";
import type { TranslationKey } from "../../i18n";
import type { CaseWorkspaceView, MaterialItem } from "../../types";

type CaseOutput = {
  id: string;
  kind: string;
  title: string;
  materialId?: string | null;
  workId?: string | null;
  createdAt: string;
  fileName?: string | null;
  fileRelPath?: string | null;
};

type CaseWorkRow = {
  id: string;
  workId?: string;
  title: string;
  status: string;
  path: string;
  outputTitle?: string | null;
};

const TAB_GROUPS: { id: CaseTab; label: TranslationKey }[][] = [
  [{ id: "overview", label: "case.tabOverview" }],
  [
    { id: "tasks", label: "case.tabTasks" },
    { id: "facts", label: "case.tabFacts" },
    { id: "timeline", label: "case.tabTimeline" },
  ],
  [
    { id: "materials", label: "case.tabMaterials" },
    { id: "evidence", label: "case.tabEvidence" },
  ],
  [
    { id: "issues", label: "case.tabIssues" },
    { id: "basis", label: "case.tabBasis" },
    { id: "strategy", label: "case.tabStrategy" },
    { id: "decisions", label: "case.tabDecisions" },
  ],
  [
    { id: "outputs", label: "case.tabOutputs" },
    { id: "comms", label: "case.tabComms" },
  ],
];

const headerFieldClass =
  "bg-transparent border-0 p-0 text-[12px] text-lebi-ink-muted placeholder:text-lebi-ink-muted/50 focus:outline-none focus:text-lebi-ink min-w-[4.5rem]";

function partiesLabel(json: string): string {
  try {
    const arr = JSON.parse(json) as { name?: string }[];
    return arr
      .map((p) => p.name)
      .filter(Boolean)
      .join("、");
  } catch {
    return "";
  }
}

function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const r = reader.result as string;
      const i = r.indexOf(",");
      resolve(i >= 0 ? r.slice(i + 1) : r);
    };
    reader.onerror = () => reject(reader.error ?? new Error("read failed"));
    reader.readAsDataURL(file);
  });
}

async function absoluteFromRel(rel: string): Promise<string> {
  const ws = await invoke<{ root: string }>("files_workspace_info");
  const root = ws.root.replace(/[/\\]+$/, "");
  const r = rel.replace(/^[/\\]+/, "");
  return `${root}/${r}`;
}

function kindLabel(kind: string): string {
  const map: Record<string, string> = {
    legal_opinion: "法律意见",
    "legal-memo": "法律备忘录",
    "contract-review": "合同审查",
    "case-analysis": "裁判文书分析",
    "litigation-strategy": "诉讼策略",
    "regulation-check": "合规检查",
    work_product: "成果",
  };
  return map[kind] || kind || "成果";
}

function roleLabel(role: string): string {
  const map: Record<string, string> = {
    EVIDENCE: "证据",
    FACT_SOURCE: "事实来源",
    CASE_BACKGROUND: "背景",
    LEGAL_BASIS: "法条",
    FINAL_OUTPUT: "成果文件",
    CLIENT_PROVIDED: "当事人提供",
    COURT_PROVIDED: "法院材料",
    OPPOSING_PARTY_PROVIDED: "对方材料",
    DRAFT: "草稿",
    other: "",
  };
  return map[role] || "";
}

export function CaseWorkspace() {
  const t = useUiStore((s) => s.t);
  const { cases, selectedId, fetchCases, caseTab, setCaseTab, startWorkInCase } = useCaseStore();
  const setPanel = useNavStore((s) => s.setPanel);
  const loadSession = useChatStore((s) => s.loadSession);
  const sessions = useChatStore((s) => s.sessions);
  const activeSessionId = useChatStore((s) => s.activeSessionId);
  const cse = cases.find((c) => c.id === selectedId) ?? null;
  const uploadRef = useRef<HTMLInputElement>(null);

  const back = () => setPanel("work");
  const [board, setBoard] = useState<CaseWorkspaceView | null>(null);
  const [outputs, setOutputs] = useState<CaseOutput[]>([]);
  const [mats, setMats] = useState<MaterialItem[]>([]);
  const [caseWorks, setCaseWorks] = useState<CaseWorkRow[]>([]);
  const [title, setTitle] = useState("");
  const [cause, setCause] = useState("");
  const [parties, setParties] = useState("");
  const [stage, setStage] = useState("");

  const reload = async (id: string) => {
    const w = await invoke<CaseWorkspaceView>("get_case_workspace", { id });
    setBoard(w);
    setTitle(w.title);
    setCause(w.cause);
    setStage(w.stage || "");
    setParties(
      w.parties
        .map((p) => p.name)
        .filter(Boolean)
        .join("、")
    );
  };

  const reloadExtras = async (id: string) => {
    const [out, list, works] = await Promise.all([
      invoke<CaseOutput[]>("list_domain_outputs", { caseId: id }).catch(() => [] as CaseOutput[]),
      invoke<MaterialItem[]>("list_materials", { scope: "case", caseId: id }).catch(
        () => [] as MaterialItem[]
      ),
      invoke<CaseWorkRow[]>("list_case_works", { caseId: id }).catch(() => [] as CaseWorkRow[]),
    ]);
    setOutputs(out);
    setMats(list);
    setCaseWorks(works);
  };

  useEffect(() => {
    void fetchCases();
  }, [fetchCases]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        back();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setPanel]);

  useEffect(() => {
    if (!cse) return;
    void reload(cse.id).catch(() => {
      setBoard(null);
      setTitle(cse.title);
      setCause(cse.cause);
      setStage("");
      setParties(partiesLabel(cse.partiesJson));
    });
    void reloadExtras(cse.id);
  }, [cse?.id]);

  if (!cse) {
    return (
      <div className="flex flex-col h-full min-h-0 bg-lebi-paper">
        <header className="shrink-0 border-b border-lebi-line bg-lebi-paper px-3 py-2">
          <Button
            variant="ghost"
            size="icon"
            onClick={back}
            aria-label={t("nav.closePanel")}
            title={t("nav.closePanel")}
          >
            <ChevronLeft size={16} />
          </Button>
        </header>
        <EmptyState
          title={t("case.emptyTitle")}
          description={t("case.emptyHint")}
          action={
            <Button size="md" onClick={() => setPanel("work")}>
              {t("nav.work")}
            </Button>
          }
        />
      </div>
    );
  }

  const saveIdentity = async () => {
    try {
      await invoke("update_case", { id: cse.id, title, cause, parties });
      await invoke("set_case_stage", { id: cse.id, stage });
      await fetchCases();
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const addItem = async (kind: string, body: string, extra?: Record<string, string>) => {
    const text = body.trim();
    if (!text && kind !== "basis" && kind !== "evidence") return;
    try {
      await invoke("add_case_board_item", {
        caseId: cse.id,
        kind,
        body: text,
        extra: extra || null,
      });
      await reload(cse.id);
      if (kind === "evidence") await reloadExtras(cse.id);
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const removeItem = async (kind: string, id: string) => {
    try {
      await invoke("remove_case_board_item", { kind, id, caseId: cse.id });
      await reload(cse.id);
      if (kind === "evidence") await reloadExtras(cse.id);
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const confirmFact = async (id: string) => {
    try {
      await invoke("confirm_case_fact", { id });
      await reload(cse.id);
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const toggleTask = async (id: string, status: string) => {
    try {
      await invoke("set_domain_task_status", {
        id,
        status: status === "done" ? "open" : "done",
      });
      await reload(cse.id);
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const onUploadFiles = async (files: FileList | null) => {
    if (!files?.length) return;
    const names: string[] = [];
    try {
      for (const file of Array.from(files)) {
        const data = await fileToBase64(file);
        await invoke("ingest_material_bytes", {
          name: file.name,
          mime: file.type || "",
          data,
          sessionId: activeSessionId,
          caseId: cse.id,
        });
        names.push(file.name);
      }
      await reloadExtras(cse.id);
      if (names.length > 0) {
        toast.success(t("files.uploadOk", { name: names.join("、") }));
      }
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    } finally {
      if (uploadRef.current) uploadRef.current.value = "";
    }
  };

  const openRel = async (rel: string) => {
    try {
      const abs = await absoluteFromRel(rel);
      await invoke("open_path", { path: abs });
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const revealRel = async (rel: string) => {
    try {
      await invoke("files_reveal", { path: rel });
    } catch (e) {
      toast.error(String(e instanceof Error ? e.message : e));
    }
  };

  const openCaseWork = (path: string) => {
    setPanel("chat");
    void loadSession(path);
  };

  const openOutputWork = (workId: string) => {
    const fromList = caseWorks.find((w) => w.workId === workId);
    if (fromList?.path) {
      openCaseWork(fromList.path);
      return;
    }
    const w = sessions.find((x) => x.workId === workId);
    if (!w?.path) {
      toast.error(t("case.workGone"));
      return;
    }
    openCaseWork(w.path);
  };

  const matName = (id: string) => mats.find((m) => m.id === id)?.title || id;

  const openTasks = (board?.tasks ?? []).filter((x) => x.status !== "done");
  const unconfirmed = (board?.facts ?? []).filter((x) => x.status !== "confirmed");
  const latestDecision = (board?.decisions ?? [])[0];
  const issueLine = (board?.issues ?? [])
    .slice(0, 3)
    .map((i) => i.body)
    .filter(Boolean)
    .join("  ·  ");
  const stockLine =
    mats.length || (board?.evidence ?? []).length || outputs.length
      ? t("case.coverStockLine", {
          m: mats.length,
          e: (board?.evidence ?? []).length,
          o: outputs.length,
        })
      : "";

  return (
    <div className="flex flex-col h-full min-h-0 bg-lebi-paper">
      <header className="shrink-0 border-b border-lebi-line bg-lebi-surface">
        <div className="flex items-start gap-2 px-4 pt-4 pb-3">
          <Button
            variant="ghost"
            size="icon"
            className="mt-0.5 p-2"
            onClick={back}
            aria-label={t("nav.closePanel")}
            title={t("nav.closePanel")}
          >
            <ChevronLeft size={18} />
          </Button>
          <div className="min-w-0 flex-1">
            <input
              className="w-full bg-transparent border-0 p-0 text-[18px] font-semibold tracking-tight text-lebi-ink placeholder:text-lebi-ink-muted/50 focus:outline-none"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              onBlur={() => void saveIdentity()}
              placeholder={t("case.name")}
            />
            <div className="flex flex-wrap items-center gap-x-2 gap-y-0.5 mt-1.5">
              <input
                className={headerFieldClass}
                value={cause}
                onChange={(e) => setCause(e.target.value)}
                onBlur={() => void saveIdentity()}
                placeholder={t("case.headerCausePh")}
              />
              <span className="text-[12px] text-lebi-ink-muted/40">·</span>
              <input
                className={`${headerFieldClass} flex-1 min-w-[8rem]`}
                value={parties}
                onChange={(e) => setParties(e.target.value)}
                onBlur={() => void saveIdentity()}
                placeholder={t("case.headerPartiesPh")}
              />
              <span className="text-[12px] text-lebi-ink-muted/40">·</span>
              <input
                className={headerFieldClass}
                value={stage}
                onChange={(e) => setStage(e.target.value)}
                onBlur={() => void saveIdentity()}
                placeholder={t("case.headerStagePh")}
              />
            </div>
          </div>
          <Button
            variant="primary"
            size="md"
            className="shrink-0 mt-0.5"
            onClick={() => {
              void startWorkInCase(cse.id).catch((e) =>
                toast.error(String(e instanceof Error ? e.message : e))
              );
            }}
          >
            <Plus size={16} strokeWidth={2.25} />
            {t("case.newWork")}
          </Button>
        </div>
        <nav
          className="flex items-end gap-4 px-4 overflow-x-auto"
          style={{ scrollbarWidth: "thin" }}
          aria-label={t("case.title")}
        >
          {TAB_GROUPS.map((group, gi) => (
            <div key={gi} className="flex items-end shrink-0">
              {gi > 0 ? (
                <span className="w-px h-4 bg-lebi-line mr-4 mb-2.5" aria-hidden />
              ) : null}
              {group.map((tab) => (
                <button
                  key={tab.id}
                  type="button"
                  onClick={() => setCaseTab(tab.id)}
                  className={`px-2.5 py-2.5 text-[13px] whitespace-nowrap ${
                    caseTab === tab.id
                      ? "border-b-2 border-lebi-primary text-lebi-primary font-medium"
                      : "border-b-2 border-transparent text-lebi-ink-muted hover:text-lebi-ink"
                  }`}
                >
                  {t(tab.label)}
                </button>
              ))}
            </div>
          ))}
        </nav>
      </header>

      {caseTab === "overview" ? (
        <Pane>
          <div className="bg-lebi-surface border border-lebi-line rounded-lg px-6 py-1">
            {stage.trim() ? (
              <CoverRow label={t("case.coverStage")} value={stage.trim()} />
            ) : null}
            {issueLine ? (
              <CoverRow label={t("case.coverIssues")} value={issueLine} onClick={() => setCaseTab("issues")} />
            ) : null}
            {openTasks[0] ? (
              <CoverRow label={t("case.coverTasks")} value={openTasks[0].title} onClick={() => setCaseTab("tasks")} />
            ) : null}
            {unconfirmed.length > 0 ? (
              <CoverRow
                label={t("case.coverFacts")}
                value={t("case.coverFactsN", { n: unconfirmed.length })}
                onClick={() => setCaseTab("facts")}
              />
            ) : null}
            {latestDecision?.text ? (
              <CoverRow
                label={t("case.coverDecision")}
                value={latestDecision.text}
                onClick={() => setCaseTab("decisions")}
              />
            ) : null}
            {stockLine ? (
              <CoverRow
                label={t("case.coverStock")}
                value={stockLine}
                onClick={() => setCaseTab(mats.length ? "materials" : "outputs")}
              />
            ) : null}
            {!stage.trim() &&
            !issueLine &&
            !openTasks[0] &&
            unconfirmed.length === 0 &&
            !latestDecision?.text &&
            !stockLine ? (
              <p className="text-sm text-lebi-ink-muted py-6">{t("case.coverEmpty")}</p>
            ) : null}
          </div>
          <div className="mt-8">
            <h2 className="text-[13px] font-medium text-lebi-ink mb-3">{t("case.works")}</h2>
            {caseWorks.length === 0 ? (
              <p className="text-sm text-lebi-ink-muted">{t("case.noWorks")}</p>
            ) : (
              <div className="space-y-2">
                {caseWorks.map((w) => {
                  const title = isNewSessionTitle(w.title)
                    ? t("chat.defaultTitle")
                    : w.title;
                  const done = w.status === "done";
                  return (
                    <button
                      key={w.id}
                      type="button"
                      onClick={() => openCaseWork(w.path)}
                      className="w-full text-left bg-lebi-surface border border-lebi-line rounded-lg px-4 py-3.5 hover:border-lebi-primary/35 hover:bg-lebi-primary-soft transition-colors duration-150"
                    >
                      <div
                        className={`text-[15px] leading-snug ${
                          done ? "text-lebi-ink-muted" : "text-lebi-ink"
                        }`}
                      >
                        {title}
                      </div>
                      {done || w.outputTitle ? (
                        <div className="mt-1.5 text-[12px] text-lebi-ink-muted">
                          {done ? t("work.done") : null}
                          {w.outputTitle
                            ? `${done ? " · " : ""}${t("work.output")} · ${w.outputTitle}`
                            : null}
                        </div>
                      ) : null}
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        </Pane>
      ) : null}

      {caseTab === "tasks" ? (
        <Pane
          empty={(board?.tasks ?? []).length === 0 ? t("case.emptyTasks") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.taskPh")}
              onAdd={(body) => addItem("task", body)}
            />
          }
        >
          <div className="space-y-2">
            {(board?.tasks ?? []).map((item) => (
              <Card key={item.id}>
                <label className="flex items-center gap-3 cursor-pointer">
                  <input
                    type="checkbox"
                    className="h-4 w-4 rounded border-lebi-line"
                    checked={item.status === "done"}
                    onChange={() => void toggleTask(item.id, item.status)}
                  />
                  <span
                    className={`flex-1 text-[15px] leading-snug ${
                      item.status === "done" ? "text-lebi-ink-muted line-through" : "text-lebi-ink"
                    }`}
                  >
                    {item.title}
                  </span>
                  <Remove onClick={() => void removeItem("task", item.id)} label={t("case.removeItem")} />
                </label>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "facts" ? (
        <Pane
          empty={(board?.facts ?? []).length === 0 ? t("case.emptyFacts") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.factPh")}
              onAdd={(body) => addItem("fact", body)}
            />
          }
        >
          <div className="space-y-2">
            {(board?.facts ?? []).map((item) => (
              <Card key={item.id}>
                <div className="flex items-start gap-3">
                  <p className="flex-1 text-[15px] leading-relaxed text-lebi-ink">{item.body}</p>
                  {item.status === "confirmed" ? (
                    <Chip>{t("case.factConfirmed")}</Chip>
                  ) : (
                    <Button variant="secondary" size="md" onClick={() => void confirmFact(item.id)}>
                      <Check size={15} />
                      {t("case.confirm")}
                    </Button>
                  )}
                  <Remove onClick={() => void removeItem("fact", item.id)} label={t("case.removeItem")} />
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "timeline" ? (
        <Pane
          empty={(board?.timeline ?? []).length === 0 ? t("case.emptyTimeline") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.timelinePh")}
              extraPlaceholder={t("case.datePh")}
              extraFirst
              onAdd={(body, extra) => addItem("timeline", body, extra ? { occurredAt: extra } : undefined)}
            />
          }
        >
          <ol className="relative pl-1">
            {(board?.timeline ?? []).map((item, i, arr) => (
              <li key={item.id} className="flex gap-4">
                <div className="flex flex-col items-center w-4 shrink-0">
                  <span className="mt-1.5 h-2.5 w-2.5 rounded-full bg-lebi-primary shrink-0" />
                  {i < arr.length - 1 ? (
                    <span className="flex-1 w-px bg-lebi-primary/25 min-h-[2.5rem]" />
                  ) : (
                    <span className="flex-1" />
                  )}
                </div>
                <div className="flex-1 pb-6 min-w-0">
                  <p className="text-[12px] font-medium text-lebi-primary tabular-nums">
                    {item.occurredAt || "—"}
                  </p>
                  <div className="mt-1.5 bg-lebi-surface border border-lebi-line rounded-lg px-4 py-3 flex items-start gap-2">
                    <p className="flex-1 text-[15px] leading-relaxed text-lebi-ink">{item.body}</p>
                    <Remove onClick={() => void removeItem("timeline", item.id)} label={t("case.removeItem")} />
                  </div>
                </div>
              </li>
            ))}
          </ol>
        </Pane>
      ) : null}

      {caseTab === "materials" ? (
        <Pane
          empty={mats.length === 0 ? t("case.noMaterials") : undefined}
          add={
            <>
              <input
                ref={uploadRef}
                type="file"
                className="hidden"
                multiple
                onChange={(e) => void onUploadFiles(e.target.files)}
              />
              <Button variant="secondary" size="md" onClick={() => uploadRef.current?.click()}>
                <Upload size={16} />
                {t("files.uploadHere")}
              </Button>
            </>
          }
        >
          <div className="space-y-2">
            {mats.map((m) => (
              <Card key={m.id}>
                <div className="flex items-center gap-3">
                  <span className="flex h-9 w-9 items-center justify-center rounded-md bg-lebi-primary-soft text-lebi-primary shrink-0">
                    <FileText size={16} />
                  </span>
                  <div className="flex-1 min-w-0">
                    <p className="text-[15px] text-lebi-ink truncate">{m.title}</p>
                    {roleLabel(m.role) ? (
                      <p className="text-[12px] text-lebi-ink-muted mt-0.5">{roleLabel(m.role)}</p>
                    ) : null}
                  </div>
                  <Button
                    variant="secondary"
                    size="md"
                    onClick={() => void openRel(m.relPath)}
                    title={t("case.outputOpenFile")}
                  >
                    <ExternalLink size={15} />
                    {t("case.outputOpenFile")}
                  </Button>
                  <Button
                    variant="secondary"
                    size="md"
                    title={t("files.askWith")}
                    onClick={() => {
                      void askWithMaterial(m.relPath, t).then(() => setPanel("chat"));
                    }}
                  >
                    <MessageSquarePlus size={15} />
                    {t("files.askWith")}
                  </Button>
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "evidence" ? (
        <Pane
          empty={(board?.evidence ?? []).length === 0 ? t("case.evidenceEmpty") : undefined}
          add={
            <EvidenceAdd
              materials={mats}
              facts={board?.facts ?? []}
              t={t}
              onAdd={(materialId, factId, stance) =>
                addItem("evidence", "", { materialId, factId, stance })
              }
            />
          }
        >
          <div className="space-y-2">
            {(board?.evidence ?? []).map((ev, i) => (
              <Card key={ev.id || `${ev.materialId}-${i}`}>
                <div className="flex items-start gap-3">
                  <div className="flex-1 min-w-0">
                    <p className="text-[15px] text-lebi-ink">{matName(ev.materialId)}</p>
                    <div className="mt-2 flex flex-wrap items-center gap-2">
                      <Chip tone={ev.stance === "contradicts" ? "warn" : "navy"}>
                        {ev.stance === "contradicts"
                          ? t("case.evidenceContradicts")
                          : ev.stance === "none"
                            ? t("case.evidenceNone")
                            : t("case.evidenceSupports")}
                      </Chip>
                      <span className="text-lebi-ink-muted/40">→</span>
                      <span className="text-sm text-lebi-ink-muted">
                        {ev.factBody || t("case.evidenceNoFact")}
                      </span>
                    </div>
                  </div>
                  {ev.id ? (
                    <Remove onClick={() => void removeItem("evidence", ev.id)} label={t("case.removeItem")} />
                  ) : null}
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "issues" ? (
        <Pane
          empty={(board?.issues ?? []).length === 0 ? t("case.emptyIssues") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.issuePh")}
              onAdd={(body) => addItem("issue", body)}
            />
          }
        >
          <div className="space-y-2">
            {(board?.issues ?? []).map((item, i) => (
              <Card key={item.id}>
                <div className="flex items-start gap-3">
                  <span className="text-[12px] font-semibold text-lebi-primary tabular-nums w-6 pt-0.5">
                    {String(i + 1).padStart(2, "0")}
                  </span>
                  <p className="flex-1 text-[15px] leading-relaxed text-lebi-ink">{item.body}</p>
                  <Remove onClick={() => void removeItem("issue", item.id)} label={t("case.removeItem")} />
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "basis" ? (
        <Pane
          empty={(board?.legalBasis ?? []).length === 0 ? t("case.emptyBasis") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.basisPh")}
              extraPlaceholder={t("case.citationPh")}
              extraFirst
              onAdd={(body, extra) => addItem("basis", body, extra ? { citation: extra } : undefined)}
            />
          }
        >
          <div className="space-y-2">
            {(board?.legalBasis ?? []).map((item) => (
              <Card key={item.id}>
                <div className="flex items-start gap-3">
                  <div className="flex-1 min-w-0">
                    {item.citation ? (
                      <p className="text-[13px] font-medium text-lebi-primary">{item.citation}</p>
                    ) : null}
                    <p className="text-[15px] leading-relaxed text-lebi-ink mt-1">{item.body}</p>
                  </div>
                  <Remove onClick={() => void removeItem("basis", item.id)} label={t("case.removeItem")} />
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "strategy" ? (
        <Pane
          empty={(board?.strategy ?? []).length === 0 ? t("case.emptyStrategy") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.strategyPh")}
              onAdd={(body) => addItem("strategy", body)}
            />
          }
        >
          <div className="space-y-2">
            {(board?.strategy ?? []).map((item) => (
              <Card key={item.id}>
                <div className="flex items-start gap-3">
                  {item.kind ? <Chip>{item.kind}</Chip> : null}
                  <p className="flex-1 text-[15px] leading-relaxed text-lebi-ink">{item.body}</p>
                  <Remove onClick={() => void removeItem("strategy", item.id)} label={t("case.removeItem")} />
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "decisions" ? (
        <Pane
          empty={(board?.decisions ?? []).length === 0 ? t("case.emptyDecisions") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.decisionPh")}
              extraPlaceholder={t("case.reasonPh")}
              onAdd={(body, extra) => addItem("decision", body, extra ? { reason: extra } : undefined)}
            />
          }
        >
          <div className="space-y-2">
            {(board?.decisions ?? []).map((item) => (
              <Card key={item.id}>
                <div className="flex items-start gap-3">
                  <div className="flex-1 min-w-0">
                    <p className="text-[15px] leading-relaxed text-lebi-ink">{item.text}</p>
                    {item.reason ? (
                      <p className="mt-2 pl-3 border-l-2 border-lebi-primary/30 text-sm text-lebi-ink-muted leading-relaxed">
                        {item.reason}
                      </p>
                    ) : null}
                    {item.actor ? (
                      <p className="mt-2 text-[12px] text-lebi-ink-muted">{item.actor}</p>
                    ) : null}
                  </div>
                  <Remove onClick={() => void removeItem("decision", item.id)} label={t("case.removeItem")} />
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "outputs" ? (
        <Pane empty={outputs.length === 0 ? t("case.outputsEmptyHint") : undefined}>
          <div className="space-y-2">
            {outputs.map((o) => (
              <Card key={o.id}>
                <div className="flex items-center gap-3">
                  <span className="flex h-9 w-9 items-center justify-center rounded-md bg-lebi-primary-soft text-lebi-primary shrink-0">
                    <FileText size={16} />
                  </span>
                  <div className="flex-1 min-w-0">
                    <p className="text-[15px] text-lebi-ink">
                      {o.title}
                    </p>
                    <p className="text-[12px] text-lebi-ink-muted mt-0.5">
                      {kindLabel(o.kind)}
                      {o.createdAt ? ` · ${o.createdAt.slice(0, 10)}` : ""}
                      {o.fileName ? ` · ${o.fileName}` : ` · ${t("case.outputNoFile")}`}
                    </p>
                  </div>
                  {o.fileRelPath ? (
                    <>
                      <Button
                        variant="secondary"
                        size="md"
                        onClick={() => void openRel(o.fileRelPath as string)}
                      >
                        <ExternalLink size={15} />
                        {t("case.outputOpenFile")}
                      </Button>
                      <Button
                        variant="ghost"
                        size="md"
                        title={t("case.outputReveal")}
                        onClick={() => void revealRel(o.fileRelPath as string)}
                      >
                        <FolderOpen size={16} />
                      </Button>
                    </>
                  ) : o.workId ? (
                    <Button variant="secondary" size="md" onClick={() => openOutputWork(o.workId as string)}>
                      {t("case.outputOpenWork")}
                    </Button>
                  ) : null}
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}

      {caseTab === "comms" ? (
        <Pane
          empty={(board?.communications ?? []).length === 0 ? t("case.emptyComms") : undefined}
          add={
            <AddBar
              addLabel={t("case.addQuiet")}
              placeholder={t("case.commPh")}
              extraPlaceholder={t("case.channelPh")}
              extraFirst
              onAdd={(body, extra) => addItem("comm", body, extra ? { channel: extra } : undefined)}
            />
          }
        >
          <div className="space-y-2">
            {(board?.communications ?? []).map((item) => (
              <Card key={item.id}>
                <div className="flex items-start gap-3">
                  <div className="flex-1 min-w-0">
                    <div className="flex flex-wrap items-center gap-2 mb-1.5">
                      {item.channel ? <Chip>{item.channel}</Chip> : null}
                      {item.occurredAt ? (
                        <span className="text-[12px] text-lebi-ink-muted tabular-nums">{item.occurredAt}</span>
                      ) : null}
                    </div>
                    <p className="text-[15px] leading-relaxed text-lebi-ink">{item.body}</p>
                  </div>
                  <Remove onClick={() => void removeItem("comm", item.id)} label={t("case.removeItem")} />
                </div>
              </Card>
            ))}
          </div>
        </Pane>
      ) : null}
    </div>
  );
}

function Pane({
  children,
  empty,
  add,
}: {
  children?: ReactNode;
  empty?: string;
  add?: ReactNode;
}) {
  return (
    <div className="flex-1 min-h-0 overflow-y-auto bg-lebi-paper text-left">
      <div className="w-full max-w-3xl mx-auto px-8 py-8">
        {empty ? <p className="text-sm text-lebi-ink-muted mb-4">{empty}</p> : children}
        {add ? <div className="mt-5">{add}</div> : null}
      </div>
    </div>
  );
}

function Card({ children }: { children: ReactNode }) {
  return (
    <div className="bg-lebi-surface border border-lebi-line rounded-lg px-4 py-3.5">{children}</div>
  );
}

function Chip({
  children,
  tone = "navy",
}: {
  children: ReactNode;
  tone?: "navy" | "warn" | "muted";
}) {
  const cls =
    tone === "warn"
      ? "bg-amber-50 text-amber-900 border-amber-200/80"
      : tone === "muted"
        ? "bg-lebi-paper text-lebi-ink-muted border-lebi-line"
        : "bg-lebi-primary-soft text-lebi-primary border-transparent";
  return (
    <span className={`inline-flex items-center text-[11px] font-medium px-2 py-0.5 rounded-full border ${cls}`}>
      {children}
    </span>
  );
}

function CoverRow({
  label,
  value,
  onClick,
}: {
  label: string;
  value: string;
  onClick?: () => void;
}) {
  const inner = (
    <>
      <span className="w-20 shrink-0 text-[12px] text-lebi-ink-muted pt-0.5">{label}</span>
      <span className="flex-1 text-[15px] text-lebi-ink leading-relaxed">{value}</span>
    </>
  );
  const cls = "w-full flex gap-6 py-3.5 text-left border-b border-lebi-line/70 last:border-b-0";
  if (onClick) {
    return (
      <button type="button" className={`${cls} hover:bg-lebi-primary-soft/40 -mx-6 px-6`} onClick={onClick}>
        {inner}
      </button>
    );
  }
  return <div className={cls}>{inner}</div>;
}

function Remove({ onClick, label }: { onClick: () => void; label: string }) {
  return (
    <Button variant="ghost" size="icon" className="p-2 shrink-0" onClick={onClick} title={label} aria-label={label}>
      <Trash2 size={16} />
    </Button>
  );
}

function AddBar({
  addLabel,
  placeholder,
  extraPlaceholder,
  extraFirst,
  onAdd,
}: {
  addLabel: string;
  placeholder: string;
  extraPlaceholder?: string;
  extraFirst?: boolean;
  onAdd: (body: string, extra?: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [body, setBody] = useState("");
  const [extra, setExtra] = useState("");
  const submit = () => {
    onAdd(body, extra);
    setBody("");
    setExtra("");
    setOpen(false);
  };
  if (!open) {
    return (
      <Button variant="secondary" size="md" onClick={() => setOpen(true)}>
        <Plus size={16} />
        {addLabel}
      </Button>
    );
  }
  return (
    <div className="bg-lebi-surface border border-lebi-line rounded-lg p-3 flex flex-col sm:flex-row gap-2">
      {extraPlaceholder && extraFirst ? (
        <input
          className={`${fieldControlClass} sm:w-36`}
          value={extra}
          onChange={(e) => setExtra(e.target.value)}
          placeholder={extraPlaceholder}
        />
      ) : null}
      <input
        autoFocus
        className={fieldControlClass}
        value={body}
        onChange={(e) => setBody(e.target.value)}
        placeholder={placeholder}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            submit();
          }
          if (e.key === "Escape") {
            setOpen(false);
            setBody("");
            setExtra("");
          }
        }}
      />
      {extraPlaceholder && !extraFirst ? (
        <input
          className={`${fieldControlClass} sm:w-40`}
          value={extra}
          onChange={(e) => setExtra(e.target.value)}
          placeholder={extraPlaceholder}
        />
      ) : null}
      <Button variant="primary" size="md" onClick={submit}>
        {addLabel}
      </Button>
    </div>
  );
}

function EvidenceAdd({
  materials,
  facts,
  t,
  onAdd,
}: {
  materials: MaterialItem[];
  facts: { id: string; body: string }[];
  t: (k: TranslationKey) => string;
  onAdd: (materialId: string, factId: string, stance: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [materialId, setMaterialId] = useState("");
  const [factId, setFactId] = useState("");
  const [stance, setStance] = useState("supports");
  if (!open) {
    return (
      <Button variant="secondary" size="md" onClick={() => setOpen(true)}>
        <Plus size={16} />
        {t("case.addQuiet")}
      </Button>
    );
  }
  return (
    <div className="bg-lebi-surface border border-lebi-line rounded-lg p-3 flex flex-col gap-2">
      <div className="flex flex-col sm:flex-row gap-2">
        <select className={fieldControlClass} value={materialId} onChange={(e) => setMaterialId(e.target.value)}>
          <option value="">{t("case.pickMaterial")}</option>
          {materials.map((m) => (
            <option key={m.id} value={m.id}>
              {m.title}
            </option>
          ))}
        </select>
        <select className={fieldControlClass} value={factId} onChange={(e) => setFactId(e.target.value)}>
          <option value="">{t("case.pickFact")}</option>
          {facts.map((f) => (
            <option key={f.id} value={f.id}>
              {f.body}
            </option>
          ))}
        </select>
        <select
          className={`${fieldControlClass} sm:w-28`}
          value={stance}
          onChange={(e) => setStance(e.target.value)}
        >
          <option value="supports">{t("case.evidenceSupports")}</option>
          <option value="contradicts">{t("case.evidenceContradicts")}</option>
          <option value="none">{t("case.evidenceNone")}</option>
        </select>
      </div>
      <div>
        <Button
          variant="primary"
          size="md"
          onClick={() => {
            if (!materialId) return;
            onAdd(materialId, factId, stance);
            setMaterialId("");
            setFactId("");
            setStance("supports");
            setOpen(false);
          }}
        >
          {t("case.addQuiet")}
        </Button>
      </div>
    </div>
  );
}

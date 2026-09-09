import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Folder,
  FileText,
  RefreshCw,
  FolderPlus,
  Search,
  Trash2,
  Pencil,
  FolderOpen,
  Copy,
  ChevronRight,
  Home,
  ExternalLink,
  MessageSquarePlus,
  FileStack,
  Wand2,
  Upload,
  BookmarkPlus,
} from "lucide-react";
import { useUiStore } from "../../store/uiStore";
import { useChatStore, isNewSessionTitle } from "../../store/chatStore";
import {
  confirmTemplateImport,
  importTemplateFromBytes,
  importTemplateFromWorkspace,
  isOfficeTemplateExt,
  revealGeneratedFolder,
} from "../../utils/fileTemplates";
import { appConfirm, appPrompt } from "../../utils/appDialog";
import { toast } from "../../utils/toast";
import { askWithMaterial } from "../../utils/askWithMaterial";
import { lawyerTemplateDraft } from "../../utils/templateStart";
import { confirmWorkTarget } from "../../utils/workTarget";
import type { MaterialItem } from "../../types";
import { Button, EmptyState } from "../ui";
import { useCaseStore } from "../../store/caseStore";
import { useNavStore } from "../../store/navStore";
import { MaterialScopeList, type MaterialScope } from "./MaterialScopeList";

interface FileEntry {
  name: string;
  path: string;
  relativePath: string;
  isDir: boolean;
  isSymlink: boolean;
  size: number;
  modifiedAt: string;
  mimeType: string;
  extension: string;
}

interface FilePreview {
  entry: FileEntry;
  previewType: string;
  content: string;
  truncated: boolean;
}

interface WorkspaceInfo {
  root: string;
  uploadsRel: string;
  documentsRel: string;
}

interface SearchHit {
  entry: FileEntry;
  matchContext?: string | null;
  matchType: string;
}

/** User Word/Excel mother template (模板库). */
interface FileTemplateItem {
  id: string;
  name: string;
  aliases: string[];
  tags: string[];
  sourceKind: string;
  fileExt: string;
  mime: string;
  createdAt: string;
  updatedAt: string;
  notes: string;
  /** Blank form fields detected in the mother (标签空栏). */
  fillSlots?: string[];
}

function formatSize(n: number, isDir: boolean): string {
  if (isDir) return "—";
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

function formatTime(iso: string): string {
  try {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return iso.slice(0, 16);
    return d.toLocaleString("zh-CN", {
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return "";
  }
}

/** Parent of a relative path; "" = workspace root. */
function parentRel(rel: string): string {
  const p = rel.replace(/\\/g, "/").replace(/\/+$/, "");
  if (!p || p === ".") return "";
  const i = p.lastIndexOf("/");
  return i <= 0 ? "" : p.slice(0, i);
}

function joinRel(base: string, name: string): string {
  if (!base) return name;
  return `${base.replace(/\/+$/, "")}/${name}`;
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

type Surface = "work" | "case" | "unfiled" | "files" | "templates";

export function FilePanel() {
  const t = useUiStore((s) => s.t);
  const setPanel = useNavStore((s) => s.setPanel);
  const setPendingInputDraft = useChatStore((s) => s.setPendingInputDraft);
  const [ws, setWs] = useState<WorkspaceInfo | null>(null);
  const [matEpoch, setMatEpoch] = useState(0);
  const [cwd, setCwd] = useState("documents");
  const [unfiledCount, setUnfiledCount] = useState(0);
  const activeSessionId = useChatStore((s) => s.activeSessionId);
  const session = useChatStore((s) =>
    s.sessions.find((x) => x.id === s.activeSessionId)
  );
  const selectedCaseId = useCaseStore((s) => s.selectedId);
  const cases = useCaseStore((s) => s.cases);
  /** Case of the current work; leftover selected case only when no work is open. */
  const caseId = activeSessionId ? (session?.caseId ?? null) : selectedCaseId;
  const hasWork = Boolean(activeSessionId);
  const hasCase = Boolean(caseId);
  const hasContext = hasWork || hasCase;
  const [surface, setSurface] = useState<Surface>(() =>
    activeSessionId ? "work" : caseId ? "case" : "work"
  );
  const contextKey = `${activeSessionId ?? ""}:${caseId ?? ""}`;
  const prevContextKey = useRef(contextKey);
  useEffect(() => {
    if (prevContextKey.current === contextKey) return;
    prevContextKey.current = contextKey;
    setSurface((cur) => {
      if (cur === "unfiled" || cur === "files" || cur === "templates") return cur;
      return activeSessionId ? "work" : caseId ? "case" : "work";
    });
  }, [contextKey, activeSessionId, caseId]);
  const viewMode: "materials" | "files" | "templates" =
    surface === "templates" ? "templates" : surface === "files" ? "files" : "materials";
  const matScope: MaterialScope =
    surface === "case" ? "case" : surface === "unfiled" ? "unfiled" : "work";
  const [entries, setEntries] = useState<FileEntry[]>([]);
  const [fileTemplates, setFileTemplates] = useState<FileTemplateItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [query, setQuery] = useState("");
  const [searchHits, setSearchHits] = useState<SearchHit[] | null>(null);
  const [preview, setPreview] = useState<FilePreview | null>(null);
  const [busy, setBusy] = useState(false);
  const uploadInputRef = useRef<HTMLInputElement>(null);
  /** Upload into current folder (uploads / documents), not template library. */
  const materialUploadRef = useRef<HTMLInputElement>(null);

  const loadList = useCallback(async (path: string) => {
    setLoading(true);
    setSearchHits(null);
    try {
      const list = await invoke<FileEntry[]>("files_list", { path: path || null });
      setEntries(list);
    } catch (e) {
      toast.error(String(e));
      setEntries([]);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    invoke<WorkspaceInfo>("files_workspace_info")
      .then((info) => {
        setWs(info);
        setCwd(info.documentsRel);
        return undefined;
      })
      .catch((e) => toast.error(String(e)));
  }, [loadList]);

  useEffect(() => {
    if (viewMode !== "files") return;
    if (searchHits !== null) return;
    loadList(cwd);
  }, [cwd, loadList, searchHits, viewMode]);

  useEffect(() => {
    invoke<MaterialItem[]>("list_materials", { scope: "unfiled" })
      .then((list) => setUnfiledCount(list.length))
      .catch(() => setUnfiledCount(0));
  }, [matEpoch]);

  const loadFileTemplates = useCallback(async () => {
    setLoading(true);
    try {
      const list = await invoke<FileTemplateItem[]>("file_templates_list");
      setFileTemplates(list);
    } catch (e) {
      toast.error(String(e));
      setFileTemplates([]);
    } finally {
      setLoading(false);
    }
  }, []);

  const go = (path: string) => {
    setSurface("files");
    setQuery("");
    setSearchHits(null);
    setPreview(null);
    setCwd(path);
  };

  const onIngestMaterialFiles = async (files: FileList | null) => {
    if (!files?.length) return;
    setBusy(true);
    try {
      const names: string[] = [];
      for (const file of Array.from(files)) {
        if (file.size > 20 * 1024 * 1024) {
          toast.error(t("chat.fileTooLarge", { names: file.name, limit: "20" }));
          continue;
        }
        const data = await fileToBase64(file);
        await invoke("ingest_material_bytes", {
          name: file.name,
          mime: file.type || "",
          data,
          sessionId: surface === "unfiled" ? null : activeSessionId,
          caseId: surface === "case" ? caseId ?? null : null,
        });
        names.push(file.name);
      }
      setMatEpoch((n) => n + 1);
      if (names.length > 0) {
        toast.success(t("files.uploadOk", { name: names.join("、") }));
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
      if (materialUploadRef.current) materialUploadRef.current.value = "";
    }
  };

  const showTemplates = () => {
    setSurface("templates");
    setQuery("");
    setSearchHits(null);
    setPreview(null);
    loadFileTemplates();
  };

  const useFileTemplate = async (tpl: FileTemplateItem) => {
    setBusy(true);
    try {
      const target = await confirmWorkTarget(t);
      if (!target) return;
      setPendingInputDraft(
        lawyerTemplateDraft({
          name: tpl.name,
          fileExt: tpl.fileExt,
          fillSlots: tpl.fillSlots,
        })
      );
      toast.success(t("files.templateReady", { name: tpl.name }));
    } finally {
      setBusy(false);
    }
  };

  /** Offline path: copy mother → documents/generated without AI (never touches library file). */
  const copyMotherToMaterials = async (tpl: FileTemplateItem) => {
    setBusy(true);
    try {
      const r = await invoke<{
        relativePath: string;
        absolutePath: string;
        notes: string[];
        opened?: boolean;
      }>("file_templates_render", {
        idOrName: tpl.id,
        contentMarkdown: null,
        outputName: null,
      });
      const openedHint = r.opened ? t("files.templateOpened") : "";
      toast.success(
        `${t("files.templateCopied", { path: r.relativePath })}${
          openedHint ? ` · ${openedHint}` : ""
        }`
      );
      if (!r.opened) {
        try {
          await invoke("files_reveal", { path: r.relativePath });
        } catch {
          /* best-effort */
        }
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
    }
  };

  const sourceKindLabel = (kind: string) => {
    switch (kind) {
      case "upload":
        return t("files.templateSource.upload");
      case "from_chat":
        return t("files.templateSource.from_chat");
      case "from_document":
        return t("files.templateSource.from_document");
      default:
        return t("files.templateSource.other");
    }
  };

  const renameFileTemplate = async (tpl: FileTemplateItem) => {
    const name = await appPrompt(t("files.templateNamePrompt"), tpl.name, {
      title: t("files.rename"),
      required: true,
    });
    if (!name || name === tpl.name) return;
    setBusy(true);
    try {
      await invoke("file_templates_rename", { id: tpl.id, name });
      await loadFileTemplates();
      toast.success(t("files.opOk"));
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
    }
  };

  const deleteFileTemplate = async (tpl: FileTemplateItem) => {
    const ok = await appConfirm(t("files.templateDeleteConfirm", { name: tpl.name }), {
      title: t("files.delete"),
      confirmLabel: t("files.dialogConfirm"),
      cancelLabel: t("files.dialogCancel"),
    });
    if (!ok) return;
    setBusy(true);
    try {
      await invoke("file_templates_delete", { id: tpl.id });
      await loadFileTemplates();
      toast.success(t("files.opOk"));
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
    }
  };

  const onUploadTemplateFiles = async (files: FileList | null) => {
    if (!files?.length) return;
    setBusy(true);
    try {
      let lastName = "";
      for (const file of Array.from(files)) {
        if (!isOfficeTemplateExt(file.name)) {
          toast.error(t("files.templateExtHint"));
          continue;
        }
        const defaultName = file.name.replace(/\.[^.]+$/, "");
        const name = await confirmTemplateImport(defaultName, t);
        if (!name) continue;
        const data = await fileToBase64(file);
        const meta = await importTemplateFromBytes(name, file.name, data);
        lastName = meta.name;
      }
      await loadFileTemplates();
      if (lastName) {
        toast.success(t("files.templateUploaded", { name: lastName }));
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
      if (uploadInputRef.current) uploadInputRef.current.value = "";
    }
  };

  const saveAsTemplate = async (e: FileEntry) => {
    if (e.isDir) return;
    if (!isOfficeTemplateExt(e.name)) {
      toast.error(t("files.templateExtHint"));
      return;
    }
    const defaultName = e.name.replace(/\.[^.]+$/, "");
    const name = await confirmTemplateImport(defaultName, t);
    if (!name) return;
    setBusy(true);
    try {
      const meta = await importTemplateFromWorkspace(
        e.relativePath.replace(/\\/g, "/"),
        name
      );
      setSurface("templates");
      await loadFileTemplates();
      toast.success(t("files.templateUploaded", { name: meta.name }));
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  };

  /** Upload files into current materials folder (uploads or documents). */
  const onUploadMaterialFiles = async (files: FileList | null) => {
    if (!files?.length) return;
    setBusy(true);
    try {
      const base = cwd || "uploads";
      const names: string[] = [];
      for (const file of Array.from(files)) {
        if (file.size > 20 * 1024 * 1024) {
          toast.error(t("chat.fileTooLarge", { names: file.name, limit: "20" }));
          continue;
        }
        const data = await fileToBase64(file);
        const safeName = file.name.replace(/[\\/:*?"<>|]/g, "_");
        const rel = joinRel(base, safeName);
        const entry = await invoke<FileEntry>("files_write_bytes", {
          path: rel,
          data,
        });
        names.push(entry.name);
      }
      await loadList(cwd);
      if (names.length > 0) {
        toast.success(t("files.uploadOk", { name: names.join("、") }));
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
      if (materialUploadRef.current) materialUploadRef.current.value = "";
    }
  };

  const openGenerated = async () => {
    setBusy(true);
    try {
      // Ensure workspace dirs (incl. documents/generated), then list + Finder
      await invoke("files_workspace_info");
      await go("documents/generated");
      try {
        await revealGeneratedFolder();
      } catch {
        // empty dir is fine — list still works
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
    }
  };

  const openEntry = async (e: FileEntry) => {
    if (e.isDir) {
      go(e.relativePath.replace(/\\/g, "/"));
      return;
    }
    try {
      const p = await invoke<FilePreview>("files_preview", {
        path: e.relativePath.replace(/\\/g, "/"),
      });
      setPreview(p);
    } catch (err) {
      toast.error(String(err));
    }
  };

  const runSearch = async () => {
    const q = query.trim();
    if (!q) {
      setSearchHits(null);
      loadList(cwd);
      return;
    }
    setLoading(true);
    try {
      const hits = await invoke<SearchHit[]>("files_search", {
        keyword: q,
        path: null,
      });
      setSearchHits(hits);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  };

  const mkdir = async () => {
    const name = await appPrompt(t("files.mkdirPrompt"), "", {
      title: t("files.mkdir"),
      required: true,
    });
    if (!name) return;
    setBusy(true);
    try {
      await invoke("files_mkdir", { path: joinRel(cwd, name) });
      await loadList(cwd);
      toast.success(t("files.opOk"));
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(false);
    }
  };

  const rename = async (e: FileEntry) => {
    const name = await appPrompt(t("files.renamePrompt"), e.name, {
      title: t("files.rename"),
      required: true,
    });
    if (!name || name === e.name) return;
    const rel = e.relativePath.replace(/\\/g, "/");
    const target = joinRel(parentRel(rel), name);
    setBusy(true);
    try {
      await invoke("files_rename", { source: rel, target });
      setPreview(null);
      if (searchHits) await runSearch();
      else await loadList(cwd);
      toast.success(t("files.opOk"));
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  };

  const moveTo = async (e: FileEntry) => {
    const dest = await appPrompt(
      t("files.movePrompt"),
      e.isDir ? "documents" : "documents/" + e.name,
      { title: t("files.move"), required: true }
    );
    if (!dest) return;
    const rel = e.relativePath.replace(/\\/g, "/");
    let target = dest.replace(/\\/g, "/");
    if (!target.includes(".") && !target.endsWith("/" + e.name) && !e.isDir) {
      target = joinRel(target.replace(/\/+$/, ""), e.name);
    }
    setBusy(true);
    try {
      await invoke("files_rename", { source: rel, target });
      setPreview(null);
      await loadList(cwd);
      toast.success(t("files.opOk"));
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  };

  const copyTo = async (e: FileEntry) => {
    if (e.isDir) {
      toast.error(t("files.copyDirUnsupported"));
      return;
    }
    const dest = await appPrompt(
      t("files.copyPrompt"),
      joinRel(cwd, e.name.replace(/(\.[^.]+)?$/, "_副本$1")),
      { title: t("files.copy"), required: true }
    );
    if (!dest) return;
    setBusy(true);
    try {
      await invoke("files_copy", {
        source: e.relativePath.replace(/\\/g, "/"),
        target: dest.replace(/\\/g, "/"),
      });
      await loadList(cwd);
      toast.success(t("files.opOk"));
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  };

  const remove = async (e: FileEntry) => {
    const ok = await appConfirm(t("files.deleteConfirm", { name: e.name }), {
      title: t("files.delete"),
      confirmLabel: t("files.dialogConfirm"),
      cancelLabel: t("files.dialogCancel"),
    });
    if (!ok) return;
    setBusy(true);
    try {
      await invoke("files_delete", {
        path: e.relativePath.replace(/\\/g, "/"),
      });
      if (preview?.entry.relativePath === e.relativePath) setPreview(null);
      if (searchHits) await runSearch();
      else await loadList(cwd);
      toast.success(t("files.opOk"));
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  };

  const reveal = async (e: FileEntry) => {
    try {
      await invoke("files_reveal", {
        path: e.relativePath.replace(/\\/g, "/"),
      });
    } catch (err) {
      toast.error(String(err));
    }
  };

  const askWithFile = async (e: FileEntry) => {
    if (e.isDir) {
      toast.error(t("files.askDirUnsupported"));
      return;
    }
    setBusy(true);
    try {
      await askWithMaterial(e.relativePath.replace(/\\/g, "/"), t);
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  };

  const crumbs = (() => {
    const parts = cwd ? cwd.split("/").filter(Boolean) : [];
    const items: { label: string; path: string }[] = [
      { label: t("files.root"), path: "" },
    ];
    let acc = "";
    for (const p of parts) {
      acc = acc ? `${acc}/${p}` : p;
      const label =
        p === "uploads"
          ? t("files.uploads")
          : p === "documents"
            ? t("files.documents")
            : p === "generated"
              ? "generated"
              : p;
      items.push({ label, path: acc });
    }
    return items;
  })();

  const displayList: FileEntry[] = searchHits
    ? searchHits.map((h) => h.entry)
    : entries;

  const followCaption = (() => {
    if (surface === "unfiled") return t("files.matUnfiledHint");
    if (surface === "files" || surface === "templates") return "";
    if (!hasContext) return "";
    if (surface === "case") {
      const name = cases.find((c) => c.id === caseId)?.title;
      return name
        ? t("files.matFollowCaseNamed", { title: name })
        : t("files.matFollowCase");
    }
    const raw = session?.title;
    const name = isNewSessionTitle(raw) ? t("chat.defaultTitle") : raw || "";
    return name
      ? t("files.matFollowWorkNamed", { title: name })
      : t("files.matFollowWork");
  })();

  const showMaterialUpload =
    viewMode === "files" ||
    (viewMode === "materials" && (hasContext || surface === "unfiled"));

  return (
    <div className="flex-1 flex flex-col h-full min-h-0">
      <header className="shrink-0 border-b border-lebi-line px-4 py-3 space-y-2">
        <div className="flex items-center justify-between gap-2">
          {followCaption ? (
            <p className="text-xs text-lebi-ink-muted truncate min-w-0">
              {followCaption}
            </p>
          ) : (
            <span />
          )}
          <div className="flex items-center gap-1 flex-wrap justify-end shrink-0">
            <button
              type="button"
              onClick={() =>
                viewMode === "templates"
                  ? loadFileTemplates()
                  : viewMode === "materials"
                    ? setMatEpoch((n) => n + 1)
                    : loadList(cwd)
              }
              disabled={loading || busy}
              className="p-1.5 rounded hover:bg-lebi-paper"
              title={t("files.refresh")}
            >
              <RefreshCw size={16} className={loading ? "animate-spin" : ""} />
            </button>
            {showMaterialUpload && (
              <>
                <input
                  ref={materialUploadRef}
                  type="file"
                  multiple
                  className="hidden"
                  onChange={(ev) =>
                    viewMode === "materials"
                      ? onIngestMaterialFiles(ev.target.files)
                      : onUploadMaterialFiles(ev.target.files)
                  }
                />
                <Button
                  type="button"
                  onClick={() => materialUploadRef.current?.click()}
                  disabled={busy}
                  title={t("files.uploadHere")}
                >
                  <Upload size={13} />
                  {t("files.uploadHere")}
                </Button>
                {viewMode === "files" && (
                <button
                  type="button"
                  onClick={mkdir}
                  disabled={busy}
                  className="p-1.5 rounded hover:bg-lebi-paper"
                  title={t("files.mkdir")}
                >
                  <FolderPlus size={16} />
                </button>
                )}
              </>
            )}
            {viewMode === "templates" && (
              <>
                <input
                  ref={uploadInputRef}
                  type="file"
                  accept=".docx,.xlsx,.doc,.xls,application/vnd.openxmlformats-officedocument.wordprocessingml.document,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                  className="hidden"
                  multiple
                  onChange={(ev) => onUploadTemplateFiles(ev.target.files)}
                />
                <button
                  type="button"
                  onClick={() => openGenerated()}
                  disabled={busy}
                  className="inline-flex items-center gap-1 text-xs px-2 py-1.5 rounded-lg border border-lebi-line text-lebi-ink-muted hover:bg-lebi-paper disabled:opacity-50"
                  title={t("files.openGenerated")}
                >
                  <FolderOpen size={13} />
                  {t("files.openGenerated")}
                </button>
                <Button
                  type="button"
                  onClick={() => uploadInputRef.current?.click()}
                  disabled={busy}
                  title={t("files.uploadTemplate")}
                >
                  <Upload size={13} />
                  {t("files.uploadTemplate")}
                </Button>
              </>
            )}
          </div>
        </div>

        {(hasWork || hasCase) && (
          <div className="flex flex-wrap gap-1.5">
            {hasWork && (
              <ScopeChip
                active={surface === "work"}
                onClick={() => {
                  setSurface("work");
                  setPreview(null);
                  setSearchHits(null);
                }}
              >
                {t("files.matWork")}
              </ScopeChip>
            )}
            {hasCase && (
              <ScopeChip
                active={surface === "case"}
                onClick={() => {
                  setSurface("case");
                  setPreview(null);
                  setSearchHits(null);
                }}
              >
                {t("files.matCase")}
              </ScopeChip>
            )}
          </div>
        )}
        <div className="flex flex-wrap items-center gap-0.5 -ml-1">
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              setSurface("unfiled");
              setPreview(null);
              setSearchHits(null);
            }}
            className={surface === "unfiled" ? "text-lebi-primary" : undefined}
          >
            {unfiledCount > 0
              ? t("files.matUnfiledCount", { n: unfiledCount })
              : t("files.matUnfiled")}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => go(ws?.documentsRel ?? "documents")}
            className={
              surface === "files" &&
              (cwd === "documents" || cwd.startsWith("documents/"))
                ? "text-lebi-primary"
                : undefined
            }
          >
            {t("files.documents")}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            onClick={showTemplates}
            className={surface === "templates" ? "text-lebi-primary" : undefined}
          >
            {t("files.templates")}
          </Button>
        </div>

        {viewMode === "files" && (
          <>
            <div className="flex items-center gap-1 flex-wrap text-xs text-lebi-ink-muted">
              {crumbs.map((c, i) => (
                <span key={c.path + i} className="inline-flex items-center gap-0.5">
                  {i > 0 && <ChevronRight size={12} className="text-lebi-ink-muted" />}
                  <button
                    type="button"
                    onClick={() => go(c.path)}
                    className="hover:text-lebi-primary inline-flex items-center gap-0.5"
                  >
                    {i === 0 && <Home size={12} />}
                    {c.label}
                  </button>
                </span>
              ))}
            </div>

            <div className="flex gap-2">
              <div className="relative flex-1">
                <Search
                  size={14}
                  className="absolute left-2.5 top-1/2 -translate-y-1/2 text-lebi-ink-muted"
                />
                <input
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  onKeyDown={(e) => e.key === "Enter" && runSearch()}
                  placeholder={t("files.searchPlaceholder")}
                  className="w-full pl-8 pr-2 py-1.5 text-sm rounded-lg border border-lebi-line bg-lebi-surface"
                />
              </div>
              <Button type="button" onClick={runSearch}>
                {t("files.search")}
              </Button>
            </div>
          </>
        )}

        {viewMode === "templates" && (
          <div className="space-y-1">
            <p className="text-[11px] text-lebi-ink-muted">{t("files.templatesHint")}</p>
            <p className="text-[11px] text-amber-700/90 dark:text-amber-200/80 leading-relaxed">
              {t("files.templateCapability")}
            </p>
          </div>
        )}
      </header>

      <div className="flex-1 flex min-h-0">
        <div className="flex-1 overflow-y-auto p-2">
          {viewMode === "materials" && !hasContext && surface !== "unfiled" && (
            <EmptyState
              title={t("files.matFollowNoneTitle")}
              description={t("files.matFollowNone")}
              action={
                <div className="flex flex-wrap justify-center gap-2">
                  <Button onClick={() => setPanel("work")}>
                    {t("files.matGoToday")}
                  </Button>
                  {unfiledCount > 0 && (
                    <Button
                      variant="secondary"
                      onClick={() => setSurface("unfiled")}
                    >
                      {t("files.matSeeUnfiled")}
                    </Button>
                  )}
                </div>
              }
            />
          )}
          {viewMode === "materials" && (hasContext || surface === "unfiled") && (
            <MaterialScopeList
              key={`${matScope}-${matEpoch}-${activeSessionId ?? ""}-${caseId ?? ""}`}
              scope={matScope}
              caseId={caseId}
              onUpload={() => materialUploadRef.current?.click()}
            />
          )}
          {loading && (
            <p className="text-sm text-lebi-ink-muted text-center py-8">{t("files.loading")}</p>
          )}

          {viewMode === "templates" && !loading && (
            <>
              {fileTemplates.length === 0 && (
                <div className="flex flex-col items-center gap-3 py-10 px-4 text-center">
                  <p className="text-sm text-lebi-ink-muted leading-relaxed max-w-sm">
                    {t("files.templatesEmpty")}
                  </p>
                  <Button
                    type="button"
                    size="md"
                    disabled={busy}
                    onClick={() => uploadInputRef.current?.click()}
                  >
                    <Upload size={15} />
                    {t("files.templatesEmptyCta")}
                  </Button>
                </div>
              )}
              <ul className="space-y-2">
                {fileTemplates.map((tpl) => (
                  <li
                    key={tpl.id}
                    className="rounded-xl border border-lebi-line px-3 py-3 hover:bg-lebi-paper"
                  >
                    <div className="flex items-start gap-2">
                      <FileStack
                        size={18}
                        className="shrink-0 text-lebi-primary mt-0.5"
                      />
                      <div className="min-w-0 flex-1">
                        <div className="text-sm font-medium flex items-center gap-2 flex-wrap">
                          <span>{tpl.name}</span>
                          <span className="text-[10px] font-normal px-1.5 py-0.5 rounded bg-lebi-primary-soft text-lebi-primary">
                            .{tpl.fileExt}
                          </span>
                        </div>
                        <p className="text-[11px] text-lebi-ink-muted mt-0.5">
                          {sourceKindLabel(tpl.sourceKind)} ·{" "}
                          {formatTime(tpl.updatedAt)}
                        </p>
                        {tpl.fillSlots && tpl.fillSlots.length > 0 ? (
                          <div className="mt-1.5">
                            <p className="text-[10px] text-lebi-ink-muted mb-1">
                              {t("files.templateSlotsLabel")}
                            </p>
                            <div className="flex flex-wrap gap-1">
                              {tpl.fillSlots.map((slot) => (
                                <span
                                  key={slot}
                                  className="text-[10px] px-1.5 py-0.5 rounded-md bg-lebi-paper text-lebi-ink-muted border border-lebi-line"
                                >
                                  {slot}
                                </span>
                              ))}
                            </div>
                          </div>
                        ) : (
                          <p className="text-[10px] text-amber-700/80 dark:text-amber-200/70 mt-1">
                            {t("files.templateSlotsEmpty")}
                          </p>
                        )}
                        {tpl.notes && (
                          <p className="text-xs text-lebi-ink-muted mt-1">{tpl.notes}</p>
                        )}
                      </div>
                      <div className="flex flex-col gap-1 shrink-0 items-stretch">
                        <Button
                          type="button"
                          disabled={busy}
                          onClick={() => useFileTemplate(tpl)}
                          title={t("files.useTemplate")}
                        >
                          <Wand2 size={13} />
                          {t("files.useTemplateAi")}
                        </Button>
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => copyMotherToMaterials(tpl)}
                          className="inline-flex items-center justify-center gap-1 text-xs px-2.5 py-1.5 rounded-md border border-lebi-line text-lebi-ink hover:bg-lebi-paper disabled:opacity-50"
                          title={t("files.copyMotherTitle")}
                        >
                          <Copy size={13} />
                          {t("files.copyMother")}
                        </button>
                        <div className="flex justify-end gap-0.5">
                          <IconBtn
                            title={t("files.rename")}
                            onClick={() => renameFileTemplate(tpl)}
                          >
                            <Pencil size={13} />
                          </IconBtn>
                          <IconBtn
                            title={t("files.delete")}
                            onClick={() => deleteFileTemplate(tpl)}
                          >
                            <Trash2 size={13} className="text-red-500" />
                          </IconBtn>
                        </div>
                      </div>
                    </div>
                  </li>
                ))}
              </ul>
            </>
          )}

          {viewMode === "files" && !loading && displayList.length === 0 && (
            <p className="text-sm text-lebi-ink-muted text-center py-8">
              {searchHits ? t("files.searchEmpty") : t("files.empty")}
            </p>
          )}
          {viewMode === "files" && (
            <ul className="space-y-0.5">
              {displayList.map((e) => (
                <li
                  key={e.relativePath}
                  className="group flex items-center gap-2 px-2 py-2 rounded-lg hover:bg-lebi-paper"
                >
                  <button
                    type="button"
                    className="flex-1 flex items-center gap-2 min-w-0 text-left"
                    onClick={() => openEntry(e)}
                    onDoubleClick={() => openEntry(e)}
                  >
                    {e.isDir ? (
                      <Folder size={18} className="shrink-0 text-amber-500" />
                    ) : (
                      <FileText size={18} className="shrink-0 text-blue-500" />
                    )}
                    <span className="truncate text-sm flex-1">{e.name}</span>
                    <span className="text-[11px] text-lebi-ink-muted shrink-0 w-16 text-right">
                      {formatSize(e.size, e.isDir)}
                    </span>
                    <span className="text-[11px] text-lebi-ink-muted shrink-0 w-20 text-right hidden sm:block">
                      {formatTime(e.modifiedAt)}
                    </span>
                  </button>
                  {/* Always visible: hover-only hid actions on trackpads / non-hover UIs */}
                  <div className="flex items-center gap-0.5 shrink-0">
                    {!e.isDir && (
                      <IconBtn
                        title={t("files.askWith")}
                        onClick={() => askWithFile(e)}
                      >
                        <MessageSquarePlus size={13} className="text-lebi-primary" />
                      </IconBtn>
                    )}
                    {!e.isDir && isOfficeTemplateExt(e.name) && (
                      <IconBtn
                        title={t("files.saveAsTemplate")}
                        onClick={() => saveAsTemplate(e)}
                      >
                        <BookmarkPlus size={13} className="text-violet-600" />
                      </IconBtn>
                    )}
                    <IconBtn title={t("files.rename")} onClick={() => rename(e)}>
                      <Pencil size={13} />
                    </IconBtn>
                    <IconBtn title={t("files.move")} onClick={() => moveTo(e)}>
                      <FolderOpen size={13} />
                    </IconBtn>
                    {!e.isDir && (
                      <IconBtn title={t("files.copy")} onClick={() => copyTo(e)}>
                        <Copy size={13} />
                      </IconBtn>
                    )}
                    <IconBtn title={t("files.reveal")} onClick={() => reveal(e)}>
                      <ExternalLink size={13} className="text-lebi-ink-muted" />
                    </IconBtn>
                    <IconBtn title={t("files.delete")} onClick={() => remove(e)}>
                      <Trash2 size={13} className="text-red-500" />
                    </IconBtn>
                  </div>
                </li>
              ))}
            </ul>
          )}
        </div>

        {viewMode === "files" && preview && (
          <aside className="w-72 border-l border-lebi-line flex flex-col min-h-0 bg-lebi-paper">
            <div className="px-3 py-2 border-b border-lebi-line flex justify-between items-center">
              <span className="text-xs font-medium truncate">{preview.entry.name}</span>
              <button
                type="button"
                className="text-xs text-lebi-ink-muted hover:underline"
                onClick={() => setPreview(null)}
              >
                {t("files.closePreview")}
              </button>
            </div>
            <pre className="flex-1 overflow-y-auto p-3 text-xs whitespace-pre-wrap font-mono text-lebi-ink-muted">
              {preview.content}
              {preview.truncated && (
                <span className="block mt-2 text-lebi-ink-muted">{t("files.truncated")}</span>
              )}
            </pre>
            {isOfficeTemplateExt(preview.entry.name) && (
              <div className="p-2 border-t border-lebi-line">
                <Button
                  type="button"
                  className="w-full"
                  disabled={busy}
                  onClick={() => saveAsTemplate(preview.entry)}
                >
                  <BookmarkPlus size={13} />
                  {t("files.saveAsTemplate")}
                </Button>
              </div>
            )}
          </aside>
        )}
      </div>

      {ws && (
        <footer className="shrink-0 px-4 py-2 border-t border-lebi-line text-[11px] text-lebi-ink-muted truncate">
          {t("files.localHint")} · {ws.root}
        </footer>
      )}
    </div>
  );
}

function ScopeChip({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`text-xs px-2.5 py-1 rounded-full border ${
        active
          ? "border-lebi-primary bg-lebi-primary-soft text-lebi-primary"
          : "border-lebi-line text-lebi-ink-muted"
      }`}
    >
      {children}
    </button>
  );
}

function IconBtn({
  title,
  onClick,
  children,
}: {
  title: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      title={title}
      onClick={(ev) => {
        ev.stopPropagation();
        onClick();
      }}
      className="p-1 rounded hover:bg-lebi-paper"
    >
      {children}
    </button>
  );
}

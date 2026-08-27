/**
 * First-class deliverable: one row per generated file under documents/generated.
 * Flat layout — not a second green “card stack”.
 */

import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ExternalLink, FileText, FolderOpen, Loader2 } from "lucide-react";
import type { Deliverable } from "../../utils/deliverables";
import { toast } from "../../utils/toast";
import { Button } from "../ui";

interface Props {
  items: Deliverable[];
  title: string;
  openLabel: string;
  revealLabel: string;
}

function isAbsolute(p: string): boolean {
  return p.startsWith("/") || /^[A-Za-z]:[\\/]/.test(p);
}

async function resolveAbsolute(d: Deliverable): Promise<string> {
  if (isAbsolute(d.path)) return d.path;
  const rel = d.relativePath || d.path;
  if (isAbsolute(rel)) return rel;
  const ws = await invoke<{ root: string }>("files_workspace_info");
  const root = ws.root.replace(/[/\\]+$/, "");
  const r = rel.replace(/^[/\\]+/, "");
  return `${root}/${r}`;
}

export function DeliverableCard({
  items,
  title,
  openLabel,
  revealLabel,
}: Props) {
  const [busy, setBusy] = useState<string | null>(null);
  if (items.length === 0) return null;

  const openFile = async (d: Deliverable) => {
    const key = d.label;
    setBusy(key);
    try {
      const abs = await resolveAbsolute(d);
      await invoke("open_path", { path: abs });
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(null);
    }
  };

  const reveal = async (d: Deliverable) => {
    const key = d.label + ":r";
    setBusy(key);
    try {
      const abs = await resolveAbsolute(d);
      await invoke("reveal_in_folder", { path: abs });
    } catch (e) {
      toast.error(String(e));
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="py-1 space-y-1">
      <div className="flex items-center gap-1.5 text-xs font-medium text-lebi-ink">
        <FileText size={14} className="shrink-0 text-lebi-primary" />
        {title}
      </div>
      <ul className="space-y-1">
        {items.map((d) => {
          const key = d.relativePath || d.path;
          const showPath = d.relativePath || d.path;
          return (
            <li key={key} className="flex flex-wrap items-center gap-2 text-xs">
              <span className="font-medium text-lebi-ink truncate min-w-0">
                {d.label}
              </span>
              <span className="text-[10px] text-lebi-ink-muted truncate max-w-[16rem]" title={showPath}>
                {showPath}
              </span>
              <Button
                variant="primary"
                disabled={busy === d.label}
                onClick={() => openFile(d)}
              >
                {busy === d.label ? (
                  <Loader2 size={12} className="animate-spin" />
                ) : (
                  <ExternalLink size={12} />
                )}
                {openLabel}
              </Button>
              <Button
                variant="ghost"
                disabled={busy === d.label + ":r"}
                onClick={() => reveal(d)}
              >
                <FolderOpen size={12} />
                {revealLabel}
              </Button>
            </li>
          );
        })}
      </ul>
    </div>
  );
}

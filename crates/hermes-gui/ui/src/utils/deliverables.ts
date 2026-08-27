/**
 * Deliverable card rules (strict — lawyers only see intentional outputs):
 *
 * SHOW when:
 *  - tool is file_template_render / write / template_render (success), AND
 *  - path is under documents/generated/ (or GENERATED_REL / GENERATED_ABS markers)
 *
 * NEVER show:
 *  - file-templates mother paths, uploads as “generated”, arbitrary .docx mentions
 *  - failed tools
 *
 * DEDUPE by normalized basename under generated/; prefer relative path for open/reveal.
 */

import type { MessageData } from "../types";

export interface Deliverable {
  /** Preferred path for open/reveal (absolute if known, else relative) */
  path: string;
  /** Workspace-relative if available */
  relativePath?: string;
  label: string;
  source: "tool";
}

const DELIVERABLE_TOOLS = new Set([
  "file_template_render",
  "template_render",
  "write",
]);

/** Machine markers written by file_template_render tool result */
const MARKER_REL = /GENERATED_REL:\s*(\S+)/i;
const MARKER_ABS = /GENERATED_ABS:\s*(\S+)/i;

/** Only generated outputs under workspace materials */
const GENERATED_REL =
  /(?:^|[\s`"'（(])((?:documents\/generated\/)[^\s`"'）)]+\.(?:docx|xlsx|pdf|md))(?=$|[\s`"'）).,;；])/gi;

function isMotherOrLibraryPath(p: string): boolean {
  const n = p.replace(/\\/g, "/").toLowerCase();
  return (
    n.includes("file-templates/") ||
    n.includes("/original.docx") ||
    n.includes("/original.xlsx") ||
    n.includes(".small-rust-hermes/file-templates")
  );
}

function isGeneratedPath(p: string): boolean {
  const n = p.replace(/\\/g, "/");
  if (isMotherOrLibraryPath(n)) return false;
  return (
    /documents\/generated\//i.test(n) ||
    /\/generated\/[^/]+\.(docx|xlsx|pdf|md)$/i.test(n)
  );
}

function basename(p: string): string {
  const n = p.replace(/\\/g, "/");
  const i = n.lastIndexOf("/");
  return i >= 0 ? n.slice(i + 1) : n;
}

function cleanPath(p: string): string {
  return p
    .trim()
    .replace(/^[`'"]+|[`'"]+$/g, "")
    .replace(/[。，,；;）)]+$/g, "");
}

function dedupeKey(p: string): string {
  // Same file as abs + rel → one card
  return basename(p).toLowerCase();
}

function pushDeliverable(
  out: Deliverable[],
  path: string,
  relativePath?: string
): void {
  const p = cleanPath(path);
  if (!p || !isGeneratedPath(p)) return;
  if (isMotherOrLibraryPath(p)) return;

  const key = dedupeKey(p);
  const existing = out.find((d) => dedupeKey(d.path) === key || dedupeKey(d.relativePath || "") === key);
  if (existing) {
    // Prefer absolute for open; keep relative if we get it
    if (p.startsWith("/") || /^[A-Za-z]:[\\/]/.test(p)) {
      existing.path = p;
    }
    if (relativePath) {
      existing.relativePath = cleanPath(relativePath);
    } else if (p.includes("documents/generated/")) {
      existing.relativePath = p.includes("documents/generated/")
        ? p.slice(p.indexOf("documents/generated/"))
        : existing.relativePath;
    }
    return;
  }

  let rel = relativePath ? cleanPath(relativePath) : undefined;
  if (!rel && p.includes("documents/generated/")) {
    rel = p.slice(p.indexOf("documents/generated/"));
  }

  out.push({
    path: p,
    relativePath: rel,
    label: basename(rel || p),
    source: "tool",
  });
}

/** Parse one successful tool result body. */
export function extractFromToolResult(
  toolName: string,
  content: string,
  isError?: boolean
): Deliverable[] {
  if (isError || !content?.trim()) return [];
  if (!DELIVERABLE_TOOLS.has(toolName)) return [];

  const out: Deliverable[] = [];

  const mRel = content.match(MARKER_REL);
  const mAbs = content.match(MARKER_ABS);
  if (mRel || mAbs) {
    const rel = mRel?.[1];
    const abs = mAbs?.[1];
    if (abs && rel) {
      pushDeliverable(out, abs, rel);
    } else if (abs) {
      pushDeliverable(out, abs);
    } else if (rel) {
      pushDeliverable(out, rel, rel);
    }
    return out;
  }

  // file_template_render human text: → `documents/generated/x.docx` + 绝对路径: ...
  const absLine = content.match(/绝对路径[：:]\s*(\S+)/);
  const relHits: string[] = [];
  let m: RegExpExecArray | null;
  const re = new RegExp(GENERATED_REL.source, "gi");
  while ((m = re.exec(content)) !== null) {
    relHits.push(m[1]);
  }

  if (absLine && relHits[0]) {
    pushDeliverable(out, absLine[1], relHits[0]);
  } else if (relHits[0]) {
    pushDeliverable(out, relHits[0], relHits[0]);
  } else if (absLine && isGeneratedPath(absLine[1])) {
    pushDeliverable(out, absLine[1]);
  }

  // write tool: only if path clearly under generated/
  if (toolName === "write" && out.length === 0) {
    const re2 = new RegExp(GENERATED_REL.source, "gi");
    while ((m = re2.exec(content)) !== null) {
      pushDeliverable(out, m[1], m[1]);
    }
  }

  return out;
}

/**
 * From a finished assistant message: only paired toolUse + toolResult of deliverable tools.
 * Does NOT scan free-form assistant prose (avoids random path cards).
 */
export function extractDeliverablesFromMessage(message: MessageData): Deliverable[] {
  const out: Deliverable[] = [];
  const results = new Map<string, { content: string; isError: boolean }>();
  for (const b of message.content) {
    if (b.type === "toolResult") {
      results.set(b.toolUseId, { content: b.content, isError: b.isError });
    }
  }
  for (const b of message.content) {
    if (b.type !== "toolUse") continue;
    if (!DELIVERABLE_TOOLS.has(b.name)) continue;
    const r = results.get(b.id);
    if (!r) continue;
    for (const d of extractFromToolResult(b.name, r.content, r.isError)) {
      pushDeliverable(out, d.path, d.relativePath);
    }
  }
  // At most 3 per message (usually 1)
  return out.slice(0, 3);
}

export function extractDeliverablesFromToolCalls(
  toolCalls: { id: string; name: string; result?: string; isError?: boolean }[]
): Deliverable[] {
  const out: Deliverable[] = [];
  for (const tc of toolCalls) {
    if (!tc.result) continue;
    for (const d of extractFromToolResult(tc.name, tc.result, tc.isError)) {
      pushDeliverable(out, d.path, d.relativePath);
    }
  }
  return out.slice(0, 3);
}

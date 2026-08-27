import type { MessageData } from "../types";

/** Mirror of hermes-core::user_display — keep dumps out of the lawyer note. */
export function visibleUserNote(message: MessageData): {
  text: string;
  fileNames: string[];
} {
  const names: string[] = [];
  if (message.files) {
    for (const f of message.files) {
      if (f.name && !names.includes(f.name)) names.push(f.name);
    }
  }
  const parts: string[] = [];
  for (const b of message.content) {
    if (b.type !== "text") continue;
    for (const n of extractUploadNames(b.text)) {
      if (!names.includes(n)) names.push(n);
    }
    const vis = stripEmbeddedUploads(b.text);
    if (vis) parts.push(vis);
  }
  return { text: parts.join("\n").trim(), fileNames: names };
}

export function stripEmbeddedUploads(text: string): string {
  const out: string[] = [];
  let skipDump = false;
  let skipPath = false;
  for (const line of text.split("\n")) {
    const t = line.trim();
    if (skipDump) {
      if (t.startsWith("--- 文件内容结束")) skipDump = false;
      continue;
    }
    if (t.startsWith("--- 文件内容:")) {
      skipDump = true;
      continue;
    }
    if (
      t.startsWith("[用户上传了文件:") ||
      t.startsWith("[Attached file:") ||
      t.startsWith("[文件保存失败:") ||
      t.startsWith("[文件解码失败:") ||
      t.startsWith("[图片:")
    ) {
      skipPath = true;
      continue;
    }
    if (skipPath) {
      if (
        t.startsWith("文件路径:") ||
        t.includes("自动转换失败") ||
        t.includes("可用 read") ||
        t.includes("原始文件已保存在工作区")
      ) {
        continue;
      }
      if (!t) {
        skipPath = false;
        continue;
      }
      skipPath = false;
    }
    out.push(line);
  }
  return out.join("\n").trim();
}

export function titleFromQuestion(question: string, maxChars = 40): string {
  const t = question.trim();
  if (!t) return "";
  const first = t.split("\n").find((l) => l.trim()) ?? t;
  const line = first.trim();
  const chars = Array.from(line);
  if (chars.length <= maxChars) return line;
  return chars.slice(0, Math.max(0, maxChars - 1)).join("") + "…";
}

export function extractUploadNames(text: string): string[] {
  const names: string[] = [];
  for (const line of text.split("\n")) {
    const l = line.trim();
    if (l.startsWith("--- 文件内容:")) {
      const rest = l.slice("--- 文件内容:".length);
      const name = rest.split("(")[0].replace(/---/g, "").trim();
      if (name) names.push(name);
    } else if (l.startsWith("[用户上传了文件:")) {
      const name = l.slice("[用户上传了文件:".length).replace(/\]$/, "").trim();
      if (name) names.push(name);
    } else if (l.startsWith("[Attached file:")) {
      const name = l.slice("[Attached file:".length).replace(/\]$/, "").trim();
      if (name) names.push(name);
    }
  }
  return names;
}

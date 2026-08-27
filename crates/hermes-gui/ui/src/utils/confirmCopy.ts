import { toolLabel } from "./toolLabels";

/** Strip engine `{tool}: ` prefix so lawyers never see the raw id. */
export function stripToolPrefix(toolName: string, summary: string): string {
  const s = summary.trim();
  const prefixes = [`${toolName}: `, `${toolName}:`];
  for (const p of prefixes) {
    if (s.startsWith(p)) return s.slice(p.length).trim();
  }
  return s;
}

function jsonField(rest: string, keys: string[]): string | null {
  const t = rest.trim();
  if (!t.startsWith("{")) return null;
  try {
    const o = JSON.parse(t) as Record<string, unknown>;
    for (const k of keys) {
      const v = o[k];
      if (typeof v === "string" && v.trim()) return v.trim();
    }
  } catch {
    return null;
  }
  return null;
}

/** One lawyer-facing line for the confirm dialog body. */
export function lawyerConfirmDetail(toolName: string, summary: string): string {
  let rest = stripToolPrefix(toolName, summary);
  const fromJson = jsonField(rest, ["command", "path", "url", "query", "content"]);
  if (fromJson) rest = fromJson;
  switch (toolName) {
    case "bash":
      return `将在本机运行：${rest}`;
    case "write":
      return `将写入文件：${rest}`;
    case "edit":
      return `将修改文件：${rest}`;
    case "read":
      return `将读取：${rest}`;
    case "file_delete":
    case "delete":
      return `将删除：${rest}`;
    case "web_search":
      return `将联网搜索：${rest}`;
    case "web_fetch":
      return `将打开网页：${rest}`;
    default:
      return rest || toolLabel(toolName);
  }
}

export function lawyerConfirmTitle(toolName: string): string {
  return toolLabel(toolName);
}

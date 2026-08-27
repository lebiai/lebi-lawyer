/**
 * Parse statute_get tool results into citation cards for the chat shell.
 * Format is produced by hermes-tools statute::get_run (stable markers).
 */

export interface StatuteCite {
  id: string;
  lawTitle: string;
  articleLabel: string;
  category: string;
  articleId: string;
  content: string;
  citeLine: string;
}

const MARKER = "【法规库·完整条文】";

function field(block: string, label: string): string {
  const re = new RegExp(`${label}[：:]\\s*(.+)`, "m");
  const m = block.match(re);
  return m ? m[1].trim() : "";
}

function bodyOf(block: string): string {
  const idx = block.search(/正文[：:]\s*\n?/);
  if (idx < 0) return "";
  let rest = block.slice(idx).replace(/^正文[：:]\s*\n?/, "");
  // Drop trailing footnotes
  const cut = rest.search(/\n（引用请写全称|\n相关引用法律/);
  if (cut >= 0) rest = rest.slice(0, cut);
  return rest.trim();
}

export function parseStatuteGetResult(result: string): StatuteCite | null {
  if (!result || !result.includes(MARKER)) return null;
  const start = result.indexOf(MARKER);
  const block = result.slice(start);
  const nameRaw = field(block, "名称");
  const titleMatch = nameRaw.match(/《([^》]+)》/);
  const title = titleMatch ? titleMatch[1] : nameRaw.replace(/[《》]/g, "").trim();
  const articleLabel = field(block, "条号");
  const category = field(block, "类型");
  const idMatch = block.match(/article_id[：:]\s*(\S+)/i);
  const id = idMatch ? idMatch[1].trim() : "";
  const content = bodyOf(block);
  if (!title || !articleLabel || !content) return null;
  const preview = Array.from(content).slice(0, 80).join("");
  const ellipsis = Array.from(content).length > 80 ? "…" : "";
  return {
    id: id || `${title}-${articleLabel}`,
    lawTitle: title,
    articleLabel,
    category: category || "规范",
    articleId: id,
    content,
    citeLine: `【法规库】《${title}》${articleLabel}：${preview}${ellipsis}`,
  };
}

/** Collect unique cites from finished tool results on a message. */
export function extractStatuteCitesFromTools(
  tools: { name: string; result?: string; isError?: boolean }[]
): StatuteCite[] {
  const out: StatuteCite[] = [];
  const seen = new Set<string>();
  for (const t of tools) {
    if (t.name !== "statute_get" || t.isError || !t.result) continue;
    const c = parseStatuteGetResult(t.result);
    if (!c) continue;
    const key = c.articleId || c.citeLine;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(c);
  }
  return out;
}

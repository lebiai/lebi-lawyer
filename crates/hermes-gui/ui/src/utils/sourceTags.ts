/**
 * Derive visible source kinds for a lawyer reply.
 * Single contract with engine markers: 【法规库】 / 【经验库 / 【网页·未核验】 / 本案材料.
 */

export type SourceKind = "case" | "statute" | "experience" | "web" | "ai";

const TOOL_TO_KIND: Record<string, SourceKind> = {
  convert: "case",
  read: "case",
  file_preview: "case",
  file_list: "case",
  file_search: "case",
  file_tree: "case",
  doc_find: "case",
  doc_list: "case",
  statute_search: "statute",
  statute_get: "statute",
  knowledge_search: "experience",
  web_search: "web",
  web_fetch: "web",
};

const ORDER: SourceKind[] = ["case", "statute", "experience", "web", "ai"];

export function collectSourceKinds(opts: {
  tools?: { name: string }[];
  text?: string;
}): SourceKind[] {
  const set = new Set<SourceKind>();
  for (const t of opts.tools ?? []) {
    const k = TOOL_TO_KIND[t.name];
    if (k) set.add(k);
  }
  const text = opts.text ?? "";
  if (/【法规库/.test(text)) set.add("statute");
  if (/【经验库/.test(text)) set.add("experience");
  if (/【网页/.test(text) || /未核验/.test(text)) set.add("web");
  if (
    /【本案/.test(text) ||
    /文件路径/.test(text) ||
    /判决书第/.test(text) ||
    /合同原文/.test(text)
  ) {
    set.add("case");
  }
  // Do not add "ai" just because there is assistant text — that paints every
  // history bubble with a strip. Inference chips only when the body used ⚠ 推断.
  if (/(?:⚠️|⚠)\s*推断/.test(text)) set.add("ai");
  return ORDER.filter((k) => set.has(k));
}

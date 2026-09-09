/**
 * Lawyer-facing labels for engine tool names.
 * Single source — never show raw API ids in the default UI.
 */

const LABELS: Record<string, string> = {
  web_search: "联网搜索",
  web_fetch: "打开网页",
  convert: "转换文档",
  read: "读取文件",
  write: "写入文件",
  edit: "编辑文件",
  bash: "运行本机命令",
  file_delete: "删除文件",
  glob: "查找文件",
  grep: "搜索内容",
  knowledge_search: "检索办案经验",
  knowledge_save: "记入办案经验",
  knowledge_relate: "关联知识",
  statute_search: "检索法规库",
  statute_get: "读取法条全文",
  memory_save: "保存笔记",
  memory_search: "搜索笔记",
  think: "整理思路",
  skill_read: "查阅技能说明",
  skill_list: "列出可用技能",
  file_template_list: "查看模板库",
  file_template_get: "读取模板栏位",
  file_template_import: "入库模板",
  file_template_render: "按模板生成文件",
  template_list: "写作骨架列表",
  template_get: "读取写作骨架",
  template_render: "套用写作骨架",
  doc_list: "列出文档",
  doc_find: "查找文档",
  file_list: "列出材料",
  file_tree: "材料目录",
  file_search: "搜索材料",
  file_preview: "预览材料",
  file_ops: "整理材料",
};

/** Human label; never return the raw snake_case id to lawyers. */
export function toolLabel(name: string): string {
  if (!name) return "处理中";
  if (LABELS[name]) return LABELS[name];
  // Soft fallback: strip underscores, still Chinese-friendly prefix
  return `处理（${name.replace(/_/g, " ")}）`;
}

export function isFileDeliverableTool(name: string): boolean {
  return (
    name === "file_template_render" ||
    name === "write" ||
    name === "template_render"
  );
}

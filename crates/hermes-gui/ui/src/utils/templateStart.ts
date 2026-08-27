/** Lawyer-facing draft to start generating from a user Word/Excel mother template.
 * Tool names stay in the system prompt — never in this box.
 */
export function lawyerTemplateDraft(opts: {
  name: string;
  fileExt: string;
  fillSlots?: string[];
}): string {
  const slots =
    opts.fillSlots && opts.fillSlots.length > 0
      ? opts.fillSlots.join("、")
      : "";
  const slotLine = slots
    ? `需要填写：${slots}。`
    : "栏位以模板为准。";
  const ext = opts.fileExt.replace(/^\./, "");
  return [
    `请按模板库「${opts.name}」（.${ext}）生成正式文件。`,
    slotLine,
    "缺的内容请先短问我；生成后告诉我文件在哪即可，不必贴全文。",
    "我已知/待补充：",
  ].join("\n");
}

const TOOL_NAME_RE =
  /file_template_get|file_template_render|content_markdown|content_path/;

export function templateDraftLooksLawyerFacing(draft: string): boolean {
  return !TOOL_NAME_RE.test(draft);
}

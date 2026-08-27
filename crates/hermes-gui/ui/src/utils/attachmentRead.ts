/** Old binary Word — convert often fails; warn when attaching. */
export function isLegacyDocName(name: string): boolean {
  const n = name.toLowerCase();
  return n.endsWith(".doc") && !n.endsWith(".docx");
}

export const UNREAD_MARKER = "未能识别正文";

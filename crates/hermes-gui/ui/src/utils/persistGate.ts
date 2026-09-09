/** UI gate: which assistant replies can offer「记入办案经验」. */

export function looksLikeCaseAnalysisReport(text: string): boolean {
  if (!text || text.length < 400) return false;
  const hasFocus = text.includes("争议焦点") || text.includes("核心争议");
  const hasEvidence = text.includes("证据") || text.includes("证据链");
  const hasLaw =
    text.includes("法律路径") ||
    text.includes("法条") ||
    text.includes("民法典") ||
    text.includes("诉讼法");
  return hasFocus && hasEvidence && hasLaw;
}

export function looksLikeOtherWorkProduct(text: string): boolean {
  if (!text || text.length < 400) return false;
  const markers = [
    "合同审查",
    "风险条款",
    "可替换条款",
    "审查意见",
    "法律备忘录",
    "法律意见",
    "备忘录",
    "合规检查",
    "整改",
    "诉讼策略",
    "审查结论",
    "建议修改",
  ];
  return markers.some((m) => text.includes(m));
}

export function canPersistWorkProduct(text: string): boolean {
  return looksLikeCaseAnalysisReport(text) || looksLikeOtherWorkProduct(text);
}

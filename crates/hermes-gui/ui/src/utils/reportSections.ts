/**
 * Split long legal reports into collapsible sections to avoid DOM blow-ups.
 * Prefer Chinese report headings used by case-analysis / contract-review skills.
 */

export interface ReportSection {
  id: string;
  title: string;
  body: string;
}

export interface MermaidDiagram {
  id: string;
  code: string;
}

/** True when content looks like a multi-section legal report worth accordion UI. */
export function isLongStructuredReport(text: string): boolean {
  if (!text || text.length < 1200) return false;
  const lines = text.split("\n");
  let headingish = 0;
  for (const line of lines) {
    const t = line.trim();
    if (!t) continue;
    if (
      t.startsWith("#") ||
      /^(一|二|三|四|五|六|七|八|九|十)[、.]/.test(t) ||
      t.includes("争议焦点") ||
      t.includes("证据链") ||
      t.includes("法律路径") ||
      t.includes("案件基本信息") ||
      t.includes("合同审查")
    ) {
      headingish++;
    }
  }
  return headingish >= 3 || text.length > 8000;
}

/**
 * Extract mermaid fences; replace with short placeholders in the returned markdown.
 */
export function extractAndStripMermaid(text: string): {
  markdown: string;
  diagrams: MermaidDiagram[];
} {
  const diagrams: MermaidDiagram[] = [];
  let i = 0;
  // Strip mermaid entirely (product: no diagram UI). Keep function for callers that only need clean text.
  const markdown = text.replace(/```mermaid\s*\n?([\s\S]*?)```/gi, (_m, code: string) => {
    const id = `m${i++}`;
    diagrams.push({ id, code: code.trim() });
    return "\n\n";
  });
  return { markdown, diagrams };
}

/**
 * Split markdown into sections on ATX headings or common Chinese legal section titles.
 */
export function splitReportSections(text: string): ReportSection[] {
  const lines = text.split("\n");
  const sections: ReportSection[] = [];
  let currentTitle = "正文";
  let current: string[] = [];
  let idx = 0;

  const flush = () => {
    const body = current.join("\n").trim();
    if (!body && sections.length === 0) return;
    if (!body) return;
    sections.push({
      id: `s${idx++}`,
      title: currentTitle.slice(0, 80),
      body,
    });
    current = [];
  };

  for (const line of lines) {
    const t = line.trim();
    const isAtx = /^#{1,3}\s+\S/.test(t);
    const isCnEnum =
      /^[一二三四五六七八九十]+[、.．]\s*\S/.test(t) ||
      /^第[一二三四五六七八九十\d]+[章节部分]/.test(t);
    const isEmojiSection =
      /^[📋⚖️🔍🗂️📜🔄👨‍⚖️🏷️💡🕸️════════════════════════════════]/.test(t) && t.length < 60;
    const isLabeled =
      /^(案件基本信息|争议焦点|诉讼动机|证据链|法律路径|推理链条|关键转折|裁判倾向|模式标签|实战启示|关系图谱|总体评价|主要风险)/.test(
        t
      ) && t.length < 60;

    if ((isAtx || isCnEnum || isEmojiSection || isLabeled) && current.join("\n").trim().length > 40) {
      flush();
      currentTitle = t.replace(/^#+\s*/, "").replace(/^[═─]+$/, "分隔").slice(0, 80) || "章节";
      current.push(line);
    } else if (isAtx || isCnEnum || isEmojiSection || isLabeled) {
      if (current.length === 0) {
        currentTitle = t.replace(/^#+\s*/, "").slice(0, 80) || "章节";
      }
      current.push(line);
    } else {
      current.push(line);
    }
  }
  flush();

  if (sections.length === 0 && text.trim()) {
    return [{ id: "s0", title: "正文", body: text.trim() }];
  }
  return sections;
}

/** How many sections to expand by default (速览优先). */
export function defaultExpandedSectionIds(sections: ReportSection[]): Set<string> {
  const open = new Set<string>();
  if (sections.length === 0) return open;
  // Always open first section
  open.add(sections[0].id);
  // Open second if it looks like 争议焦点 / 基本信息 continuation
  if (sections.length > 1) {
    const t = sections[1].title;
    if (
      t.includes("基本") ||
      t.includes("争议") ||
      t.includes("总体") ||
      t.includes("一、") ||
      t.includes("二、")
    ) {
      open.add(sections[1].id);
    }
  }
  // Cap default open count to 2 to protect DOM
  return open;
}

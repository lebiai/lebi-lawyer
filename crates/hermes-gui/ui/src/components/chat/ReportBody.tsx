import { useMemo } from "react";
import { renderMarkdown } from "../../utils/markdown";
import { extractAndStripMermaid } from "../../utils/reportSections";

interface Props {
  text: string;
  onStatuteClick?: (citeHint: string) => void;
}

/**
 * Full markdown body. Mermaid fences are stripped (no diagram UI).
 * History message paging lives in ChatView, not here.
 */
export function ReportBody({ text, onStatuteClick }: Props) {
  const markdown = useMemo(() => {
    // Drop mermaid blocks entirely — product path is text report, not graphs.
    const { markdown: md } = extractAndStripMermaid(text);
    // extractAndStrip leaves a placeholder line; remove those too.
    return md
      .replace(/>\s*关系图\s*\d+[^\n]*/g, "")
      .replace(/>\s*📊[^\n]*/g, "")
      .replace(/\n{3,}/g, "\n\n");
  }, [text]);

  return (
    <div
      className="lebi-doc max-w-none"
      dangerouslySetInnerHTML={{ __html: renderMarkdown(markdown) }}
      onClick={(e) => {
        if (!onStatuteClick) return;
        const el = (e.target as HTMLElement).closest<HTMLElement>(
          '[data-src="statute"]'
        );
        if (!el) return;
        onStatuteClick(el.getAttribute("data-cite") || "");
      }}
    />
  );
}

/**
 * Lightweight markdown renderer using `marked` + `DOMPurify`.
 *
 * Replaces ReactMarkdown to avoid expensive React component tree creation
 * and VDOM reconciliation during streaming. Uses dangerouslySetInnerHTML
 * which is a single DOM property set — orders of magnitude faster.
 */

import { marked } from "marked";
import DOMPurify from "dompurify";
import { highlightSourceHtml } from "./sourceHighlight";

// Configure marked once
marked.setOptions({
  gfm: true,
  breaks: true,
});

/**
 * Parse markdown text ΓåÆ sanitized HTML string.
 * Fast, synchronous, no React components created.
 */
export function renderMarkdown(text: string): string {
  if (!text) return "";
  try {
    // Cap extremely large blobs so a huge session cannot freeze the UI (white/hang).
    const MAX = 200_000;
    const input =
      text.length > MAX
        ? text.slice(0, MAX) + "\n\n…（内容过长，已截断显示）"
        : text;
    const raw = marked.parse(input, { async: false }) as string;
    const withSources = highlightSourceHtml(raw);
    return DOMPurify.sanitize(withSources, {
      ALLOWED_TAGS: [
        "h1", "h2", "h3", "h4", "h5", "h6",
        "p", "br", "hr",
        "ul", "ol", "li",
        "blockquote",
        "pre", "code",
        "strong", "em", "b", "i", "u", "s", "del",
        "a",
        "table", "thead", "tbody", "tr", "th", "td",
        "img",
        "span", "div",
      ],
      ALLOWED_ATTR: [
        "href", "src", "alt", "title", "target", "class",
        "data-src", "data-cite",
      ],
    });
  } catch (e) {
    // Never throw into React render — white screen killer.
    const escaped = text
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
    return `<pre class="text-xs whitespace-pre-wrap">${escaped.slice(0, 5000)}</pre>`;
  }
}


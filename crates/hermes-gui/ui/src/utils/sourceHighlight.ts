/**
 * Inline source highlighting — same S0 markers as sourceTags.ts / context.rs.
 * Wrap the tagged sentence (tag → 。！？ or block end). Do not guess untagged text.
 */

export type InlineKind = "case" | "statute" | "experience" | "web" | "ai";

const MARKER_RE =
  /【(本案材料|本案原文|法规库(?:·完整条文)?|经验库(?:·非本案原文)?|网页(?:·未核验)?)】|(?:⚠️|⚠)\s*推断[:：]?/g;

const LOC_RE = /判决书第[0-9零一二三四五六七八九十百千]+页/g;

const BLOCK_STOP = /^(<\/(?:p|li|td|th|h[1-6]|blockquote|div)>|<(?:p|li|h[1-6]|tr|table|ul|ol)\b)/i;

function kindFrom(raw: string, inner?: string): InlineKind {
  const s = (inner || raw).toString();
  if (s.includes("法规")) return "statute";
  if (s.includes("经验")) return "experience";
  if (s.includes("网页")) return "web";
  if (s.includes("推断") || raw.includes("⚠")) return "ai";
  return "case";
}

function tagLabel(kind: InlineKind): string {
  switch (kind) {
    case "statute":
      return "法规库";
    case "experience":
      return "经验库";
    case "web":
      return "网页·未核验";
    case "ai":
      return "推断";
    default:
      return "本案材料";
  }
}

function escapeAttr(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");
}

function inHtmlTag(html: string, index: number): boolean {
  const lt = html.lastIndexOf("<", index);
  const gt = html.lastIndexOf(">", index);
  return lt > gt;
}

function insideLebiSrc(html: string, index: number): boolean {
  const open = html.lastIndexOf(`class="lebi-src`, index);
  if (open < 0) return false;
  const close = html.indexOf("</span>", open);
  return close < 0 || close > index;
}

function isMarkerAt(html: string, i: number): boolean {
  MARKER_RE.lastIndex = 0;
  const slice = html.slice(i);
  const m = MARKER_RE.exec(slice);
  return !!(m && m.index === 0);
}

function findSentenceEnd(html: string, from: number): number {
  let i = from;
  let visible = 0;
  while (i < html.length && visible < 480) {
    const rest = html.slice(i);
    if (BLOCK_STOP.test(rest)) return i;
    if (i > from && isMarkerAt(html, i)) return i;
    if (html[i] === "<") {
      const j = html.indexOf(">", i);
      if (j < 0) return html.length;
      i = j + 1;
      continue;
    }
    const ch = html[i];
    if (ch === "。" || ch === "！" || ch === "？" || ch === "\n") {
      return i + 1;
    }
    i += 1;
    visible += 1;
  }
  return i;
}

export function extractStatuteCiteHint(htmlFragment: string): string {
  const plain = htmlFragment.replace(/<[^>]+>/g, "").replace(/\s+/g, "");
  const m = plain.match(/《([^》]+)》([^。！？]{0,24})/);
  if (!m) return plain.slice(0, 40);
  return `${m[1]} ${m[2]}`.trim();
}

function wrapMarkers(html: string): string {
  MARKER_RE.lastIndex = 0;
  let out = "";
  let last = 0;
  let m: RegExpExecArray | null;
  while ((m = MARKER_RE.exec(html))) {
    if (inHtmlTag(html, m.index) || insideLebiSrc(html, m.index)) {
      continue;
    }
    out += html.slice(last, m.index);
    const kind = kindFrom(m[0], m[1]);
    const peekEnd = findSentenceEnd(html, m.index + m[0].length);
    const rest = html.slice(m.index + m[0].length, peekEnd);
    const cite =
      kind === "statute" ? extractStatuteCiteHint(m[0] + rest) : "";
    const citeAttr = cite ? ` data-cite="${escapeAttr(cite)}"` : "";
    const titleAttr =
      kind === "statute"
        ? ` title="点击查看本回合已取的法规全文"`
        : kind === "web"
          ? ` title="公开网页摘录，真实性未核验"`
          : kind === "experience"
            ? ` title="经验库参考，非本案原文"`
            : kind === "ai"
              ? ` title="模型推断，非原文"`
              : ` title="来自本案材料"`;
    // Badge only — never wrap the sentence (full-sentence wash wrecks the report).
    out += `<span class="lebi-src lebi-src-${kind}" data-src="${kind}"${citeAttr}${titleAttr}><span class="lebi-src-tag">${tagLabel(kind)}</span></span>`;
    last = m.index + m[0].length;
    MARKER_RE.lastIndex = last;
  }
  out += html.slice(last);
  return out;
}

function wrapLocators(html: string): string {
  LOC_RE.lastIndex = 0;
  let out = "";
  let last = 0;
  let m: RegExpExecArray | null;
  while ((m = LOC_RE.exec(html))) {
    if (
      inHtmlTag(html, m.index) ||
      insideLebiSrc(html, m.index)
    ) {
      continue;
    }
    out += html.slice(last, m.index);
    out += `<span class="lebi-src-loc" data-src="case" title="本案文书页码">${m[0]}</span>`;
    last = m.index + m[0].length;
  }
  out += html.slice(last);
  return out;
}

/** Highlight tagged sentences in HTML. Skips <pre>/<code>. Idempotent. */
export function highlightSourceHtml(html: string): string {
  if (!html) return html;
  const chunks = html.split(/(<pre[\s\S]*?<\/pre>|<code[\s\S]*?<\/code>)/gi);
  return chunks
    .map((chunk) => {
      if (/^<pre/i.test(chunk) || /^<code/i.test(chunk)) return chunk;
      let next = chunk;
      if (!chunk.includes("lebi-src-tag")) {
        next = wrapMarkers(next);
      }
      next = wrapLocators(next);
      return next;
    })
    .join("");
}

export function matchStatuteHint(
  lawTitle: string,
  articleLabel: string,
  hint: string
): number {
  const h = hint.replace(/[《》\s]/g, "");
  if (!h) return 0;
  const t = lawTitle.replace(/[《》\s]/g, "");
  const a = articleLabel.replace(/\s/g, "");
  let score = 0;
  if (t && h.includes(t)) score += 2;
  else if (t.length >= 3 && h.includes(t.slice(-3))) score += 1;
  if (a && h.includes(a)) score += 2;
  return score;
}

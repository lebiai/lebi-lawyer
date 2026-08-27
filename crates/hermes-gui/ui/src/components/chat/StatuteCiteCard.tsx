/**
 * First-class citation cards when the agent called statute_get.
 * Lawyer can copy a ready-made 引用 line or expand full text.
 */

import { useEffect, useState } from "react";
import { BookMarked, Check, ChevronDown, ChevronRight, Copy } from "lucide-react";
import type { StatuteCite } from "../../utils/statuteCites";
import { matchStatuteHint } from "../../utils/sourceHighlight";
import { toast } from "../../utils/toast";

interface Props {
  items: StatuteCite[];
  title: string;
  copyLabel: string;
  copiedLabel: string;
  expandLabel: string;
  collapseLabel: string;
  /** From an inline 【法规库】 click — expand the best matching card. */
  focusHint?: string | null;
}

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    try {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.left = "-9999px";
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand("copy");
      document.body.removeChild(ta);
      return ok;
    } catch {
      return false;
    }
  }
}

export function StatuteCiteCard({
  items,
  title,
  copyLabel,
  copiedLabel,
  expandLabel,
  collapseLabel,
  focusHint,
}: Props) {
  const [openId, setOpenId] = useState<string | null>(null);
  const [copiedId, setCopiedId] = useState<string | null>(null);

  useEffect(() => {
    if (!focusHint || items.length === 0) return;
    let best: StatuteCite | null = null;
    let bestScore = 0;
    for (const c of items) {
      const s = matchStatuteHint(c.lawTitle, c.articleLabel, focusHint);
      if (s > bestScore) {
        bestScore = s;
        best = c;
      }
    }
    const hit = bestScore > 0 ? best : items[0];
    if (!hit) return;
    setOpenId(hit.id);
    requestAnimationFrame(() => {
      document
        .getElementById(`statute-cite-${hit.id}`)
        ?.scrollIntoView({ behavior: "smooth", block: "nearest" });
    });
  }, [focusHint, items]);

  if (items.length === 0) return null;

  const onCopy = async (c: StatuteCite) => {
    const ok = await copyText(c.citeLine);
    if (ok) {
      setCopiedId(c.id);
      toast.success(copiedLabel);
      setTimeout(() => setCopiedId(null), 1500);
    } else {
      toast.error("复制失败");
    }
  };

  const onCopyFull = async (c: StatuteCite) => {
    const full = `【法规库】《${c.lawTitle}》${c.articleLabel}\n${c.content}`;
    const ok = await copyText(full);
    if (ok) toast.success(copiedLabel);
    else toast.error("复制失败");
  };

  return (
    <div className="py-1 space-y-1.5">
      <div className="flex items-center gap-1.5 text-xs font-medium text-indigo-800 dark:text-indigo-200">
        <BookMarked size={14} className="shrink-0" />
        {title}
        <span className="text-gray-400 font-normal">({items.length})</span>
      </div>
      <ul className="space-y-1.5">
        {items.map((c) => {
          const open = openId === c.id;
          return (
            <li
              key={c.id}
              id={`statute-cite-${c.id}`}
              className={`rounded-lg border px-2.5 py-2 ${
                openId === c.id && focusHint
                  ? "border-indigo-400 dark:border-indigo-500 bg-indigo-100/70 dark:bg-indigo-900/40 ring-2 ring-indigo-300/70"
                  : "border-indigo-100 dark:border-indigo-900/50 bg-indigo-50/40 dark:bg-indigo-950/20"
              }`}
            >
              <div className="flex flex-wrap items-start gap-2">
                <button
                  type="button"
                  className="flex-1 min-w-0 text-left"
                  onClick={() => setOpenId(open ? null : c.id)}
                >
                  <div className="flex items-center gap-1 text-xs font-medium text-gray-900 dark:text-gray-100">
                    {open ? (
                      <ChevronDown size={12} className="shrink-0 text-gray-400" />
                    ) : (
                      <ChevronRight size={12} className="shrink-0 text-gray-400" />
                    )}
                    <span className="truncate">
                      《{c.lawTitle}》{c.articleLabel}
                    </span>
                  </div>
                  <div className="text-[11px] text-gray-500 mt-0.5 pl-4">
                    {c.category}
                    {!open && (
                      <span className="text-gray-400">
                        {" · "}
                        {Array.from(c.content).slice(0, 48).join("")}
                        {Array.from(c.content).length > 48 ? "…" : ""}
                      </span>
                    )}
                  </div>
                </button>
                <div className="flex items-center gap-1 shrink-0">
                  <button
                    type="button"
                    onClick={() => onCopy(c)}
                    className="inline-flex items-center gap-1 px-2 py-1 rounded-md text-[11px] border border-indigo-200 dark:border-indigo-800 text-indigo-800 dark:text-indigo-200 hover:bg-indigo-100/80 dark:hover:bg-indigo-900/40"
                    title={copyLabel}
                  >
                    {copiedId === c.id ? <Check size={12} /> : <Copy size={12} />}
                    {copiedId === c.id ? copiedLabel : copyLabel}
                  </button>
                </div>
              </div>
              {open && (
                <div className="mt-2 pl-4 space-y-2">
                  <pre className="text-xs whitespace-pre-wrap text-gray-800 dark:text-gray-100 font-sans leading-relaxed max-h-64 overflow-y-auto">
                    {c.content}
                  </pre>
                  <div className="flex flex-wrap gap-2">
                    <button
                      type="button"
                      onClick={() => onCopyFull(c)}
                      className="text-[11px] text-indigo-700 dark:text-indigo-300 underline"
                    >
                      复制全文
                    </button>
                    <button
                      type="button"
                      onClick={() => setOpenId(null)}
                      className="text-[11px] text-gray-500 underline"
                    >
                      {collapseLabel}
                    </button>
                  </div>
                </div>
              )}
              {!open && (
                <button
                  type="button"
                  className="text-[11px] text-gray-400 pl-4 mt-0.5 hover:text-gray-600"
                  onClick={() => setOpenId(c.id)}
                >
                  {expandLabel}
                </button>
              )}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

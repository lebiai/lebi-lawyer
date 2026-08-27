import { useEffect, useState, useRef } from "react";
import {
  subscribeDialog,
  resolveDialog,
  type DialogRequest,
} from "../../utils/appDialog";
import { Button, fieldControlClass } from "../ui";

type Pending = DialogRequest & {
  resolve: (value: string | boolean | null) => void;
};

/**
 * Global modal host. Mount once near app root.
 * Replaces window.prompt/confirm which are broken in Tauri macOS WebView.
 */
export function AppDialogHost() {
  const [req, setReq] = useState<Pending | null>(null);
  const [value, setValue] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => subscribeDialog(setReq), []);

  useEffect(() => {
    if (!req) return;
    setValue(req.defaultValue ?? "");
    if (req.kind === "prompt") {
      requestAnimationFrame(() => {
        inputRef.current?.focus();
        inputRef.current?.select();
      });
    }
  }, [req]);

  useEffect(() => {
    if (!req) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopImmediatePropagation();
      resolveDialog(null);
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [req]);

  if (!req) return null;

  const cancel = () => resolveDialog(null);
  const ok = () => {
    if (req.kind === "confirm") {
      resolveDialog(true);
      return;
    }
    if (req.kind === "choose") return;
    const v = value.trim();
    if (req.required !== false && !v) return;
    resolveDialog(value);
  };

  return (
    <div
      className="fixed inset-0 z-[9999] flex items-center justify-center p-4 bg-black/40"
      role="dialog"
      aria-modal="true"
      aria-labelledby="app-dialog-title"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) cancel();
      }}
    >
      <div className="w-full max-w-md rounded-lg bg-lebi-surface border border-lebi-line shadow-xl p-4 space-y-3">
        <h3
          id="app-dialog-title"
          className="text-sm font-semibold text-lebi-ink"
        >
          {req.title}
        </h3>
        <p className="text-sm text-lebi-ink-muted whitespace-pre-wrap leading-relaxed">
          {req.message}
        </p>
        {req.kind === "prompt" && (
          <input
            ref={inputRef}
            value={value}
            onChange={(e) => setValue(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                ok();
              } else if (e.key === "Escape") {
                e.preventDefault();
                cancel();
              }
            }}
            className={fieldControlClass}
          />
        )}
        <div className="flex flex-wrap justify-end gap-2 pt-1">
          <Button variant="secondary" size="md" onClick={cancel}>
            {req.cancelLabel ?? "取消"}
          </Button>
          {req.kind === "choose"
            ? (req.choices ?? []).map((c, i) => (
                <Button
                  key={c.id}
                  variant={i === 0 ? "primary" : "secondary"}
                  size="md"
                  onClick={() => resolveDialog(c.id)}
                >
                  {c.label}
                </Button>
              ))
            : (
                <Button variant="primary" size="md" onClick={ok}>
                  {req.confirmLabel ?? "确定"}
                </Button>
              )}
        </div>
      </div>
    </div>
  );
}

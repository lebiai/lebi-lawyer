/**
 * In-app dialogs replace window.prompt / window.confirm.
 * Tauri WKWebView (macOS) does not reliably show browser prompt/confirm —
 * they often return null/false immediately, making materials actions look "broken".
 */

export type DialogKind = "confirm" | "prompt" | "choose";

export interface DialogChoice {
  id: string;
  label: string;
}

export interface DialogRequest {
  kind: DialogKind;
  title: string;
  message: string;
  /** prompt only */
  defaultValue?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  /** prompt: empty not allowed */
  required?: boolean;
  /** choose only — first item is the primary action */
  choices?: DialogChoice[];
}

type Pending = DialogRequest & {
  resolve: (value: string | boolean | null) => void;
};

type Listener = (req: Pending | null) => void;

let pending: Pending | null = null;
const listeners = new Set<Listener>();

function emit() {
  for (const l of listeners) l(pending);
}

export function subscribeDialog(listener: Listener): () => void {
  listeners.add(listener);
  listener(pending);
  return () => listeners.delete(listener);
}

export function resolveDialog(value: string | boolean | null) {
  const p = pending;
  pending = null;
  emit();
  p?.resolve(value);
}

function open(req: DialogRequest): Promise<string | boolean | null> {
  return new Promise((resolve) => {
    // Close any stuck dialog
    if (pending) {
      pending.resolve(null);
    }
    pending = { ...req, resolve };
    emit();
  });
}

/** Confirm dialog. Returns true if user confirms. */
export async function appConfirm(
  message: string,
  opts?: { title?: string; confirmLabel?: string; cancelLabel?: string }
): Promise<boolean> {
  const r = await open({
    kind: "confirm",
    title: opts?.title ?? "请确认",
    message,
    confirmLabel: opts?.confirmLabel ?? "确定",
    cancelLabel: opts?.cancelLabel ?? "取消",
  });
  return r === true;
}

/** Prompt dialog. Returns trimmed string or null if cancelled. */
export async function appPrompt(
  message: string,
  defaultValue = "",
  opts?: {
    title?: string;
    confirmLabel?: string;
    cancelLabel?: string;
    required?: boolean;
  }
): Promise<string | null> {
  const r = await open({
    kind: "prompt",
    title: opts?.title ?? "请输入",
    message,
    defaultValue,
    confirmLabel: opts?.confirmLabel ?? "确定",
    cancelLabel: opts?.cancelLabel ?? "取消",
    required: opts?.required ?? true,
  });
  if (typeof r !== "string") return null;
  const s = r.trim();
  if (opts?.required !== false && !s) return null;
  return s;
}

/**
 * Several named actions + cancel. Returns the chosen id, or null if dismissed.
 * First choice is the primary (navy) button.
 */
export async function appChoose(
  message: string,
  opts: {
    title: string;
    choices: DialogChoice[];
    cancelLabel?: string;
  }
): Promise<string | null> {
  if (!opts.choices.length) return null;
  const r = await open({
    kind: "choose",
    title: opts.title,
    message,
    cancelLabel: opts.cancelLabel ?? "取消",
    choices: opts.choices,
  });
  return typeof r === "string" ? r : null;
}

import type { ReactNode } from "react";

export const fieldControlClass =
  "w-full px-3 py-2 text-sm rounded-md border border-lebi-line bg-lebi-surface text-lebi-ink placeholder:text-lebi-ink-muted/70 focus:outline-none focus:ring-2 focus:ring-lebi-primary/30 focus:border-lebi-primary";

export function Field({
  label,
  hint,
  error,
  required,
  children,
}: {
  label?: ReactNode;
  hint?: ReactNode;
  error?: ReactNode;
  required?: boolean;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      {label != null && (
        <label className="block text-sm font-medium text-lebi-ink">
          {label}
          {required ? <span className="text-red-500"> *</span> : null}
        </label>
      )}
      {children}
      {error ? (
        <p className="text-sm text-red-600">{error}</p>
      ) : hint ? (
        <p className="text-xs text-lebi-ink-muted">{hint}</p>
      ) : null}
    </div>
  );
}

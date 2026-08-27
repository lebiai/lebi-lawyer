import type { ReactNode } from "react";
import { cx } from "./cx";

export function EmptyState({
  title,
  description,
  action,
  children,
  tone = "default",
}: {
  title: ReactNode;
  description?: ReactNode;
  action?: ReactNode;
  children?: ReactNode;
  tone?: "default" | "danger";
}) {
  return (
    <div className="flex h-full min-h-[200px] items-center justify-center bg-lebi-surface p-8">
      <div className="max-w-lg text-center">
        <h1
          className={cx(
            "text-xl font-semibold mb-2",
            tone === "danger" ? "text-red-600" : "text-lebi-ink"
          )}
        >
          {title}
        </h1>
        {description ? (
          <p className="text-sm text-lebi-ink-muted mb-3 leading-relaxed">
            {description}
          </p>
        ) : null}
        {children}
        {action ? <div className="mt-4">{action}</div> : null}
      </div>
    </div>
  );
}

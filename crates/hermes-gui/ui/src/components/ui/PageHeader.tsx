import type { ReactNode } from "react";

export function PageHeader({
  title,
  description,
  leading,
  actions,
}: {
  title: ReactNode;
  description?: ReactNode;
  leading?: ReactNode;
  actions?: ReactNode;
}) {
  return (
    <div className="flex items-center gap-2 px-3 py-2 min-w-0">
      {leading}
      <span className="text-sm font-semibold text-lebi-ink truncate">
        {title}
      </span>
      {description ? (
        <span className="hidden sm:inline text-[11px] text-lebi-ink-muted truncate flex-1 min-w-0">
          {description}
        </span>
      ) : (
        <span className="flex-1 min-w-0" />
      )}
      {actions ? (
        <div className="ml-auto shrink-0 flex items-center gap-1">{actions}</div>
      ) : null}
    </div>
  );
}

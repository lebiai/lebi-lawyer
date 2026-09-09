import type { LicenseStatus } from "../../store/licenseStore";

/** Rounded-square path matching the app icon (viewBox 40×40, inset 2, rx 8). */
const SQUARE_RING =
  "M 10,2 H 30 A 8,8 0 0 1 38,10 V 30 A 8,8 0 0 1 30,38 H 10 A 8,8 0 0 1 2,30 V 10 A 8,8 0 0 1 10,2 Z";

function ringColor(status: LicenseStatus | null): string {
  if (!status || status.urgency === "expired" || status.phase === "locked") {
    return "#dc2626";
  }
  if (status.urgency === "expiring" || status.onTrial) {
    return "#b45309";
  }
  return "#1e3a5f";
}

export function BrandMark({
  status,
  title,
  onClick,
  alt,
}: {
  status: LicenseStatus | null;
  title: string;
  onClick: () => void;
  alt: string;
}) {
  const ratio = Math.max(0, Math.min(1, status?.remainingRatio ?? 0));
  const dash = `${ratio * 100} 100`;
  const color = ringColor(status);

  return (
    <button
      type="button"
      onClick={onClick}
      title={title}
      aria-label={title}
      className="relative w-11 h-11 shrink-0"
    >
      <svg className="absolute inset-0" viewBox="0 0 40 40" aria-hidden>
        <path
          d={SQUARE_RING}
          fill="none"
          stroke="currentColor"
          className="text-lebi-line"
          strokeWidth="3"
        />
        <path
          d={SQUARE_RING}
          fill="none"
          stroke={color}
          strokeWidth="3.5"
          strokeLinecap="round"
          strokeLinejoin="round"
          pathLength={100}
          strokeDasharray={dash}
        />
      </svg>
      <img
        src="./app-logo.png"
        alt={alt}
        width={30}
        height={30}
        className="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 w-[30px] h-[30px] rounded-[7px] object-cover"
      />
    </button>
  );
}

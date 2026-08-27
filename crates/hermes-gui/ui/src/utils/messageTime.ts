import { isLocalToday } from "./workRecordGroups";

/** Lawyer-facing clock. Empty string if missing/invalid (do not invent for old messages). */
export function formatSentAt(iso: string | undefined, now = new Date()): string {
  if (!iso) return "";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "";
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  const time = `${hh}:${mm}`;
  if (isLocalToday(iso, now)) return time;
  return `${d.getMonth() + 1}月${d.getDate()}日 ${time}`;
}

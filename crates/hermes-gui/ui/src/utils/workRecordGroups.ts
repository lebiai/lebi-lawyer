/** Last activity for grouping 今日 vs 历史. Prefer mtime; fall back to created. */
export function recordActivityAt(s: { updatedAt?: string; createdAt: string }): string {
  return s.updatedAt || s.createdAt;
}

export function isLocalToday(iso: string, now = new Date()): boolean {
  if (!iso) return false;
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return false;
  return (
    d.getFullYear() === now.getFullYear() &&
    d.getMonth() === now.getMonth() &&
    d.getDate() === now.getDate()
  );
}

export function partitionByToday<T extends { updatedAt?: string; createdAt: string }>(
  items: T[],
  now = new Date()
): { today: T[]; history: T[] } {
  const today: T[] = [];
  const history: T[] = [];
  for (const it of items) {
    if (isLocalToday(recordActivityAt(it), now)) today.push(it);
    else history.push(it);
  }
  return { today, history };
}

export function formatDateTime(value: string | null): string {
  if (!value) {
    return "Never";
  }

  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return date.toLocaleString("en-US", {
    year: "numeric",
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function clampPollInterval(value: number): number {
  if (!Number.isFinite(value)) {
    return 90;
  }
  return Math.min(300, Math.max(15, Math.round(value)));
}

export function normalizeRiotId(gameName: string, tagLine: string): string {
  return `${gameName}#${tagLine}`;
}

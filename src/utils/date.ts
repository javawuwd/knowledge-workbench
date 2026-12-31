/** 秒级时间戳格式化为 yyyy-mm-dd */
export function formatDate(ts: number): string {
  const d = new Date(ts * 1000);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** date input 用的 yyyy-mm-dd */
export function toDateInput(ts: number): string {
  return formatDate(ts);
}

/** yyyy-mm-dd 转秒级时间戳（取当天中午，避免时区导致偏差） */
export function fromDateInput(value: string, fallback: number): number {
  if (!value) return fallback;
  const t = new Date(`${value}T12:00:00`).getTime();
  return Number.isNaN(t) ? fallback : Math.floor(t / 1000);
}

/** 今天 0 点的秒级时间戳 */
export function startOfToday(): number {
  const d = new Date();
  d.setHours(0, 0, 0, 0);
  return Math.floor(d.getTime() / 1000);
}

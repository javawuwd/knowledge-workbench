import type { Item, ItemAction } from "../types";

/** 借出超过该天数视为逾期 */
export const OVERDUE_DAYS = 15;

export const STATUS_LABELS: Record<Item["status"], string> = {
  in_stock: "在库",
  borrowed: "借出中",
  gifted: "已转赠",
};

export const ACTION_LABELS: Record<ItemAction, string> = {
  borrow: "借出",
  return: "归还",
  move: "位置变更",
  gift: "转赠",
};

export const ACTION_ICONS: Record<ItemAction, string> = {
  borrow: "📤",
  return: "📥",
  move: "📍",
  gift: "🎁",
};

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

/** 已借出天数，非借出状态返回 0 */
export function borrowedDays(item: Item): number {
  if (item.status !== "borrowed" || !item.borrowed_at) return 0;
  const days = Math.floor((Date.now() / 1000 - item.borrowed_at) / 86400);
  return Math.max(0, days);
}

/** 逾期天数，未超过阈值返回 0 */
export function overdueDays(item: Item): number {
  const days = borrowedDays(item);
  return days >= OVERDUE_DAYS ? days : 0;
}

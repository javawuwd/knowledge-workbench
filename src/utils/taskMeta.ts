import type { Task } from "../types";
import { formatDate, startOfToday } from "./date";

export { formatDate, toDateInput, fromDateInput } from "./date";

export const PRIORITY_LABELS: Record<number, string> = {
  0: "低",
  1: "中",
  2: "高",
};

export const PRIORITIES = [2, 1, 0]; // 高 / 中 / 低

export function priorityLabel(p: number): string {
  return PRIORITY_LABELS[p] ?? "中";
}

/** 逾期天数，未逾期返回 0 */
export function overdueDaysOf(task: Task): number {
  if (task.done || !task.due_at) return 0;
  const today = startOfToday();
  if (task.due_at >= today) return 0;
  return Math.max(1, Math.round((today - task.due_at) / 86400));
}

export function isDueToday(task: Task): boolean {
  if (!task.due_at) return false;
  const today = startOfToday();
  return task.due_at >= today && task.due_at < today + 86400;
}

/** 截止日期的展示文案 */
export function dueLabel(task: Task): string {
  if (!task.due_at) return "无截止";
  const overdue = overdueDaysOf(task);
  if (overdue > 0) return `逾期 ${overdue} 天`;
  if (isDueToday(task)) return "今天到期";
  const today = startOfToday();
  if (task.due_at < today + 2 * 86400) return "明天到期";
  return formatDate(task.due_at);
}

export function subtaskProgress(task: Task): string {
  if (!task.subtasks.length) return "";
  const done = task.subtasks.filter((s) => s.done).length;
  return `${done}/${task.subtasks.length}`;
}

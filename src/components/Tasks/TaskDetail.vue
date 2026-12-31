<script setup lang="ts">
import { computed, ref } from "vue";
import type { Task } from "../../types";
import * as api from "../../api";
import {
  PRIORITY_LABELS,
  dueLabel,
  formatDate,
  overdueDaysOf,
} from "../../utils/taskMeta";

const props = defineProps<{ task: Task }>();
const emit = defineEmits<{
  edit: [];
  delete: [];
  toggleDone: [];
  changed: [];
}>();

const newSubtask = ref("");
const adding = ref(false);

const overdue = computed(() => overdueDaysOf(props.task) > 0);
const doneCount = computed(() => props.task.subtasks.filter((s) => s.done).length);
const progressPercent = computed(() =>
  props.task.subtasks.length
    ? Math.round((doneCount.value / props.task.subtasks.length) * 100)
    : 0
);

async function toggleSubtask(id: string, done: boolean) {
  try {
    await api.setSubtaskDone(id, !done);
    emit("changed");
  } catch (e) {
    alert("更新子任务失败：" + (e as Error)?.message);
  }
}

async function removeSubtask(id: string) {
  try {
    await api.deleteSubtask(id);
    emit("changed");
  } catch (e) {
    alert("删除子任务失败：" + (e as Error)?.message);
  }
}

async function addSubtask() {
  const title = newSubtask.value.trim();
  if (!title) return;
  adding.value = true;
  try {
    await api.addSubtask(props.task.id, title);
    newSubtask.value = "";
    emit("changed");
  } catch (e) {
    alert("添加子任务失败：" + (e as Error)?.message);
  } finally {
    adding.value = false;
  }
}
</script>

<template>
  <section class="task-detail">
    <div class="detail-paper">
      <div class="detail-head">
        <h2 :class="{ done: task.done }">{{ task.title }}</h2>
        <div class="head-meta">
          <span class="badge" :class="`p${task.priority}`">
            优先级 {{ PRIORITY_LABELS[task.priority] ?? "中" }}
          </span>
          <span class="badge" :class="{ overdue }">📅 {{ dueLabel(task) }}</span>
          <span v-if="task.done" class="badge done-badge">
            ✅ {{ task.done_at ? formatDate(task.done_at) : "" }} 已完成
          </span>
        </div>
        <div v-if="task.tags.length" class="tag-row">
          <span v-for="tag in task.tags" :key="tag" class="tag">#{{ tag }}</span>
        </div>
      </div>

      <p v-if="task.note" class="detail-note">{{ task.note }}</p>

      <div class="subtask-head">
        <span class="subtask-title">
          子任务
          <template v-if="task.subtasks.length">
            （{{ doneCount }}/{{ task.subtasks.length }}）
          </template>
        </span>
        <span v-if="task.subtasks.length" class="progress-track">
          <span class="progress-bar" :style="{ width: `${progressPercent}%` }"></span>
        </span>
      </div>

      <ul class="subtask-list">
        <li v-for="sub in task.subtasks" :key="sub.id" class="subtask-item">
          <label class="subtask-label">
            <input
              type="checkbox"
              :checked="sub.done"
              @change="toggleSubtask(sub.id, sub.done)"
            />
            <span :class="{ done: sub.done }">{{ sub.title }}</span>
          </label>
          <button class="subtask-del" title="删除子任务" @click="removeSubtask(sub.id)">
            ✕
          </button>
        </li>
        <li v-if="!task.subtasks.length" class="subtask-empty">还没有子任务</li>
      </ul>

      <div class="subtask-add">
        <input
          v-model="newSubtask"
          type="text"
          placeholder="添加子任务后回车"
          @keyup.enter="addSubtask"
        />
        <button class="ghost-btn" :disabled="adding || !newSubtask.trim()" @click="addSubtask">
          添加
        </button>
      </div>
    </div>

    <div class="detail-actions">
      <button class="action-btn" :class="{ undo: task.done }" @click="emit('toggleDone')">
        {{ task.done ? "↩️ 撤销完成" : "✅ 标记完成" }}
      </button>
      <span class="spacer"></span>
      <button class="ghost-btn" @click="emit('edit')">✏️ 编辑</button>
      <button class="ghost-btn danger" @click="emit('delete')">🗑 删除</button>
    </div>
  </section>
</template>

<style scoped>
.task-detail {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  background: var(--bg-primary);
}

.detail-paper {
  flex: 1;
  overflow-y: auto;
  padding: 24px 28px;
}

.detail-head h2 {
  margin: 0 0 10px;
  font-size: 20px;
  color: var(--text-primary);
}

.detail-head h2.done {
  text-decoration: line-through;
  color: var(--text-secondary);
}

.head-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.badge {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 10px;
  border: 1px solid var(--border);
  color: var(--text-secondary);
}

.badge.p2 {
  color: #e05252;
  border-color: #e05252;
}

.badge.p1 {
  color: #e6a23c;
  border-color: #e6a23c;
}

.badge.p0 {
  color: #3fa05a;
  border-color: #3fa05a;
}

.badge.overdue {
  color: #e05252;
  border-color: #e05252;
}

.badge.done-badge {
  color: var(--success);
  border-color: var(--success);
}

.tag-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 10px;
}

.tag {
  font-size: 11px;
  color: var(--accent);
  background: var(--bg-tertiary);
  border-radius: 10px;
  padding: 2px 8px;
}

.detail-note {
  margin: 16px 0 0;
  padding: 10px 12px;
  background: var(--bg-secondary);
  border-radius: 6px;
  font-size: 13px;
  color: var(--text-primary);
  white-space: pre-wrap;
}

.subtask-head {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 22px 0 10px;
}

.subtask-title {
  font-size: 13px;
  color: var(--text-secondary);
  white-space: nowrap;
}

.progress-track {
  flex: 1;
  max-width: 220px;
  height: 6px;
  background: var(--bg-tertiary);
  border-radius: 3px;
  overflow: hidden;
}

.progress-bar {
  display: block;
  height: 100%;
  background: var(--accent);
  border-radius: 3px;
  transition: width 0.2s;
}

.subtask-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

.subtask-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 10px;
  border-radius: 6px;
}

.subtask-item:hover {
  background: var(--bg-secondary);
}

.subtask-label {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 13px;
  color: var(--text-primary);
  cursor: pointer;
}

.subtask-label span.done {
  text-decoration: line-through;
  color: var(--text-secondary);
}

.subtask-del {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  opacity: 0;
  transition: opacity 0.15s;
}

.subtask-item:hover .subtask-del {
  opacity: 1;
}

.subtask-del:hover {
  color: #e05252;
}

.subtask-empty {
  font-size: 12px;
  color: var(--text-secondary);
  padding: 6px 10px;
}

.subtask-add {
  display: flex;
  gap: 8px;
  margin-top: 12px;
}

.subtask-add input {
  flex: 1;
  padding: 8px 10px;
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-primary);
  font-size: 13px;
  outline: none;
}

.subtask-add input:focus {
  border-color: var(--accent);
}

.detail-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 16px;
  border-top: 1px solid var(--border);
  background: var(--bg-secondary);
}

.spacer {
  flex: 1;
}

.action-btn,
.ghost-btn {
  padding: 6px 12px;
  border-radius: 6px;
  font-size: 12px;
  cursor: pointer;
  border: 1px solid var(--border);
  background: var(--bg-tertiary);
  color: var(--text-primary);
}

.action-btn {
  border-color: var(--accent);
  color: var(--accent);
}

.action-btn.undo {
  border-color: var(--border);
  color: var(--text-secondary);
}

.ghost-btn:hover,
.action-btn:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.ghost-btn.danger:hover {
  border-color: #e05252;
  color: #e05252;
}

.ghost-btn:disabled {
  opacity: 0.55;
  cursor: default;
}
</style>

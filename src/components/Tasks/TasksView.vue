<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import type { Task } from "../../types";
import * as api from "../../api";
import { renderElementToPdf } from "../../utils/exportPdf";
import TaskDetail from "./TaskDetail.vue";
import TaskFormModal from "./TaskFormModal.vue";
import ContextMenu from "../ui/ContextMenu.vue";
import ConfirmDialog from "../ui/ConfirmDialog.vue";
import {
  PRIORITY_LABELS,
  dueLabel,
  formatDate,
  isDueToday,
  overdueDaysOf,
  subtaskProgress,
} from "../../utils/taskMeta";

type Filter = "all" | "todo" | "today" | "overdue" | "done";

const tasks = ref<Task[]>([]);
const selectedId = ref<string | null>(null);
const keyword = ref("");
const filter = ref<Filter>("all");
const loading = ref(false);
const exporting = ref(false);

const showForm = ref(false);
const editingTask = ref<Task | null>(null);

// 右键菜单 / 删除确认
const taskMenu = ref<{ x: number; y: number; task: Task } | null>(null);
const pendingDelete = ref<Task | null>(null);
const menuItems = computed(() => [
  {
    icon: taskMenu.value?.task.done ? "↩️" : "✅",
    label: taskMenu.value?.task.done ? "撤销完成" : "标记完成",
  },
  { icon: "✏️", label: "编辑任务" },
  { icon: "🗑", label: "删除任务", danger: true },
]);

function openTaskMenu(e: MouseEvent, task: Task) {
  selectedId.value = task.id;
  taskMenu.value = { x: e.clientX, y: e.clientY, task };
}

function onMenuSelect(index: number) {
  const target = taskMenu.value?.task;
  taskMenu.value = null;
  if (!target) return;
  if (index === 0) toggleDone(target);
  else if (index === 1) {
    editingTask.value = target;
    showForm.value = true;
  } else {
    pendingDelete.value = target;
  }
}

async function confirmDeleteTask() {
  const task = pendingDelete.value;
  pendingDelete.value = null;
  if (!task) return;
  try {
    await api.deleteTask(task.id);
    if (selectedId.value === task.id) selectedId.value = null;
    await loadTasks(false);
  } catch (e) {
    alert("删除失败：" + (e as Error)?.message);
  }
}

const selected = computed(
  () => tasks.value.find((t) => t.id === selectedId.value) ?? null
);

const searched = computed(() => {
  const q = keyword.value.trim().toLowerCase();
  if (!q) return tasks.value;
  return tasks.value.filter((t) =>
    [t.title, t.note, t.tags.join(" ")].join(" ").toLowerCase().includes(q)
  );
});

const todoCount = computed(() => tasks.value.filter((t) => !t.done).length);
const todayCount = computed(
  () => tasks.value.filter((t) => !t.done && isDueToday(t)).length
);
const overdueCount = computed(
  () => tasks.value.filter((t) => overdueDaysOf(t) > 0).length
);
const doneCount = computed(() => tasks.value.filter((t) => t.done).length);

function sortTasks(list: Task[]): Task[] {
  return [...list].sort((a, b) => {
    if (a.done !== b.done) return a.done ? 1 : -1;
    if (a.done && b.done) return (b.done_at ?? 0) - (a.done_at ?? 0);
    const ao = overdueDaysOf(a) > 0 ? 0 : 1;
    const bo = overdueDaysOf(b) > 0 ? 0 : 1;
    if (ao !== bo) return ao - bo;
    const ad = a.due_at ?? Number.MAX_SAFE_INTEGER;
    const bd = b.due_at ?? Number.MAX_SAFE_INTEGER;
    if (ad !== bd) return ad - bd;
    return b.priority - a.priority;
  });
}

const visibleTasks = computed(() => {
  const list = searched.value.filter((t) => {
    switch (filter.value) {
      case "todo":
        return !t.done;
      case "today":
        return !t.done && isDueToday(t);
      case "overdue":
        return overdueDaysOf(t) > 0;
      case "done":
        return t.done;
      default:
        return true;
    }
  });
  return sortTasks(list);
});

async function loadTasks(keepSelection = true) {
  loading.value = true;
  try {
    tasks.value = await api.getTasks();
    if (!keepSelection || !tasks.value.some((t) => t.id === selectedId.value)) {
      selectedId.value = visibleTasks.value[0]?.id ?? tasks.value[0]?.id ?? null;
    }
  } catch (e) {
    alert("加载任务失败：" + (e as Error)?.message);
  } finally {
    loading.value = false;
  }
}

function select(task: Task) {
  selectedId.value = task.id;
}

function openCreate() {
  editingTask.value = null;
  showForm.value = true;
}

function openEdit() {
  editingTask.value = selected.value;
  showForm.value = true;
}

async function onSaved() {
  showForm.value = false;
  editingTask.value = null;
  await loadTasks();
}

async function toggleDone(task: Task) {
  try {
    await api.setTaskDone(task.id, !task.done);
    await loadTasks();
  } catch (e) {
    alert("更新任务失败：" + (e as Error)?.message);
  }
}

async function toggleSelected() {
  const task = selected.value;
  if (task) await toggleDone(task);
}

function removeTask() {
  if (selected.value) pendingDelete.value = selected.value;
}

// ========== 导出任务清单 ==========

function cell(text: string, style: string): HTMLTableCellElement {
  const td = document.createElement("td");
  td.textContent = text;
  td.setAttribute("style", style);
  return td;
}

const cellStyle =
  "border:1px solid #ccc;padding:6px 8px;font-size:12px;color:#111;vertical-align:top;";

async function exportTasks() {
  if (tasks.value.length === 0) {
    alert("还没有任务可以导出");
    return;
  }
  exporting.value = true;

  const el = document.createElement("div");
  el.setAttribute(
    "style",
    "position:fixed;left:-10000px;top:0;width:686px;background:#fff;color:#111;font-family:'Microsoft YaHei',sans-serif;padding:0;"
  );

  const title = document.createElement("h1");
  title.textContent = "任务清单";
  title.setAttribute("style", "font-size:22px;margin:0 0 6px;color:#111;");
  el.appendChild(title);

  const sub = document.createElement("div");
  sub.textContent = `导出时间：${formatDate(Math.floor(Date.now() / 1000))}　共 ${
    tasks.value.length
  } 项　未完成 ${todoCount.value} 项${overdueCount.value ? `（逾期 ${overdueCount.value} 项）` : ""}`;
  sub.setAttribute("style", "font-size:12px;color:#555;margin-bottom:14px;");
  el.appendChild(sub);

  const table = document.createElement("table");
  table.setAttribute("style", "border-collapse:collapse;width:100%;");
  const thead = document.createElement("thead");
  const headRow = document.createElement("tr");
  ["序号", "任务", "优先级", "截止", "状态", "子任务", "标签", "备注"].forEach((t) => {
    const th = document.createElement("th");
    th.textContent = t;
    th.setAttribute(
      "style",
      "border:1px solid #ccc;padding:6px 8px;font-size:12px;background:#f2f2f2;color:#111;text-align:left;"
    );
    headRow.appendChild(th);
  });
  thead.appendChild(headRow);
  table.appendChild(thead);

  const tbody = document.createElement("tbody");
  sortTasks(tasks.value).forEach((task, idx) => {
    const tr = document.createElement("tr");
    const status = task.done
      ? `已完成${task.done_at ? `（${formatDate(task.done_at)}）` : ""}`
      : overdueDaysOf(task) > 0
        ? "逾期"
        : "未完成";
    tr.appendChild(cell(String(idx + 1), cellStyle));
    tr.appendChild(cell(task.title, cellStyle));
    tr.appendChild(cell(PRIORITY_LABELS[task.priority] ?? "中", cellStyle));
    tr.appendChild(cell(dueLabel(task), cellStyle));
    tr.appendChild(cell(status, cellStyle));
    tr.appendChild(cell(subtaskProgress(task) || "-", cellStyle));
    tr.appendChild(cell(task.tags.length ? task.tags.join(" / ") : "-", cellStyle));
    tr.appendChild(cell(task.note || "-", cellStyle));
    tbody.appendChild(tr);
  });
  table.appendChild(tbody);
  el.appendChild(table);

  document.body.appendChild(el);
  try {
    const { base64, fileName } = await renderElementToPdf(
      el,
      `任务清单-${formatDate(Math.floor(Date.now() / 1000))}`
    );
    const path = await api.savePdf(fileName, base64);
    if (confirm(`PDF 已导出：\n${path}\n\n是否打开所在文件夹？`)) {
      try {
        await api.revealPath(path);
      } catch (e) {
        alert("打开文件夹失败：" + (e as Error)?.message);
      }
    }
  } catch (e) {
    alert("导出失败：" + (e as Error)?.message);
  } finally {
    el.remove();
    exporting.value = false;
  }
}

// 切换筛选后若当前选中项不在结果里，自动选中第一条
watch([filter, keyword], () => {
  if (!visibleTasks.value.some((t) => t.id === selectedId.value)) {
    selectedId.value = visibleTasks.value[0]?.id ?? null;
  }
});

onMounted(() => loadTasks(false));
</script>

<template>
  <div class="tasks-view">
    <div class="tasks-toolbar">
      <h2>✅ 任务</h2>
      <input v-model="keyword" class="search-input" type="text" placeholder="🔍 搜索任务 / 标签" />
      <div class="filters">
        <button class="chip" :class="{ active: filter === 'all' }" @click="filter = 'all'">
          全部
        </button>
        <button class="chip" :class="{ active: filter === 'todo' }" @click="filter = 'todo'">
          未完成 {{ todoCount }}
        </button>
        <button class="chip" :class="{ active: filter === 'today' }" @click="filter = 'today'">
          今天 {{ todayCount }}
        </button>
        <button
          class="chip"
          :class="{ active: filter === 'overdue' }"
          @click="filter = 'overdue'"
        >
          逾期 {{ overdueCount }}
        </button>
        <button class="chip" :class="{ active: filter === 'done' }" @click="filter = 'done'">
          已完成 {{ doneCount }}
        </button>
      </div>
      <span class="spacer"></span>
      <button class="ghost-btn" :disabled="exporting" @click="exportTasks">
        {{ exporting ? "导出中…" : "📄 导出清单" }}
      </button>
      <button class="primary-btn" @click="openCreate">＋ 新增任务</button>
    </div>

    <div class="tasks-body">
      <div class="list-pane">
        <article
          v-for="task in visibleTasks"
          :key="task.id"
          class="task-card"
          :class="{
            active: task.id === selectedId,
            done: task.done,
            overdue: overdueDaysOf(task) > 0,
          }"
          @click="select(task)"
          @contextmenu.prevent="openTaskMenu($event, task)"
        >
          <button
            class="check"
            :class="{ checked: task.done }"
            :title="task.done ? '标记为未完成' : '标记完成'"
            @click.stop="toggleDone(task)"
          >
            {{ task.done ? "✓" : "" }}
          </button>
          <div class="card-body">
            <div class="card-title">{{ task.title }}</div>
            <div class="card-meta">
              <span class="priority-dot" :class="`p${task.priority}`"></span>
              <span class="meta-text">{{ PRIORITY_LABELS[task.priority] ?? "中" }}</span>
              <span class="meta-text" :class="{ 'due-overdue': overdueDaysOf(task) > 0 }">
                📅 {{ dueLabel(task) }}
              </span>
              <span v-if="task.subtasks.length" class="meta-text">
                ☑ {{ subtaskProgress(task) }}
              </span>
            </div>
            <div v-if="task.tags.length" class="tag-row">
              <span v-for="tag in task.tags" :key="tag" class="tag">#{{ tag }}</span>
            </div>
          </div>
        </article>

        <div v-if="!visibleTasks.length && !loading" class="list-empty">
          {{ filter === "all" ? "还没有任务，点右上角新增" : "该筛选下没有任务" }}
        </div>
      </div>

      <TaskDetail
        v-if="selected"
        :task="selected"
        @edit="openEdit"
        @delete="removeTask"
        @toggle-done="toggleSelected"
        @changed="loadTasks()"
      />
      <div v-else class="detail-empty">
        <div class="empty-icon">✅</div>
        <p>选择左侧任务查看子任务与详情，或新增一条任务</p>
      </div>
    </div>

    <TaskFormModal
      v-if="showForm"
      :task="editingTask"
      @close="showForm = false"
      @saved="onSaved"
    />

    <ContextMenu
      v-if="taskMenu"
      :x="taskMenu.x"
      :y="taskMenu.y"
      :items="menuItems"
      @select="onMenuSelect"
      @close="taskMenu = null"
    />

    <ConfirmDialog
      v-if="pendingDelete"
      :message="`删除任务「${pendingDelete.title}」？`"
      detail="该任务及其子任务将不再显示，且不可恢复。"
      confirm-text="删除"
      danger
      @confirm="confirmDeleteTask"
      @cancel="pendingDelete = null"
    />
  </div>
</template>

<style scoped>
.tasks-view {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  background: var(--bg-primary);
}

.tasks-toolbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-secondary);
  flex-shrink: 0;
  flex-wrap: wrap;
}

.tasks-toolbar h2 {
  margin: 0;
  font-size: 15px;
  color: var(--accent);
  white-space: nowrap;
}

.search-input {
  width: 200px;
  padding: 7px 10px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-primary);
  font-size: 13px;
  outline: none;
}

.search-input:focus {
  border-color: var(--accent);
}

.filters {
  display: flex;
  gap: 6px;
}

.chip {
  padding: 5px 10px;
  font-size: 12px;
  border-radius: 12px;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  white-space: nowrap;
}

.chip.active {
  border-color: var(--accent);
  color: var(--accent);
  background: var(--bg-tertiary);
}

.spacer {
  flex: 1;
}

.ghost-btn {
  padding: 6px 12px;
  border-radius: 6px;
  font-size: 12px;
  cursor: pointer;
  border: 1px solid var(--border);
  background: var(--bg-tertiary);
  color: var(--text-primary);
}

.ghost-btn:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.ghost-btn:disabled {
  opacity: 0.6;
  cursor: default;
}

.primary-btn {
  padding: 7px 14px;
  background: var(--accent);
  color: #fff;
  border: none;
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
}

.primary-btn:hover {
  background: var(--accent-hover);
}

.tasks-body {
  display: flex;
  flex: 1;
  min-height: 0;
}

.list-pane {
  width: 340px;
  flex-shrink: 0;
  overflow-y: auto;
  border-right: 1px solid var(--border);
  padding: 10px;
  background: var(--bg-secondary);
}

.task-card {
  display: flex;
  gap: 10px;
  padding: 10px;
  border-radius: 8px;
  border: 1px solid transparent;
  cursor: pointer;
  margin-bottom: 6px;
  transition: background 0.15s, border-color 0.15s;
}

.task-card:hover {
  background: var(--bg-tertiary);
}

.task-card.active {
  background: var(--bg-tertiary);
  border-color: var(--accent);
}

.task-card.overdue {
  border-left: 3px solid #e05252;
}

.task-card.done {
  opacity: 0.7;
}

.task-card.done .card-title {
  text-decoration: line-through;
  color: var(--text-secondary);
}

.check {
  width: 18px;
  height: 18px;
  flex-shrink: 0;
  margin-top: 2px;
  border-radius: 50%;
  border: 1.5px solid var(--border);
  background: transparent;
  color: #fff;
  font-size: 11px;
  line-height: 1;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0;
}

.check:hover {
  border-color: var(--accent);
}

.check.checked {
  background: var(--accent);
  border-color: var(--accent);
}

.card-body {
  flex: 1;
  min-width: 0;
}

.card-title {
  font-size: 13px;
  color: var(--text-primary);
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 4px;
  flex-wrap: wrap;
}

.priority-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--text-secondary);
}

.priority-dot.p2 {
  background: #e05252;
}

.priority-dot.p1 {
  background: #e6a23c;
}

.priority-dot.p0 {
  background: #3fa05a;
}

.meta-text {
  font-size: 11px;
  color: var(--text-secondary);
  white-space: nowrap;
}

.meta-text.due-overdue {
  color: #e05252;
}

.tag-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 6px;
}

.tag {
  font-size: 11px;
  color: var(--accent);
  background: var(--bg-tertiary);
  border-radius: 10px;
  padding: 1px 7px;
}

.list-empty {
  padding: 30px 10px;
  text-align: center;
  font-size: 12px;
  color: var(--text-secondary);
}

.detail-empty {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  color: var(--text-secondary);
  font-size: 13px;
}

.empty-icon {
  font-size: 48px;
}
</style>

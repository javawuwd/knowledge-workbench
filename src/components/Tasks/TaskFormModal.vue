<script setup lang="ts">
import { ref } from "vue";
import type { Task } from "../../types";
import * as api from "../../api";
import { PRIORITIES, fromDateInput, priorityLabel, toDateInput } from "../../utils/taskMeta";

const props = defineProps<{ task: Task | null }>();
const emit = defineEmits<{ close: []; saved: [] }>();

const title = ref(props.task?.title ?? "");
const note = ref(props.task?.note ?? "");
const priority = ref(props.task?.priority ?? 1);
const due = ref(props.task?.due_at ? toDateInput(props.task.due_at) : "");
const tagsInput = ref((props.task?.tags ?? []).join(", "));
const saving = ref(false);

async function save() {
  if (!title.value.trim()) {
    alert("请填写任务标题");
    return;
  }
  saving.value = true;
  try {
    const payload = {
      title: title.value.trim(),
      note: note.value,
      priority: priority.value,
      due_at: due.value
        ? fromDateInput(due.value, Math.floor(Date.now() / 1000))
        : null,
      tags: tagsInput.value
        .split(/[,，]/)
        .map((t) => t.trim())
        .filter(Boolean),
    };
    if (props.task) await api.updateTask(props.task.id, payload);
    else await api.createTask(payload);
    emit("saved");
  } catch (e) {
    alert("保存失败：" + (e as Error)?.message);
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-container">
      <div class="modal-header">
        <h3>{{ task ? "编辑任务" : "新增任务" }}</h3>
        <button class="icon-btn" @click="emit('close')">✕</button>
      </div>

      <div class="modal-body">
        <div class="form-group">
          <label>任务标题 *</label>
          <input v-model="title" type="text" placeholder="例如：整理 Q4 测试报告" />
        </div>

        <div class="form-row">
          <div class="form-group">
            <label>截止日期</label>
            <div class="due-row">
              <input v-model="due" type="date" />
              <button v-if="due" class="text-btn" @click="due = ''">清除</button>
            </div>
          </div>
          <div class="form-group">
            <label>优先级</label>
            <div class="priority-tabs">
              <button
                v-for="p in PRIORITIES"
                :key="p"
                class="priority-tab"
                :class="[`p${p}`, { active: priority === p }]"
                @click="priority = p"
              >
                {{ priorityLabel(p) }}
              </button>
            </div>
          </div>
        </div>

        <div class="form-group">
          <label>标签（逗号分隔）</label>
          <input v-model="tagsInput" type="text" placeholder="例如：工作, 报告" />
        </div>

        <div class="form-group">
          <label>备注</label>
          <textarea v-model="note" rows="3" placeholder="补充说明、验收标准…"></textarea>
        </div>
      </div>

      <div class="modal-footer">
        <button class="primary-btn" :disabled="saving" @click="save">
          {{ saving ? "保存中…" : "💾 保存" }}
        </button>
        <button class="secondary-btn" @click="emit('close')">取消</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.45);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  backdrop-filter: blur(4px);
}

.modal-container {
  width: 520px;
  max-height: 88vh;
  background: var(--bg-secondary);
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.25);
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 20px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-tertiary);
}

.modal-header h3 {
  margin: 0;
  font-size: 15px;
}

.icon-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 16px;
  cursor: pointer;
  padding: 4px 8px;
  border-radius: 4px;
}

.icon-btn:hover {
  background: var(--bg-primary);
  color: var(--text-primary);
}

.modal-body {
  padding: 18px 20px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.form-row {
  display: flex;
  gap: 12px;
}

.form-row > .form-group {
  flex: 1;
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.form-group label {
  font-size: 12px;
  color: var(--text-secondary);
}

.form-group input,
.form-group textarea {
  padding: 8px 10px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-primary);
  font-size: 13px;
  font-family: inherit;
  outline: none;
  resize: vertical;
}

.form-group input:focus,
.form-group textarea:focus {
  border-color: var(--accent);
}

.due-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.due-row input {
  flex: 1;
  min-width: 0;
}

.text-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  text-decoration: underline;
  white-space: nowrap;
}

.priority-tabs {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 6px;
}

.priority-tab {
  padding: 8px 4px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
}

.priority-tab.active {
  border-color: var(--accent);
  color: var(--accent);
  background: var(--bg-tertiary);
}

.priority-tab.p2.active {
  border-color: #e05252;
  color: #e05252;
}

.priority-tab.p1.active {
  border-color: #e6a23c;
  color: #e6a23c;
}

.priority-tab.p0.active {
  border-color: #3fa05a;
  color: #3fa05a;
}

.modal-footer {
  display: flex;
  gap: 10px;
  padding: 14px 20px;
  border-top: 1px solid var(--border);
}

.primary-btn {
  padding: 8px 20px;
  background: var(--accent);
  color: #fff;
  border: none;
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
}

.primary-btn:disabled {
  opacity: 0.6;
  cursor: default;
}

.secondary-btn {
  padding: 8px 20px;
  background: var(--bg-tertiary);
  color: var(--text-primary);
  border: 1px solid var(--border);
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
}
</style>

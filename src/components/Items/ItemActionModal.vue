<script setup lang="ts">
import { computed, ref } from "vue";
import type { Item, ItemAction } from "../../types";
import * as api from "../../api";
import { ACTION_ICONS, ACTION_LABELS, formatDate, fromDateInput, toDateInput } from "../../utils/itemStatus";

const props = defineProps<{ item: Item; initialAction?: ItemAction }>();
const emit = defineEmits<{ close: []; saved: [] }>();

const actions: ItemAction[] = ["borrow", "return", "move", "gift"];
const action = ref<ItemAction>(props.initialAction ?? "borrow");
const person = ref("");
const location = ref("");
const note = ref("");
const date = ref(toDateInput(Math.floor(Date.now() / 1000)));
const saving = ref(false);

const personLabel = computed(() => {
  if (action.value === "borrow") return "借给谁 *";
  if (action.value === "gift") return "转赠给谁 *";
  if (action.value === "return") return "归还人";
  return "";
});

const showPerson = computed(() => action.value !== "move");
const showLocation = computed(() => action.value === "move");

async function submit() {
  if (action.value === "borrow" && !person.value.trim()) {
    alert("请填写借用人");
    return;
  }
  if (action.value === "gift" && !person.value.trim()) {
    alert("请填写受赠人");
    return;
  }
  if (action.value === "move" && !location.value.trim()) {
    alert("请填写新位置");
    return;
  }

  saving.value = true;
  try {
    await api.addItemLog({
      itemId: props.item.id,
      action: action.value,
      person: person.value.trim(),
      location: location.value.trim(),
      note: note.value,
      at: fromDateInput(date.value, Math.floor(Date.now() / 1000)),
    });
    emit("saved");
  } catch (e) {
    alert("记录失败：" + (e as Error)?.message);
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-container">
      <div class="modal-header">
        <h3>记录流转 · {{ item.name }}</h3>
        <button class="icon-btn" @click="emit('close')">✕</button>
      </div>

      <div class="modal-body">
        <div class="action-tabs">
          <button
            v-for="a in actions"
            :key="a"
            class="action-tab"
            :class="{ active: action === a }"
            @click="action = a"
          >
            {{ ACTION_ICONS[a] }} {{ ACTION_LABELS[a] }}
          </button>
        </div>

        <div v-if="showPerson" class="form-group">
          <label>{{ personLabel }}</label>
          <input
            v-model="person"
            type="text"
            :placeholder="action === 'return' ? '谁还回来的（可不填）' : '姓名 / 称呼'"
          />
        </div>

        <div v-if="showLocation" class="form-group">
          <label>新位置 *</label>
          <input v-model="location" type="text" placeholder="例如：书房防潮箱" />
        </div>

        <div class="form-group">
          <label>{{ ACTION_LABELS[action] }}日期</label>
          <input v-model="date" type="date" />
        </div>

        <div class="form-group">
          <label>备注</label>
          <textarea v-model="note" rows="3" placeholder="用途、约定归还时间、状态说明…"></textarea>
        </div>

        <p class="tip">
          当前状态：{{ item.status === "borrowed" ? `借出中（${item.borrower ?? "未知"}，${item.borrowed_at ? formatDate(item.borrowed_at) : ""} 起）` : item.status === "gifted" ? "已转赠" : "在库" }}
        </p>
      </div>

      <div class="modal-footer">
        <button class="primary-btn" :disabled="saving" @click="submit">
          {{ saving ? "保存中…" : "记录" }}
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
  background: rgba(0, 0, 0, 0.6);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  backdrop-filter: blur(4px);
}

.modal-container {
  width: 480px;
  max-height: 88vh;
  background: var(--bg-secondary);
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.4);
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

.action-tabs {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
}

.action-tab {
  padding: 8px 4px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  transition: all 0.15s;
}

.action-tab:hover {
  color: var(--text-primary);
}

.action-tab.active {
  border-color: var(--accent);
  color: var(--accent);
  background: var(--bg-tertiary);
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

.tip {
  margin: 0;
  font-size: 12px;
  color: var(--text-secondary);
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

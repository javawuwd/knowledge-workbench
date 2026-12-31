<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { Item, ItemAction, ItemLog } from "../../types";
import * as api from "../../api";
import { useKnowledgeStore } from "../../stores/knowledge";
import { renderElementToPdf } from "../../utils/exportPdf";
import {
  ACTION_ICONS,
  ACTION_LABELS,
  OVERDUE_DAYS,
  STATUS_LABELS,
  borrowedDays,
  formatDate,
  overdueDays,
} from "../../utils/itemStatus";

const props = defineProps<{ item: Item; logs: ItemLog[] }>();
const emit = defineEmits<{
  action: [action: ItemAction];
  edit: [];
  delete: [];
}>();

const store = useKnowledgeStore();

const detailRef = ref<HTMLElement | null>(null);
const exporting = ref(false);

const overdue = computed(() => overdueDays(props.item));
const days = computed(() => borrowedDays(props.item));

const photoSrc = computed(() =>
  props.item.photo ? store.resolveImage(props.item.photo) : ""
);

watch(
  () => props.item.photo,
  (p) => {
    if (p) store.preloadImage(p);
  },
  { immediate: true }
);

async function exportRecord() {
  const el = detailRef.value;
  if (!el) return;
  if (props.logs.length === 0) {
    alert("该物品还没有流转记录，无需导出");
    return;
  }
  exporting.value = true;
  try {
    const name = `物品-${props.item.name}`.replace(/[\\/:*?"<>|]/g, "_");
    const { base64, fileName } = await renderElementToPdf(el, name);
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
    exporting.value = false;
  }
}
</script>

<template>
  <section class="item-detail">
    <div ref="detailRef" class="detail-paper">
      <div class="detail-head">
        <div class="head-main">
          <h2>{{ item.name }}</h2>
          <div class="head-meta">
            <span class="badge" :class="item.status">{{ STATUS_LABELS[item.status] }}</span>
            <span v-if="item.category" class="meta-text">{{ item.category }}</span>
            <span v-if="item.location" class="meta-text">📍 {{ item.location }}</span>
          </div>
        </div>
        <img v-if="photoSrc" :src="photoSrc" class="detail-photo" alt="物品照片" />
      </div>

      <p v-if="overdue" class="overdue-line">
        ⏰ 已借出 {{ days }} 天，超过 {{ OVERDUE_DAYS }} 天提醒线
      </p>
      <p v-else-if="item.status === 'borrowed'" class="meta-text borrowed-line">
        借给 {{ item.borrower || "未知" }}<template v-if="item.borrowed_at">，{{ formatDate(item.borrowed_at) }} 起</template>（已 {{ days }} 天）
      </p>

      <p v-if="item.note" class="detail-note">{{ item.note }}</p>

      <div class="timeline-title">流转记录（{{ logs.length }}）</div>
      <ol class="timeline">
        <li v-for="log in logs" :key="log.id" class="timeline-item">
          <span class="timeline-icon">{{ ACTION_ICONS[log.action] }}</span>
          <div class="timeline-body">
            <div class="timeline-row">
              <span class="timeline-action">{{ ACTION_LABELS[log.action] }}</span>
              <span class="timeline-date">{{ formatDate(log.at) }}</span>
            </div>
            <div v-if="log.person || log.location" class="timeline-sub">
              <span v-if="log.person">{{ log.action === "gift" ? "受赠人" : "对象" }}：{{ log.person }}</span>
              <span v-if="log.location">位置：{{ log.location }}</span>
            </div>
            <div v-if="log.note" class="timeline-note">{{ log.note }}</div>
          </div>
        </li>
        <li v-if="!logs.length" class="timeline-empty">还没有流转记录</li>
      </ol>
    </div>

    <div class="detail-actions">
      <button class="action-btn borrow" @click="emit('action', 'borrow')">📤 借出</button>
      <button class="action-btn" @click="emit('action', 'return')">📥 归还</button>
      <button class="action-btn" @click="emit('action', 'move')">📍 变更位置</button>
      <button class="action-btn" @click="emit('action', 'gift')">🎁 转赠</button>
      <span class="spacer"></span>
      <button class="ghost-btn" @click="emit('edit')">✏️ 编辑</button>
      <button class="ghost-btn" :disabled="exporting" @click="exportRecord">
        {{ exporting ? "导出中…" : "📄 导出记录" }}
      </button>
      <button class="ghost-btn danger" @click="emit('delete')">🗑 删除</button>
    </div>
  </section>
</template>

<style scoped>
.item-detail {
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

.detail-head {
  display: flex;
  gap: 16px;
  align-items: flex-start;
  justify-content: space-between;
}

.head-main h2 {
  margin: 0 0 8px;
  font-size: 20px;
  color: var(--text-primary);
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

.badge.borrowed {
  color: #e6a23c;
  border-color: #e6a23c;
}

.badge.gifted {
  color: var(--text-secondary);
}

.badge.in_stock {
  color: #3fa05a;
  border-color: #3fa05a;
}

.meta-text {
  font-size: 12px;
  color: var(--text-secondary);
}

.detail-photo {
  width: 140px;
  height: 140px;
  object-fit: cover;
  border-radius: 8px;
  border: 1px solid var(--border);
}

.overdue-line {
  margin: 14px 0 0;
  font-size: 13px;
  color: #e6a23c;
}

.borrowed-line {
  margin: 14px 0 0;
}

.detail-note {
  margin: 14px 0 0;
  padding: 10px 12px;
  background: var(--bg-secondary);
  border-radius: 6px;
  font-size: 13px;
  color: var(--text-primary);
  white-space: pre-wrap;
}

.timeline-title {
  margin: 22px 0 10px;
  font-size: 13px;
  color: var(--text-secondary);
}

.timeline {
  list-style: none;
  margin: 0;
  padding: 0 0 0 4px;
  border-left: 1px solid var(--border);
}

.timeline-item {
  display: flex;
  gap: 10px;
  padding: 0 0 16px 14px;
  position: relative;
}

.timeline-icon {
  position: absolute;
  left: -15px;
  top: -2px;
  background: var(--bg-primary);
  font-size: 12px;
}

.timeline-body {
  flex: 1;
}

.timeline-row {
  display: flex;
  align-items: baseline;
  gap: 10px;
}

.timeline-action {
  font-size: 13px;
  color: var(--text-primary);
  font-weight: 500;
}

.timeline-date {
  font-size: 12px;
  color: var(--text-secondary);
}

.timeline-sub {
  margin-top: 2px;
  font-size: 12px;
  color: var(--text-secondary);
  display: flex;
  gap: 12px;
}

.timeline-note {
  margin-top: 4px;
  font-size: 12px;
  color: var(--text-secondary);
  white-space: pre-wrap;
}

.timeline-empty {
  font-size: 12px;
  color: var(--text-secondary);
  padding-left: 14px;
}

.detail-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 16px;
  border-top: 1px solid var(--border);
  background: var(--bg-secondary);
  flex-wrap: wrap;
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

.action-btn:hover,
.ghost-btn:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.action-btn.borrow {
  border-color: var(--accent);
  color: var(--accent);
}

.ghost-btn.danger:hover {
  border-color: #e04f4f;
  color: #e04f4f;
}

.ghost-btn:disabled {
  opacity: 0.6;
  cursor: default;
}
</style>

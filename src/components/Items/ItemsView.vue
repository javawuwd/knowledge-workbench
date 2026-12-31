<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import type { Item, ItemAction, ItemLog } from "../../types";
import * as api from "../../api";
import { useKnowledgeStore } from "../../stores/knowledge";
import { renderElementToPdf } from "../../utils/exportPdf";
import ItemDetail from "./ItemDetail.vue";
import ItemFormModal from "./ItemFormModal.vue";
import ItemActionModal from "./ItemActionModal.vue";
import ContextMenu from "../ui/ContextMenu.vue";
import ConfirmDialog from "../ui/ConfirmDialog.vue";
import {
  OVERDUE_DAYS,
  STATUS_LABELS,
  borrowedDays,
  formatDate,
  overdueDays,
} from "../../utils/itemStatus";

const store = useKnowledgeStore();

type Filter = "all" | "in_stock" | "borrowed" | "gifted";

const items = ref<Item[]>([]);
const selectedId = ref<string | null>(null);
const logs = ref<ItemLog[]>([]);
const keyword = ref("");
const filter = ref<Filter>("all");
const showGifted = ref(false);
const loading = ref(false);
const exporting = ref(false);

const showForm = ref(false);
const editingItem = ref<Item | null>(null);

const actionTarget = ref<Item | null>(null);
const actionKind = ref<ItemAction>("borrow");

// 右键菜单 / 删除确认
const itemMenu = ref<{ x: number; y: number; item: Item } | null>(null);
const pendingDelete = ref<Item | null>(null);

const menuItems = [
  { icon: "📤", label: "记录借出" },
  { icon: "✏️", label: "编辑物品" },
  { icon: "🗑", label: "删除物品", danger: true },
];

function openItemMenu(e: MouseEvent, item: Item) {
  selectedId.value = item.id;
  itemMenu.value = { x: e.clientX, y: e.clientY, item };
}

function onMenuSelect(index: number) {
  const target = itemMenu.value?.item;
  itemMenu.value = null;
  if (!target) return;
  if (index === 0) {
    actionKind.value = "borrow";
    actionTarget.value = target;
  } else if (index === 1) {
    editingItem.value = target;
    showForm.value = true;
  } else {
    pendingDelete.value = target;
  }
}

async function confirmDeleteItem() {
  const item = pendingDelete.value;
  pendingDelete.value = null;
  if (!item) return;
  try {
    await api.deleteItem(item.id);
    if (selectedId.value === item.id) selectedId.value = null;
    await loadItems(false);
    await loadLogs();
  } catch (e) {
    alert("删除失败：" + (e as Error)?.message);
  }
}

const selected = computed(
  () => items.value.find((i) => i.id === selectedId.value) ?? null
);

const searched = computed(() => {
  const q = keyword.value.trim().toLowerCase();
  if (!q) return items.value;
  return items.value.filter((it) =>
    [it.name, it.category, it.location, it.note]
      .join(" ")
      .toLowerCase()
      .includes(q)
  );
});

const overdueCount = computed(
  () => items.value.filter((it) => overdueDays(it) > 0).length
);
const borrowedCount = computed(
  () => items.value.filter((it) => it.status === "borrowed").length
);

function sortItems(list: Item[]): Item[] {
  const weight = (it: Item) =>
    overdueDays(it) > 0 ? 0 : it.status === "borrowed" ? 1 : 2;
  return [...list].sort(
    (a, b) => weight(a) - weight(b) || b.last_action_at - a.last_action_at
  );
}

const visibleItems = computed(() =>
  sortItems(
    searched.value.filter((it) =>
      filter.value === "all" ? it.status !== "gifted" : it.status === filter.value
    )
  )
);

const giftedItems = computed(() =>
  filter.value === "gifted"
    ? []
    : sortItems(searched.value.filter((it) => it.status === "gifted"))
);

function thumb(item: Item): string {
  return item.photo ? store.resolveImage(item.photo) : "";
}

async function loadItems(keepSelection = true) {
  loading.value = true;
  try {
    items.value = await api.getItems();
    items.value.forEach((it) => {
      if (it.photo) store.preloadImage(it.photo);
    });
    if (!keepSelection || !items.value.some((i) => i.id === selectedId.value)) {
      selectedId.value = visibleItems.value[0]?.id ?? items.value[0]?.id ?? null;
    }
  } catch (e) {
    alert("加载物品失败：" + (e as Error)?.message);
  } finally {
    loading.value = false;
  }
}

async function loadLogs() {
  if (!selectedId.value) {
    logs.value = [];
    return;
  }
  try {
    logs.value = await api.getItemLogs(selectedId.value);
  } catch (e) {
    logs.value = [];
    alert("加载流转记录失败：" + (e as Error)?.message);
  }
}

function select(item: Item) {
  selectedId.value = item.id;
}

function openCreate() {
  editingItem.value = null;
  showForm.value = true;
}

function openEdit() {
  editingItem.value = selected.value;
  showForm.value = true;
}

function openAction(action: ItemAction) {
  if (!selected.value) return;
  actionKind.value = action;
  actionTarget.value = selected.value;
}

async function onSaved() {
  showForm.value = false;
  editingItem.value = null;
  await loadItems();
  await loadLogs();
}

async function onLogSaved() {
  actionTarget.value = null;
  await loadItems();
  await loadLogs();
}

function removeItem() {
  if (selected.value) pendingDelete.value = selected.value;
}

// ========== 导出台账 ==========

function cell(text: string, style: string): HTMLTableCellElement {
  const td = document.createElement("td");
  td.textContent = text;
  td.setAttribute("style", style);
  return td;
}

const cellStyle =
  "border:1px solid #ccc;padding:6px 8px;font-size:12px;color:#111;vertical-align:top;";

async function exportLedger() {
  if (items.value.length === 0) {
    alert("还没有物品可以导出");
    return;
  }
  exporting.value = true;
  const el = document.createElement("div");
  el.setAttribute(
    "style",
    "position:fixed;left:-10000px;top:0;width:686px;background:#fff;color:#111;font-family:'Microsoft YaHei',sans-serif;padding:0;"
  );

  const title = document.createElement("h1");
  title.textContent = "物品台账";
  title.setAttribute("style", "font-size:22px;margin:0 0 6px;color:#111;");
  el.appendChild(title);

  const sub = document.createElement("div");
  sub.textContent = `导出时间：${formatDate(Math.floor(Date.now() / 1000))}　共 ${
    items.value.length
  } 件　借出中 ${borrowedCount.value} 件${overdueCount.value ? `（逾期 ${overdueCount.value} 件）` : ""}`;
  sub.setAttribute("style", "font-size:12px;color:#555;margin-bottom:14px;");
  el.appendChild(sub);

  const table = document.createElement("table");
  table.setAttribute("style", "border-collapse:collapse;width:100%;");
  const thead = document.createElement("thead");
  const headRow = document.createElement("tr");
  ["序号", "名称", "分类", "状态", "当前位置", "对象", "最近流转", "备注"].forEach((t) => {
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
  items.value.forEach((it, idx) => {
    const tr = document.createElement("tr");
    const obj =
      it.status === "borrowed" && it.borrower
        ? `借给 ${it.borrower}`
        : it.status === "gifted"
          ? "已转赠"
          : "";
    tr.appendChild(cell(String(idx + 1), cellStyle));
    tr.appendChild(cell(it.name, cellStyle));
    tr.appendChild(cell(it.category || "-", cellStyle));
    tr.appendChild(
      cell(
        overdueDays(it) > 0
          ? `${STATUS_LABELS[it.status]} · 逾期 ${borrowedDays(it)} 天`
          : STATUS_LABELS[it.status],
        cellStyle
      )
    );
    tr.appendChild(cell(it.location || "-", cellStyle));
    tr.appendChild(cell(obj || "-", cellStyle));
    tr.appendChild(cell(formatDate(it.last_action_at), cellStyle));
    tr.appendChild(cell(it.note || "-", cellStyle));
    tbody.appendChild(tr);
  });
  table.appendChild(tbody);
  el.appendChild(table);

  const footer = document.createElement("div");
  footer.textContent = `借出超过 ${OVERDUE_DAYS} 天视为逾期`;
  footer.setAttribute("style", "margin-top:10px;font-size:11px;color:#888;");
  el.appendChild(footer);

  document.body.appendChild(el);
  try {
    const { base64, fileName } = await renderElementToPdf(
      el,
      `物品台账-${formatDate(Math.floor(Date.now() / 1000))}`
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

watch(selectedId, loadLogs);

onMounted(async () => {
  await loadItems(false);
  await loadLogs();
});
</script>

<template>
  <div class="items-view">
    <div class="items-toolbar">
      <h2>📦 物品流转</h2>
      <input v-model="keyword" class="search-input" type="text" placeholder="🔍 搜索物品 / 分类 / 位置" />
      <div class="filters">
        <button class="chip" :class="{ active: filter === 'all' }" @click="filter = 'all'">
          全部
        </button>
        <button
          class="chip"
          :class="{ active: filter === 'in_stock' }"
          @click="filter = 'in_stock'"
        >
          在库
        </button>
        <button
          class="chip"
          :class="{ active: filter === 'borrowed' }"
          @click="filter = 'borrowed'"
        >
          借出中 {{ borrowedCount }}
        </button>
        <button
          class="chip warn"
          :class="{ active: filter === 'gifted' }"
          @click="filter = 'gifted'"
        >
          已转赠
        </button>
      </div>
      <span v-if="overdueCount" class="overdue-tip">⏰ {{ overdueCount }} 件逾期</span>
      <span class="spacer"></span>
      <button class="ghost-btn" :disabled="exporting" @click="exportLedger">
        {{ exporting ? "导出中…" : "📄 导出台账" }}
      </button>
      <button class="primary-btn" @click="openCreate">＋ 新增物品</button>
    </div>

    <div class="items-body">
      <div class="list-pane">
        <article
          v-for="item in visibleItems"
          :key="item.id"
          class="item-card"
          :class="{ active: item.id === selectedId, overdue: overdueDays(item) > 0 }"
          @click="select(item)"
          @contextmenu.prevent="openItemMenu($event, item)"
        >
          <div class="thumb">
            <img v-if="thumb(item)" :src="thumb(item)" alt="" />
            <span v-else>📦</span>
          </div>
          <div class="card-body">
            <div class="card-title">{{ item.name }}</div>
            <div class="card-meta">
              <span class="badge" :class="item.status">{{ STATUS_LABELS[item.status] }}</span>
              <span v-if="item.location" class="loc">📍 {{ item.location }}</span>
            </div>
            <div v-if="overdueDays(item) > 0" class="warn-line">
              ⏰ 已借出 {{ borrowedDays(item) }} 天（{{ item.borrower || "?" }}）
            </div>
            <div v-else-if="item.status === 'borrowed'" class="sub-line">
              借给 {{ item.borrower || "未知" }}
            </div>
          </div>
        </article>

        <div v-if="!visibleItems.length && !loading" class="list-empty">
          {{ filter === "all" ? "还没有物品，点右上角新增" : "该状态下没有物品" }}
        </div>

        <div v-if="giftedItems.length" class="gifted-group">
          <button class="gifted-toggle" @click="showGifted = !showGifted">
            {{ showGifted ? "▾" : "▸" }} 已转赠（{{ giftedItems.length }}）
          </button>
          <template v-if="showGifted">
            <article
              v-for="item in giftedItems"
              :key="item.id"
              class="item-card gifted"
              :class="{ active: item.id === selectedId }"
              @click="select(item)"
              @contextmenu.prevent="openItemMenu($event, item)"
            >
              <div class="thumb">
                <img v-if="thumb(item)" :src="thumb(item)" alt="" />
                <span v-else>📦</span>
              </div>
              <div class="card-body">
                <div class="card-title">{{ item.name }}</div>
                <div class="card-meta">
                  <span class="badge gifted">已转赠</span>
                  <span class="loc">{{ formatDate(item.last_action_at) }}</span>
                </div>
              </div>
            </article>
          </template>
        </div>
      </div>

      <ItemDetail
        v-if="selected"
        :item="selected"
        :logs="logs"
        @action="openAction"
        @edit="openEdit"
        @delete="removeItem"
      />
      <div v-else class="detail-empty">
        <div class="empty-icon">📦</div>
        <p>选择左侧物品查看流转记录，或新增一件物品</p>
      </div>
    </div>

    <ItemFormModal
      v-if="showForm"
      :item="editingItem"
      @close="showForm = false"
      @saved="onSaved"
    />

    <ItemActionModal
      v-if="actionTarget"
      :item="actionTarget"
      :initial-action="actionKind"
      @close="actionTarget = null"
      @saved="onLogSaved"
    />

    <ContextMenu
      v-if="itemMenu"
      :x="itemMenu.x"
      :y="itemMenu.y"
      :items="menuItems"
      @select="onMenuSelect"
      @close="itemMenu = null"
    />

    <ConfirmDialog
      v-if="pendingDelete"
      :message="`删除物品「${pendingDelete.name}」？`"
      detail="该物品及其流转记录将不再显示，且不可恢复。"
      confirm-text="删除"
      danger
      @confirm="confirmDeleteItem"
      @cancel="pendingDelete = null"
    />
  </div>
</template>

<style scoped>
.items-view {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  background: var(--bg-primary);
}

.items-toolbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-secondary);
  flex-shrink: 0;
}

.items-toolbar h2 {
  margin: 0;
  font-size: 15px;
  color: var(--accent);
  white-space: nowrap;
}

.search-input {
  width: 220px;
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

.overdue-tip {
  font-size: 12px;
  color: #e6a23c;
  white-space: nowrap;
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

.items-body {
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

.item-card {
  display: flex;
  gap: 10px;
  padding: 10px;
  border-radius: 8px;
  border: 1px solid transparent;
  cursor: pointer;
  margin-bottom: 6px;
  transition: background 0.15s, border-color 0.15s;
}

.item-card:hover {
  background: var(--bg-tertiary);
}

.item-card.active {
  background: var(--bg-tertiary);
  border-color: var(--accent);
}

.item-card.overdue {
  border-left: 3px solid #e6a23c;
}

.item-card.gifted {
  opacity: 0.75;
}

.thumb {
  width: 48px;
  height: 48px;
  flex-shrink: 0;
  border-radius: 6px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 20px;
  overflow: hidden;
}

.thumb img {
  width: 100%;
  height: 100%;
  object-fit: cover;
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

.badge {
  font-size: 11px;
  padding: 1px 7px;
  border-radius: 10px;
  border: 1px solid var(--border);
  color: var(--text-secondary);
  white-space: nowrap;
}

.badge.borrowed {
  color: #e6a23c;
  border-color: #e6a23c;
}

.badge.in_stock {
  color: #3fa05a;
  border-color: #3fa05a;
}

.loc {
  font-size: 11px;
  color: var(--text-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.warn-line {
  margin-top: 4px;
  font-size: 11px;
  color: #e6a23c;
}

.sub-line {
  margin-top: 4px;
  font-size: 11px;
  color: var(--text-secondary);
}

.list-empty {
  padding: 30px 10px;
  text-align: center;
  font-size: 12px;
  color: var(--text-secondary);
}

.gifted-group {
  margin-top: 10px;
  border-top: 1px dashed var(--border);
  padding-top: 8px;
}

.gifted-toggle {
  width: 100%;
  text-align: left;
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  padding: 4px 2px 8px;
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

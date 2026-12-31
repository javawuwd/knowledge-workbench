<script setup lang="ts">
import { ref, computed } from "vue";
import { useKnowledgeStore } from "../../stores/knowledge";
import ContextMenu from "../ui/ContextMenu.vue";
import ConfirmDialog from "../ui/ConfirmDialog.vue";

const store = useKnowledgeStore();
const showNewNotebook = ref(false);
const newNotebookName = ref("");
const showNewNote = ref(false);
const newNoteTitle = ref("");

const groupedNotes = computed(() => {
  const groups = new Map<string, { notebook: any; notes: any[] }>();
  store.notebooks.forEach((nb) => {
    groups.set(nb.id, { notebook: nb, notes: [] });
  });
  // 用全量笔记统计各笔记本数量，避免受当前筛选影响
  store.notes.forEach((note) => {
    const g = groups.get(note.notebook_id);
    if (g) g.notes.push(note);
  });
  return groups;
});

async function handleCreateNotebook() {
  if (!newNotebookName.value.trim()) return;
  await store.createNotebook(newNotebookName.value.trim());
  newNotebookName.value = "";
  showNewNotebook.value = false;
}

async function handleCreateNote() {
  if (!newNoteTitle.value.trim() || !store.selectedNotebookId) return;
  await store.createNote(store.selectedNotebookId, newNoteTitle.value.trim());
  newNoteTitle.value = "";
  showNewNote.value = false;
}

function selectAllNotes() {
  store.selectedNotebookId = null;
}

async function handleDeleteNotebook(nb: { id: string; name: string }) {
  requestNotebookDelete(nb.id);
}

async function handleDeleteNote(note: { id: string; title: string }) {
  requestNoteDelete(note.id);
}

// ========== 右键菜单 ==========
type MenuKind = "notebook" | "note" | "all";

const menu = ref<{
  x: number;
  y: number;
  kind: MenuKind;
  notebookId?: string;
  noteId?: string;
} | null>(null);

const menuItems = computed(() => {
  if (!menu.value) return [];
  if (menu.value.kind === "notebook") {
    return [
      { icon: "📝", label: "新建笔记" },
      { icon: "🗑", label: "删除笔记本", danger: true },
    ];
  }
  if (menu.value.kind === "note") {
    return [
      { icon: "📝", label: "新建笔记" },
      { icon: "🗑", label: "删除笔记", danger: true },
    ];
  }
  return [{ icon: "📝", label: "新建笔记" }];
});

function openNotebookMenu(e: MouseEvent, nb: { id: string }) {
  menu.value = { x: e.clientX, y: e.clientY, kind: "notebook", notebookId: nb.id };
}

function openNoteMenu(e: MouseEvent, note: { id: string; notebook_id: string }) {
  menu.value = {
    x: e.clientX,
    y: e.clientY,
    kind: "note",
    notebookId: note.notebook_id,
    noteId: note.id,
  };
}

function openAllMenu(e: MouseEvent) {
  menu.value = { x: e.clientX, y: e.clientY, kind: "all" };
}

function startCreateNote(notebookId?: string) {
  if (notebookId) store.selectedNotebookId = notebookId;
  showNewNote.value = true;
}

function onMenuSelect(index: number) {
  const m = menu.value;
  menu.value = null;
  if (!m) return;
  if (m.kind === "notebook") {
    if (index === 0) startCreateNote(m.notebookId);
    else if (m.notebookId) requestNotebookDelete(m.notebookId);
  } else if (m.kind === "note") {
    if (index === 0) startCreateNote(m.notebookId);
    else if (m.noteId) requestNoteDelete(m.noteId);
  } else {
    startCreateNote(store.selectedNotebookId ?? undefined);
  }
}

// ========== 删除确认（用应用内弹窗，避免 WebView 原生 confirm 失效） ==========
const pendingDelete = ref<{
  type: "notebook" | "note";
  id: string;
  message: string;
  detail: string;
} | null>(null);

function requestNotebookDelete(id: string) {
  const nb = store.notebooks.find((n) => n.id === id);
  if (!nb) return;
  const count = groupedNotes.value.get(id)?.notes.length || 0;
  pendingDelete.value = {
    type: "notebook",
    id,
    message: `删除笔记本「${nb.name}」？`,
    detail: count > 0 ? `其中 ${count} 条笔记将一并删除，且不可恢复。` : "该操作不可恢复。",
  };
}

function requestNoteDelete(id: string) {
  const note = store.notes.find((n) => n.id === id);
  if (!note) return;
  pendingDelete.value = {
    type: "note",
    id,
    message: `删除笔记「${note.title || "无标题"}」？`,
    detail: "删除后不可恢复。",
  };
}

async function confirmDelete() {
  const p = pendingDelete.value;
  pendingDelete.value = null;
  if (!p) return;
  try {
    if (p.type === "notebook") await store.removeNotebook(p.id);
    else await store.removeNote(p.id);
  } catch (e) {
    alert(`删除失败：${(e as Error)?.message ?? e}`);
  }
}

const cleaning = ref(false);
const purging = ref(false);
const showPurgeConfirm = ref(false);

async function handleCleanupAssets() {
  if (!confirm("将删除 data/assets 下没有被任何未删除笔记引用的图片，是否继续？")) return;
  cleaning.value = true;
  try {
    const removed = await store.cleanupOrphanAssets();
    alert(removed > 0 ? `已清理 ${removed} 个未引用的图片文件` : "没有需要清理的图片");
  } catch (e) {
    alert("清理失败：" + (e as Error)?.message);
  } finally {
    cleaning.value = false;
  }
}

async function handlePurgeDeleted() {
  showPurgeConfirm.value = false;
  purging.value = true;
  try {
    const removed = await store.purgeDeletedNotes();
    alert(
      removed > 0
        ? `已彻底清理 ${removed} 条已删除笔记，并压缩数据库文件`
        : "没有需要清理的已删除笔记"
    );
  } catch (e) {
    alert("清理失败：" + (e as Error)?.message);
  } finally {
    purging.value = false;
  }
}
</script>

<template>
  <aside class="sidebar">
    <!-- 笔记本管理 -->
    <div class="section">
      <div class="section-header">
        <span class="section-title">📁 笔记本</span>
        <button class="mini-btn" @click="showNewNotebook = true">+</button>
      </div>

      <div v-if="showNewNotebook" class="inline-input">
        <input
          v-model="newNotebookName"
          type="text"
          placeholder="笔记本名称"
          @keyup.enter="handleCreateNotebook"
          @keyup.escape="showNewNotebook = false"
          ref="input"
        />
        <div class="inline-actions">
          <button @click="handleCreateNotebook">✓</button>
          <button @click="showNewNotebook = false">✕</button>
        </div>
      </div>

      <div class="notebook-list">
        <div
          class="notebook-item"
          :class="{ active: store.selectedNotebookId === null && !store.searchQuery }"
          @click="selectAllNotes"
          @contextmenu.prevent="openAllMenu($event)"
        >
          <span>📋 全部笔记</span>
        </div>
        <div
          v-for="nb in store.notebooks"
          :key="nb.id"
          class="notebook-item"
          :class="{ active: store.selectedNotebookId === nb.id }"
          @click="store.selectNotebook(nb.id)"
          @contextmenu.prevent="openNotebookMenu($event, nb)"
        >
          <span class="item-name">📁 {{ nb.name }}</span>
          <span class="item-meta">
            <span class="count">{{ groupedNotes.get(nb.id)?.notes.length || 0 }}</span>
            <button class="del-btn" title="删除笔记本" @click.stop="handleDeleteNotebook(nb)">🗑</button>
          </span>
        </div>
      </div>
    </div>

    <!-- 笔记列表 -->
    <div class="section flex-1">
      <div class="section-header">
        <span class="section-title">📝 笔记</span>
        <button
          class="mini-btn"
          :disabled="!store.selectedNotebookId && store.notebooks.length === 0"
          @click="showNewNote = true"
        >
          +
        </button>
      </div>

      <div v-if="showNewNote" class="inline-input">
        <input
          v-model="newNoteTitle"
          type="text"
          placeholder="笔记标题"
          @keyup.enter="handleCreateNote"
          @keyup.escape="showNewNote = false"
        />
      </div>

      <div class="note-list">
        <div
          v-for="note in store.allNotes"
          :key="note.id"
          class="note-item"
          :class="{ active: store.currentNote?.id === note.id }"
          @click="store.selectNote(note.id)"
          @contextmenu.prevent="openNoteMenu($event, note)"
        >
          <button class="del-btn note-del" title="删除笔记" @click.stop="handleDeleteNote(note)">🗑</button>
          <div class="note-title">{{ note.title || "无标题" }}</div>
          <div class="note-excerpt">
            {{ note.content.substring(0, 60) || "空笔记" }}...
          </div>
          <div v-if="note.tags.length" class="note-tags">
            <span v-for="tag in note.tags" :key="tag" class="tag">#{{ tag }}</span>
          </div>
        </div>
        <div v-if="store.allNotes.length === 0" class="empty-list">
          <span>暂无笔记</span>
        </div>
      </div>

      <div class="sidebar-footer">
        <button class="cleanup-btn" :disabled="cleaning" @click="handleCleanupAssets">
          🧹 {{ cleaning ? "清理中..." : "清理未引用图片" }}
        </button>
        <button class="cleanup-btn" :disabled="purging" @click="showPurgeConfirm = true">
          🗑 {{ purging ? "清理中..." : "彻底清理已删除笔记" }}
        </button>
      </div>
    </div>

    <!-- 右键菜单 -->
    <ContextMenu
      v-if="menu"
      :x="menu.x"
      :y="menu.y"
      :items="menuItems"
      @select="onMenuSelect"
      @close="menu = null"
    />

    <!-- 删除确认 -->
    <ConfirmDialog
      v-if="pendingDelete"
      :message="pendingDelete.message"
      :detail="pendingDelete.detail"
      confirm-text="删除"
      danger
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />

    <!-- 彻底清理确认 -->
    <ConfirmDialog
      v-if="showPurgeConfirm"
      message="彻底清理已删除笔记？"
      detail="将永久删除所有已标记删除的笔记（含已删除的空笔记本），并压缩数据库文件，操作不可恢复。"
      confirm-text="彻底清理"
      danger
      @confirm="handlePurgeDeleted"
      @cancel="showPurgeConfirm = false"
    />
  </aside>
</template>

<style scoped>
.sidebar {
  width: 260px;
  min-width: 260px;
  background: var(--bg-secondary);
  border-right: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.section {
  padding: 12px;
  border-bottom: 1px solid var(--border);
  overflow-y: auto;
}

.section.flex-1 {
  flex: 1;
  border-bottom: none;
}

.section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}

.section-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.mini-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  cursor: pointer;
  font-size: 16px;
  padding: 2px 8px;
  border-radius: 4px;
  transition: all 0.2s;
}

.mini-btn:hover:not(:disabled) {
  background: var(--bg-tertiary);
  color: var(--accent);
}

.mini-btn:disabled {
  opacity: 0.3;
  cursor: not-allowed;
}

.inline-input {
  display: flex;
  gap: 6px;
  padding: 8px 0;
}

.inline-input input {
  flex: 1;
  padding: 6px 8px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  font-size: 13px;
  outline: none;
}

.inline-input input:focus {
  border-color: var(--accent);
}

.inline-actions {
  display: flex;
  gap: 4px;
}

.inline-actions button {
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  cursor: pointer;
  padding: 4px 8px;
}

.notebook-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.notebook-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 10px;
  border-radius: 4px;
  cursor: pointer;
  font-size: 13px;
  color: var(--text-secondary);
  transition: all 0.15s;
}

.item-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.item-meta {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}

/* 悬停显示的删除按钮 */
.del-btn {
  display: none;
  background: transparent;
  border: none;
  cursor: pointer;
  font-size: 12px;
  line-height: 1;
  color: var(--text-secondary);
  padding: 2px 4px;
  border-radius: 3px;
}

.notebook-item:hover .del-btn,
.note-item:hover .del-btn {
  display: inline-block;
}

.del-btn:hover {
  color: #fff;
  background: var(--accent);
}

.note-item {
  position: relative;
}

.note-del {
  position: absolute;
  top: 6px;
  right: 6px;
  z-index: 1;
}

.notebook-item:hover {
  background: var(--bg-tertiary);
  color: var(--text-primary);
}

.notebook-item.active {
  background: var(--accent);
  color: white;
}

.notebook-item .count {
  font-size: 11px;
  opacity: 0.7;
}

.note-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.note-item {
  padding: 8px 10px;
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.15s;
  border: 1px solid transparent;
}

.note-item:hover {
  background: var(--bg-tertiary);
}

.note-item.active {
  background: var(--bg-tertiary);
  border-color: var(--accent);
}

.note-title {
  font-size: 14px;
  font-weight: 500;
  margin-bottom: 4px;
  padding-right: 24px;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.note-excerpt {
  font-size: 12px;
  color: var(--text-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.note-tags {
  margin-top: 4px;
  display: flex;
  gap: 4px;
  flex-wrap: wrap;
}

.tag {
  font-size: 11px;
  color: var(--accent);
  background: var(--bg-tertiary);
  padding: 1px 6px;
  border-radius: 8px;
}

.empty-list {
  text-align: center;
  padding: 24px;
  color: var(--text-secondary);
  font-size: 13px;
}

.sidebar-footer {
  margin-top: 12px;
  padding-top: 10px;
  border-top: 1px solid var(--border);
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.cleanup-btn {
  width: 100%;
  padding: 6px 8px;
  background: transparent;
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  transition: all 0.15s;
}

.cleanup-btn:hover:not(:disabled) {
  color: var(--accent);
  border-color: var(--accent);
}

.cleanup-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>

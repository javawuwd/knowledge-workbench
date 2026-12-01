<script setup lang="ts">
import { ref, watch, computed, onMounted } from "vue";
import { useKnowledgeStore } from "../../stores/knowledge";

const store = useKnowledgeStore();
const title = ref("");
const content = ref("");
const lastSaved = ref("");

onMounted(() => {
  title.value = store.currentNote?.title ?? "";
  content.value = store.currentNote?.content ?? "";
});

watch(
  () => store.currentNote?.id,
  () => {
    title.value = store.currentNote?.title ?? "";
    content.value = store.currentNote?.content ?? "";
  }
);

// 自动保存（防抖）
let saveTimer: ReturnType<typeof setTimeout> | null = null;
function scheduleAutoSave() {
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    save();
  }, 1500);
}

async function save() {
  await store.saveNote(title.value, content.value);
  const now = new Date();
  lastSaved.value = `${now.getHours().toString().padStart(2, "0")}:${now
    .getMinutes()
    .toString()
    .padStart(2, "0")}`;
}

const isDirty = computed(() => {
  return (
    title.value !== store.currentNote?.title ||
    content.value !== store.currentNote?.content
  );
});

async function moveToNotebook(nbId: string) {
  await store.moveCurrentNote(nbId);
}
</script>

<template>
  <div class="editor">
    <!-- 笔记头部 -->
    <div class="editor-header">
      <input
        v-model="title"
        class="title-input"
        type="text"
        placeholder="笔记标题"
        @input="scheduleAutoSave"
      />
      <div class="header-actions">
        <span v-if="isDirty" class="dirty-indicator">● 未保存</span>
        <span v-else-if="lastSaved" class="saved-indicator">✓ 已保存 {{ lastSaved }}</span>
        <button class="action-btn" @click="save" title="保存 (Ctrl+S)">💾</button>

        <!-- 移动到笔记本 -->
        <select
          class="notebook-select"
          :value="store.currentNote?.notebook_id"
          @change="moveToNotebook(($event.target as HTMLSelectElement).value)"
        >
          <option v-for="nb in store.notebooks" :key="nb.id" :value="nb.id">
            📁 {{ nb.name }}
          </option>
        </select>

        <button
          class="action-btn danger"
          @click="store.deleteCurrentNote()"
          title="删除"
        >
          🗑️
        </button>
      </div>
    </div>

    <!-- 自动分类建议 -->
    <div
      v-if="store.classifySuggestion"
      class="classify-banner"
      :class="{ suggest: store.classifySuggestion.action === 'suggest' }"
    >
      <div class="classify-info">
        <span class="classify-icon">🤖</span>
        <span>
          <template v-if="store.classifySuggestion.action === 'auto_move'">
            规则「{{ store.classifySuggestion.rule_name }}」自动匹配，将移动到
          </template>
          <template v-else-if="store.classifySuggestion.action === 'suggest'">
            规则「{{ store.classifySuggestion.rule_name }}」建议移动到
          </template>
          <template v-else>
            建议标签
          </template>
          <strong>📁 {{ store.classifySuggestion.target_notebook_name }}</strong>
          <span class="confidence">
            (置信度 {{ (store.classifySuggestion.confidence * 100).toFixed(0) }}%)
          </span>
        </span>
      </div>
      <div class="classify-actions">
        <button v-if="store.classifySuggestion.action === 'suggest'" class="accept-btn" @click="store.acceptSuggestedMove">
          ✓ 接受
        </button>
        <button class="dismiss-btn" @click="store.classifySuggestion = null">✕ 忽略</button>
      </div>
    </div>

    <!-- Markdown 编辑器 -->
    <textarea
      v-model="content"
      class="markdown-editor"
      placeholder="开始写点什么吧... 支持 Markdown 语法"
      @input="scheduleAutoSave"
      spellcheck="false"
    ></textarea>
  </div>
</template>

<style scoped>
.editor {
  flex: 1;
  display: flex;
  flex-direction: column;
  background: var(--bg-primary);
  border-right: 1px solid var(--border);
}

.editor-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 20px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-secondary);
  gap: 16px;
}

.title-input {
  flex: 1;
  min-width: 0;
  background: transparent;
  border: none;
  font-size: 20px;
  font-weight: 600;
  color: var(--text-primary);
  outline: none;
}

.title-input::placeholder {
  color: var(--text-secondary);
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.dirty-indicator {
  font-size: 11px;
  color: var(--warning);
  white-space: nowrap;
  flex-shrink: 0;
}

.saved-indicator {
  font-size: 11px;
  color: var(--success);
  white-space: nowrap;
  flex-shrink: 0;
}

.action-btn {
  background: transparent;
  border: none;
  font-size: 16px;
  cursor: pointer;
  padding: 6px;
  border-radius: 4px;
  transition: all 0.2s;
}

.action-btn:hover {
  background: var(--bg-tertiary);
}

.action-btn.danger:hover {
  background: rgba(233, 69, 96, 0.2);
}

.notebook-select {
  padding: 6px 10px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  font-size: 13px;
  cursor: pointer;
}

/* 分类建议横幅 */
.classify-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 20px;
  background: linear-gradient(90deg, rgba(74, 222, 128, 0.15), transparent);
  border-bottom: 1px solid var(--border);
  gap: 16px;
}

.classify-banner.suggest {
  background: linear-gradient(90deg, rgba(251, 191, 36, 0.15), transparent);
}

.classify-info {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 13px;
}

.classify-icon {
  font-size: 16px;
}

.confidence {
  font-size: 11px;
  color: var(--text-secondary);
  margin-left: 6px;
}

.classify-actions {
  display: flex;
  gap: 8px;
  flex-shrink: 0;
}

.accept-btn {
  padding: 4px 12px;
  background: var(--success);
  color: var(--bg-primary);
  border: none;
  border-radius: 4px;
  font-size: 12px;
  cursor: pointer;
  font-weight: 500;
}

.accept-btn:hover {
  opacity: 0.9;
}

.dismiss-btn {
  background: transparent;
  border: 1px solid var(--border);
  color: var(--text-secondary);
  border-radius: 4px;
  padding: 4px 10px;
  font-size: 12px;
  cursor: pointer;
}

.dismiss-btn:hover {
  background: var(--bg-tertiary);
  color: var(--text-primary);
}

/* Markdown 编辑器 */
.markdown-editor {
  flex: 1;
  width: 100%;
  padding: 20px;
  background: transparent;
  border: none;
  color: var(--text-primary);
  font-family: "JetBrains Mono", "Fira Code", "Consolas", monospace;
  font-size: 14px;
  line-height: 1.7;
  resize: none;
  outline: none;
  tab-size: 2;
}

.markdown-editor::placeholder {
  color: var(--text-secondary);
}
</style>

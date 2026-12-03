<script setup lang="ts">
import { ref, watch, computed, onMounted, nextTick } from "vue";
import { useKnowledgeStore } from "../../stores/knowledge";
import * as api from "../../api";
import { renderElementToPdf } from "../../utils/exportPdf";

const store = useKnowledgeStore();
const title = ref("");
const content = ref("");
const lastSaved = ref("");
const textareaRef = ref<HTMLTextAreaElement | null>(null);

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

// 导出 PDF：先保存，再把预览区渲染成 PDF 文件保存到 data/exports/
const exporting = ref(false);
async function exportPdf() {
  if (exporting.value) return;
  if (saveTimer) {
    clearTimeout(saveTimer);
    saveTimer = null;
  }
  await save();
  await nextTick();

  const el = document.querySelector(".markdown-body") as HTMLElement | null;
  if (!el) {
    alert("未找到预览内容，无法导出");
    return;
  }

  exporting.value = true;
  try {
    const name = (title.value.trim() || "笔记").replace(/\.pdf$/i, "");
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

// ========== 图片粘贴 / 拖拽 ==========
function readFileAsDataURL(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result as string);
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
}

// 在光标处插入文本并恢复焦点
function insertAtCursor(text: string) {
  const el = textareaRef.value;
  const start = el?.selectionStart ?? content.value.length;
  const end = el?.selectionEnd ?? start;
  content.value = `${content.value.slice(0, start)}${text}${content.value.slice(end)}`;
  scheduleAutoSave();
  nextTick(() => {
    if (el) {
      const pos = start + text.length;
      el.focus();
      el.setSelectionRange(pos, pos);
    }
  });
}

async function handleImageFile(file: File) {
  try {
    const dataUrl = await readFileAsDataURL(file);
    const base64 = dataUrl.split(",")[1] ?? "";
    const relPath = await api.saveAttachment(file.name || "image.png", base64);
    insertAtCursor(`\n![](./${relPath})\n`);
    // 立刻预加载，让预览马上显示
    await store.preloadImage(relPath);
  } catch (e) {
    alert("图片保存失败：" + (e as Error)?.message);
  }
}

function onPaste(e: ClipboardEvent) {
  const data = e.clipboardData;
  if (!data) return;
  const files: File[] = [];
  // 优先从 items 取图片（剪贴板截图通常在这里）
  for (let i = 0; i < data.items.length; i++) {
    const it = data.items[i];
    if (it.type.startsWith("image/")) {
      const f = it.getAsFile();
      if (f) files.push(f);
    }
  }
  // 兜底：files（部分环境图片以文件形式出现）
  if (files.length === 0) {
    for (let i = 0; i < data.files.length; i++) {
      const f = data.files[i];
      if (f.type.startsWith("image/")) files.push(f);
    }
  }
  if (files.length === 0) return; // 非图片粘贴走默认行为（粘贴文本）
  e.preventDefault();
  files.forEach(handleImageFile);
}

function onDrop(e: DragEvent) {
  const files = e.dataTransfer?.files;
  if (!files || files.length === 0) return;
  e.preventDefault();
  for (let i = 0; i < files.length; i++) {
    const f = files[i];
    if (f.type.startsWith("image/")) handleImageFile(f);
  }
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
        <button
          class="action-btn"
          :disabled="exporting"
          @click="exportPdf"
          :title="exporting ? '正在生成 PDF...' : '导出 PDF'"
        >
          {{ exporting ? "⏳" : "📄" }}
        </button>

        <!-- 所属笔记本（切换即移动笔记） -->
        <label class="notebook-picker" title="所属笔记本，切换后会移动到该笔记本">
          <span class="notebook-label">所属</span>
          <select
            class="notebook-select"
            :value="store.currentNote?.notebook_id"
            @change="moveToNotebook(($event.target as HTMLSelectElement).value)"
          >
            <option v-for="nb in store.notebooks" :key="nb.id" :value="nb.id">
              📁 {{ nb.name }}
            </option>
          </select>
        </label>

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
      ref="textareaRef"
      v-model="content"
      class="markdown-editor"
      placeholder="开始写点什么吧... 支持 Markdown 语法，可直接粘贴或拖入图片"
      @input="scheduleAutoSave"
      @paste="onPaste"
      @dragover.prevent
      @drop="onDrop"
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

.notebook-picker {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0 4px 0 10px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-secondary);
  font-size: 12px;
  flex-shrink: 0;
  cursor: pointer;
}

.notebook-label {
  white-space: nowrap;
}

.notebook-select {
  padding: 6px 4px 6px 0;
  background: transparent;
  border: none;
  outline: none;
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

<script setup lang="ts">
import { ref, onMounted, watch } from "vue";
import { useKnowledgeStore } from "./stores/knowledge";
import Sidebar from "./components/Sidebar/Sidebar.vue";
import Editor from "./components/Editor/Editor.vue";
import Preview from "./components/Preview/Preview.vue";
import RuleManager from "./components/Rules/RuleManager.vue";
import { parseTestItemsYaml } from "./utils/testItemsYaml";

const store = useKnowledgeStore();
const showRules = ref(false);

// ========== 明暗主题 ==========
type Theme = "dark" | "light";
const THEME_KEY = "kw-theme";
const theme = ref<Theme>((localStorage.getItem(THEME_KEY) as Theme) || "dark");

function applyTheme(t: Theme) {
  document.documentElement.dataset.theme = t;
  localStorage.setItem(THEME_KEY, t);
}

applyTheme(theme.value);

function toggleTheme() {
  theme.value = theme.value === "dark" ? "light" : "dark";
  applyTheme(theme.value);
}

// ========== 从 YAML 导入测试项 ==========
const yamlInput = ref<HTMLInputElement | null>(null);

function pickYaml() {
  yamlInput.value?.click();
}

async function onYamlFile(e: Event) {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  try {
    const parsed = parseTestItemsYaml(await file.text(), file.name);
    if (parsed.enabledCount === 0) {
      alert("该 YAML 中没有启用的测试项（test_items 全部为 false）");
      return;
    }
    const skipTip =
      parsed.skippedCount > 0
        ? `\n${parsed.skippedCount} 个跳过项不会导入。`
        : "";
    const ok = confirm(
      `检测到 ${parsed.enabledCount} 个启用测试项，将导入到新笔记本「${parsed.notebookName}」。${skipTip}\n\n继续？`
    );
    if (!ok) return;
    await store.importTestItems(parsed);
    alert(`导入成功：${parsed.enabledCount} 个测试项`);
  } catch (err) {
    alert("导入失败：" + (err as Error)?.message);
  }
}

onMounted(async () => {
  await store.loadAll();
});

// 全局快捷键
onMounted(() => {
  window.addEventListener("keydown", (e) => {
    // Ctrl/Cmd + S 保存
    if ((e.ctrlKey || e.metaKey) && e.key === "s") {
      e.preventDefault();
      store.saveNote();
    }
    // Ctrl/Cmd + N 新建笔记
    if ((e.ctrlKey || e.metaKey) && e.key === "n" && !e.shiftKey) {
      e.preventDefault();
      if (store.selectedNotebookId) {
        store.createNote(store.selectedNotebookId, "未命名笔记");
      }
    }
    // Ctrl/Cmd + , 规则设置
    if ((e.ctrlKey || e.metaKey) && e.key === ",") {
      e.preventDefault();
      showRules.value = !showRules.value;
    }
  });
});
</script>

<template>
  <div class="app-container">
    <!-- 顶部工具栏 -->
    <header class="toolbar">
      <div class="toolbar-left">
        <span class="logo">📚 知识工作台</span>
        <button class="icon-btn" @click="showRules = !showRules" title="规则设置 (Ctrl+,)">
          ⚙️
        </button>
        <button class="icon-btn" @click="pickYaml" title="从 YAML 导入测试项">
          📥
        </button>
        <input
          ref="yamlInput"
          type="file"
          accept=".yaml,.yml"
          class="hidden-file"
          @change="onYamlFile"
        />
      </div>
      <div class="toolbar-center">
        <input
          v-model="store.searchQuery"
          class="search-input"
          type="text"
          placeholder="🔍 搜索笔记..."
        />
      </div>
      <div class="toolbar-right">
        <span class="status">
          {{ store.notes.length }} 条笔记 · {{ store.rules.filter(r => r.enabled).length }} 条启用规则
        </span>
        <button
          class="icon-btn"
          :title="theme === 'dark' ? '切换到亮色主题' : '切换到暗色主题'"
          @click="toggleTheme"
        >
          {{ theme === "dark" ? "☀️" : "🌙" }}
        </button>
      </div>
    </header>

    <div class="main-content">
      <Sidebar />
      <Editor v-if="store.currentNote" />
      <div v-else class="empty-state">
        <div class="empty-icon">📝</div>
        <p>从左侧选择一条笔记，或创建新笔记开始</p>
        <button
          v-if="store.selectedNotebookId"
          class="primary-btn"
          @click="store.createNote(store.selectedNotebookId, '未命名笔记')"
        >
          新建笔记 (Ctrl+N)
        </button>
      </div>
      <Preview v-if="store.currentNote" />
    </div>

    <!-- 规则管理弹窗 -->
    <RuleManager v-if="showRules" @close="showRules = false" />
  </div>
</template>

<style scoped>
.app-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  width: 100%;
}

.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 48px;
  padding: 0 16px;
  background: var(--bg-secondary);
  border-bottom: 1px solid var(--border);
  flex-shrink: 0;
}

.toolbar-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo {
  font-size: 16px;
  font-weight: 600;
  color: var(--accent);
}

.icon-btn {
  background: transparent;
  border: none;
  font-size: 18px;
  cursor: pointer;
  padding: 4px 8px;
  border-radius: 4px;
  color: var(--text-secondary);
  transition: all 0.2s;
}

.icon-btn:hover {
  background: var(--bg-tertiary);
  color: var(--text-primary);
}

.hidden-file {
  display: none;
}

.toolbar-center {
  flex: 1;
  max-width: 480px;
  margin: 0 24px;
}

.search-input {
  width: 100%;
  padding: 8px 12px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-primary);
  font-size: 14px;
  outline: none;
  transition: border-color 0.2s;
}

.search-input:focus {
  border-color: var(--accent);
}

.search-input::placeholder {
  color: var(--text-secondary);
}

.status {
  font-size: 12px;
  color: var(--text-secondary);
}

.toolbar-right {
  display: flex;
  align-items: center;
  gap: 12px;
}

.main-content {
  display: flex;
  flex: 1;
  overflow: hidden;
}

.empty-state {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 16px;
  color: var(--text-secondary);
}

.empty-icon {
  font-size: 64px;
}

.primary-btn {
  padding: 10px 24px;
  background: var(--accent);
  color: white;
  border: none;
  border-radius: 6px;
  font-size: 14px;
  cursor: pointer;
  transition: background 0.2s;
}

.primary-btn:hover {
  background: var(--accent-hover);
}
</style>

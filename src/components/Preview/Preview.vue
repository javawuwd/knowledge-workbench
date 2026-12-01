<script setup lang="ts">
import { computed } from "vue";
import { marked } from "marked";
import { useKnowledgeStore } from "../../stores/knowledge";

const store = useKnowledgeStore();

marked.setOptions({
  breaks: true,
  gfm: true,
});

const htmlContent = computed(() => {
  if (!store.currentNote) return "";
  // 把本地附件引用（./assets/xxx）替换为已缓存的 data URL，让图片能在预览里显示
  const resolved = store.currentNote.content.replace(
    /(!\[[^\]]*\]\()([^)\s]+)(\))/g,
    (_m, pre: string, src: string, post: string) =>
      `${pre}${store.resolveImage(src)}${post}`
  );
  return marked.parse(resolved) as string;
});
</script>

<template>
  <div class="preview">
    <div class="preview-header">
      <span class="preview-title">👁 预览</span>
    </div>
    <div class="markdown-body" v-html="htmlContent"></div>
  </div>
</template>

<style scoped>
.preview {
  width: 40%;
  min-width: 300px;
  display: flex;
  flex-direction: column;
  background: var(--bg-primary);
}

.preview-header {
  padding: 8px 16px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-secondary);
}

.preview-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.markdown-body {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
  color: var(--text-primary);
  font-size: 14px;
  line-height: 1.7;
}

.markdown-body :deep(h1) {
  font-size: 24px;
  font-weight: 700;
  margin: 24px 0 16px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border);
}

.markdown-body :deep(h2) {
  font-size: 20px;
  font-weight: 600;
  margin: 20px 0 12px;
}

.markdown-body :deep(h3) {
  font-size: 16px;
  font-weight: 600;
  margin: 16px 0 8px;
}

.markdown-body :deep(p) {
  margin: 8px 0;
}

.markdown-body :deep(ul),
.markdown-body :deep(ol) {
  margin: 8px 0;
  padding-left: 24px;
}

.markdown-body :deep(li) {
  margin: 4px 0;
}

.markdown-body :deep(code) {
  background: var(--bg-tertiary);
  padding: 2px 6px;
  border-radius: 4px;
  font-family: "JetBrains Mono", "Fira Code", "Consolas", monospace;
  font-size: 13px;
}

.markdown-body :deep(pre) {
  background: var(--bg-secondary);
  padding: 16px;
  border-radius: 8px;
  overflow-x: auto;
  margin: 12px 0;
}

.markdown-body :deep(pre code) {
  background: transparent;
  padding: 0;
}

.markdown-body :deep(blockquote) {
  border-left: 3px solid var(--accent);
  padding-left: 16px;
  margin: 12px 0;
  color: var(--text-secondary);
}

.markdown-body :deep(a) {
  color: var(--accent);
  text-decoration: none;
}

.markdown-body :deep(a:hover) {
  text-decoration: underline;
}

.markdown-body :deep(table) {
  width: 100%;
  border-collapse: collapse;
  margin: 12px 0;
}

.markdown-body :deep(th),
.markdown-body :deep(td) {
  border: 1px solid var(--border);
  padding: 8px 12px;
  text-align: left;
}

.markdown-body :deep(th) {
  background: var(--bg-tertiary);
}

.markdown-body :deep(hr) {
  border: none;
  border-top: 1px solid var(--border);
  margin: 20px 0;
}

.markdown-body :deep(img) {
  max-width: 100%;
  border-radius: 4px;
}
</style>

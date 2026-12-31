import { defineStore } from "pinia";
import { ref, computed, watch } from "vue";
import type { Notebook, Note, ClassifyRule, ClassifyResult } from "../types";
import type { TestItemsImport } from "../utils/testItemsYaml";
import * as api from "../api";

export const useKnowledgeStore = defineStore("knowledge", () => {
  // 状态
  const notebooks = ref<Notebook[]>([]);
  const notes = ref<Note[]>([]);
  const rules = ref<ClassifyRule[]>([]);
  const currentNote = ref<Note | null>(null);
  const selectedNotebookId = ref<string | null>(null);
  const searchQuery = ref("");
  const classifySuggestion = ref<ClassifyResult | null>(null);
  // 图片附件缓存：relPath -> data: URL
  const imageCache = ref<Record<string, string>>({});

  // 计算属性
  const allNotes = computed(() => {
    if (searchQuery.value.trim()) {
      const q = searchQuery.value.toLowerCase();
      return notes.value.filter(
        (n) =>
          n.title.toLowerCase().includes(q) ||
          n.content.toLowerCase().includes(q) ||
          n.tags.some((t) => t.toLowerCase().includes(q))
      );
    }
    if (selectedNotebookId.value) {
      return notes.value.filter(
        (n) => n.notebook_id === selectedNotebookId.value
      );
    }
    return notes.value;
  });

  const currentNotebook = computed(() =>
    notebooks.value.find((n) => n.id === selectedNotebookId.value)
  );

  // 操作
  async function loadAll() {
    await Promise.all([loadNotebooks(), loadNotes(), loadRules()]);
    if (!selectedNotebookId.value && notebooks.value.length > 0) {
      selectedNotebookId.value = notebooks.value[0].id;
    }
  }

  async function loadNotebooks() {
    notebooks.value = await api.getNotebooks();
  }

  async function loadNotes() {
    notes.value = await api.getNotes();
  }

  async function loadRules() {
    rules.value = await api.getRules();
  }

  async function selectNotebook(id: string | null) {
    selectedNotebookId.value = id;
    currentNote.value = null;
  }

  async function selectNote(id: string) {
    currentNote.value = notes.value.find((n) => n.id === id) ?? null;
    // 自动触发分类建议
    await checkClassification();
  }

  async function createNotebook(name: string) {
    const nb = await api.createNotebook(name);
    notebooks.value.push(nb);
    return nb;
  }

  async function createNote(notebookId: string, title: string, content = "") {
    const note = await api.createNote({ notebook_id: notebookId, title, content });
    notes.value.unshift(note);
    currentNote.value = note;
    return note;
  }

  async function saveNote(title?: string, content?: string) {
    if (!currentNote.value) return;
    const newTitle = title ?? currentNote.value.title;
    const newContent = content ?? currentNote.value.content;
    await api.updateNote({
      id: currentNote.value.id,
      title: newTitle,
      content: newContent,
    });
    currentNote.value.title = newTitle;
    currentNote.value.content = newContent;
    // 更新列表
    const idx = notes.value.findIndex((n) => n.id === currentNote.value!.id);
    if (idx >= 0) {
      notes.value[idx] = { ...currentNote.value };
    }
  }

  async function deleteCurrentNote() {
    if (!currentNote.value) return;
    await api.deleteNote(currentNote.value.id);
    notes.value = notes.value.filter((n) => n.id !== currentNote.value!.id);
    currentNote.value = null;
  }

  async function moveCurrentNote(notebookId: string) {
    if (!currentNote.value) return;
    await api.moveNote(currentNote.value.id, notebookId);
    currentNote.value.notebook_id = notebookId;
    const idx = notes.value.findIndex((n) => n.id === currentNote.value!.id);
    if (idx >= 0) {
      notes.value[idx] = { ...currentNote.value };
    }
    classifySuggestion.value = null;
  }

  async function checkClassification() {
    if (!currentNote.value) {
      classifySuggestion.value = null;
      return;
    }
    const result = await api.classifyNote(currentNote.value.id);
    classifySuggestion.value = result;
  }

  async function acceptSuggestedMove() {
    if (
      classifySuggestion.value?.target_notebook_id &&
      classifySuggestion.value.action !== "auto_tag"
    ) {
      await moveCurrentNote(classifySuggestion.value.target_notebook_id);
    }
  }

  async function removeNotebook(id: string) {
    await api.deleteNotebook(id);
    notebooks.value = notebooks.value.filter((n) => n.id !== id);
    notes.value = notes.value.filter((n) => n.notebook_id !== id);
    if (selectedNotebookId.value === id) selectedNotebookId.value = null;
    if (currentNote.value?.notebook_id === id) currentNote.value = null;
  }

  async function removeNote(id: string) {
    await api.deleteNote(id);
    notes.value = notes.value.filter((n) => n.id !== id);
    if (currentNote.value?.id === id) currentNote.value = null;
  }

  // 清理未被引用的图片附件，返回删除数量
  async function cleanupOrphanAssets(): Promise<number> {
    return api.cleanupOrphanAssets();
  }

  // 彻底清理已软删除的笔记，返回清理数量
  async function purgeDeletedNotes(): Promise<number> {
    return api.purgeDeletedNotes();
  }

  // 从 YAML 解析结果导入：新建笔记本 + 一条汇总笔记
  async function importTestItems(parsed: TestItemsImport) {
    const nb = await api.createNotebook(parsed.notebookName);
    notebooks.value.push(nb);
    const note = await api.createNote({
      notebook_id: nb.id,
      title: parsed.title,
      content: parsed.content,
    });
    notes.value.unshift(note);
    searchQuery.value = "";
    selectedNotebookId.value = nb.id;
    currentNote.value = note;
    return note;
  }

  // ========== 图片附件 ==========
  function normSrc(src: string): string {
    let s = src.trim();
    if (s.startsWith("./")) s = s.slice(2);
    if (s.startsWith("/")) s = s.slice(1);
    return s;
  }

  function isLocalAsset(src: string): boolean {
    return normSrc(src).startsWith("assets/");
  }

  function mimeOf(ext: string): string {
    switch ((ext || "").toLowerCase()) {
      case "jpg":
      case "jpeg":
        return "image/jpeg";
      case "gif":
        return "image/gif";
      case "webp":
        return "image/webp";
      case "svg":
        return "image/svg+xml";
      case "bmp":
        return "image/bmp";
      case "png":
      default:
        return "image/png";
    }
  }

  // 返回可渲染的图片 src：本地附件若已缓存则返回 data URL，否则原样返回
  function resolveImage(src: string): string {
    const key = normSrc(src);
    return imageCache.value[key] ?? src;
  }

  // 预加载某张本地图片到缓存
  async function preloadImage(src: string) {
    const key = normSrc(src);
    if (!isLocalAsset(src) || imageCache.value[key]) return;
    try {
      const b64 = await api.readAttachment(key);
      if (!b64) return;
      const ext = key.split(".").pop() ?? "png";
      imageCache.value = {
        ...imageCache.value,
        [key]: `data:${mimeOf(ext)};base64,${b64}`,
      };
    } catch {
      // 读取失败保持原样，不打断渲染
    }
  }

  // 监听当前笔记内容，自动预加载其中所有本地图片引用
  watch(
    () => currentNote.value?.content ?? "",
    (c) => {
      if (!c) return;
      const refs = [
        ...c.matchAll(/!\[[^\]]*\]\(([^)\s]+)\)/g),
      ].map((m) => m[1]);
      refs.filter(isLocalAsset).forEach(preloadImage);
    },
    { immediate: true }
  );

  return {
    // state
    notebooks,
    notes,
    rules,
    currentNote,
    selectedNotebookId,
    searchQuery,
    classifySuggestion,
    // computed
    allNotes,
    currentNotebook,
    // actions
    loadAll,
    loadNotebooks,
    loadNotes,
    loadRules,
    selectNotebook,
    selectNote,
    createNotebook,
    createNote,
    saveNote,
    deleteCurrentNote,
    moveCurrentNote,
    checkClassification,
    acceptSuggestedMove,
    removeNotebook,
    removeNote,
    // 图片附件
    imageCache,
    resolveImage,
    preloadImage,
    cleanupOrphanAssets,
    purgeDeletedNotes,
    importTestItems,
  };
});

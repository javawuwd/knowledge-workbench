import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { Notebook, Note, ClassifyRule, ClassifyResult } from "../types";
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
  };
});

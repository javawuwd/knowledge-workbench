<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import type { Item } from "../../types";
import * as api from "../../api";
import { useKnowledgeStore } from "../../stores/knowledge";

const props = defineProps<{ item: Item | null }>();
const emit = defineEmits<{ close: []; saved: [] }>();

const store = useKnowledgeStore();

const name = ref(props.item?.name ?? "");
const category = ref(props.item?.category ?? "");
const location = ref(props.item?.location ?? "");
const note = ref(props.item?.note ?? "");
const photo = ref<string | null>(props.item?.photo ?? null);
const saving = ref(false);
const fileInput = ref<HTMLInputElement | null>(null);

const preview = computed(() => (photo.value ? store.resolveImage(photo.value) : ""));

async function handleFile(file: File) {
  try {
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(reader.result as string);
      reader.onerror = () => reject(reader.error);
      reader.readAsDataURL(file);
    });
    const base64 = dataUrl.split(",")[1] ?? "";
    const relPath = await api.saveAttachment(file.name || "photo.png", base64);
    photo.value = relPath;
    await store.preloadImage(relPath);
  } catch (e) {
    alert("照片保存失败：" + (e as Error)?.message);
  }
}

function onPickFile(e: Event) {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (file) handleFile(file);
}

function onDrop(e: DragEvent) {
  const file = e.dataTransfer?.files?.[0];
  if (file && file.type.startsWith("image/")) {
    e.preventDefault();
    handleFile(file);
  }
}

// 弹窗打开时支持直接 Ctrl+V 粘贴截图
function onPaste(e: ClipboardEvent) {
  const items = e.clipboardData?.items;
  if (!items) return;
  for (let i = 0; i < items.length; i++) {
    if (items[i].type.startsWith("image/")) {
      const file = items[i].getAsFile();
      if (file) {
        e.preventDefault();
        handleFile(file);
        return;
      }
    }
  }
}

async function save() {
  if (!name.value.trim()) {
    alert("请填写物品名称");
    return;
  }
  saving.value = true;
  try {
    const payload = {
      name: name.value.trim(),
      category: category.value.trim(),
      photo: photo.value,
      location: location.value.trim(),
      note: note.value,
    };
    if (props.item) await api.updateItem(props.item.id, payload);
    else await api.createItem(payload);
    emit("saved");
  } catch (e) {
    alert("保存失败：" + (e as Error)?.message);
  } finally {
    saving.value = false;
  }
}

onMounted(() => window.addEventListener("paste", onPaste));
onBeforeUnmount(() => window.removeEventListener("paste", onPaste));
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-container">
      <div class="modal-header">
        <h3>{{ item ? "编辑物品" : "新增物品" }}</h3>
        <button class="icon-btn" @click="emit('close')">✕</button>
      </div>

      <div class="modal-body">
        <div class="photo-row">
          <div
            class="photo-box"
            @click="fileInput?.click()"
            @dragover.prevent
            @drop="onDrop"
          >
            <img v-if="preview" :src="preview" alt="物品照片" />
            <div v-else class="photo-placeholder">
              <span class="photo-icon">📷</span>
              <span>点击选择 / 拖入 / Ctrl+V 粘贴</span>
            </div>
          </div>
          <button v-if="photo" class="text-btn" @click="photo = null">移除照片</button>
          <input
            ref="fileInput"
            type="file"
            accept="image/*"
            class="hidden-file"
            @change="onPickFile"
          />
        </div>

        <div class="form-group">
          <label>物品名称 *</label>
          <input v-model="name" type="text" placeholder="例如：索尼 A7M3 相机" />
        </div>

        <div class="form-row">
          <div class="form-group">
            <label>分类</label>
            <input v-model="category" type="text" placeholder="例如：数码 / 工具 / 书籍" />
          </div>
          <div class="form-group">
            <label>当前位置</label>
            <input v-model="location" type="text" placeholder="例如：书房防潮箱" />
          </div>
        </div>

        <div class="form-group">
          <label>备注</label>
          <textarea v-model="note" rows="3" placeholder="型号、配件、注意事项…"></textarea>
        </div>
      </div>

      <div class="modal-footer">
        <button class="primary-btn" :disabled="saving" @click="save">
          {{ saving ? "保存中…" : "💾 保存" }}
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
  width: 560px;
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

.photo-row {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.photo-box {
  height: 180px;
  border: 1px dashed var(--border);
  border-radius: 8px;
  background: var(--bg-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  overflow: hidden;
}

.photo-box:hover {
  border-color: var(--accent);
}

.photo-box img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}

.photo-placeholder {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  color: var(--text-secondary);
  font-size: 12px;
}

.photo-icon {
  font-size: 28px;
}

.text-btn {
  align-self: flex-start;
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  text-decoration: underline;
}

.hidden-file {
  display: none;
}

.form-row {
  display: flex;
  gap: 12px;
}

.form-row > .form-group {
  flex: 1;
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

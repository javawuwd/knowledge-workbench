<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from "vue";

interface ContextMenuItem {
  icon?: string;
  label: string;
  danger?: boolean;
}

const props = defineProps<{ x: number; y: number; items: ContextMenuItem[] }>();
const emit = defineEmits<{ select: [index: number]; close: [] }>();

const MENU_WIDTH = 176;
const ITEM_HEIGHT = 32;

const style = computed(() => {
  const height = props.items.length * ITEM_HEIGHT + 8;
  const left = Math.max(8, Math.min(props.x, window.innerWidth - MENU_WIDTH - 8));
  const top = Math.max(8, Math.min(props.y, window.innerHeight - height - 8));
  return {
    left: `${left}px`,
    top: `${top}px`,
    width: `${MENU_WIDTH}px`,
  };
});

function close() {
  emit("close");
}

function onDocMouseDown(e: MouseEvent) {
  const el = e.target as HTMLElement | null;
  if (el?.closest(".context-menu")) return;
  close();
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") close();
}

onMounted(() => {
  document.addEventListener("mousedown", onDocMouseDown);
  window.addEventListener("keydown", onKeydown);
  window.addEventListener("blur", close);
});

onBeforeUnmount(() => {
  document.removeEventListener("mousedown", onDocMouseDown);
  window.removeEventListener("keydown", onKeydown);
  window.removeEventListener("blur", close);
});
</script>

<template>
  <ul class="context-menu" :style="style" @contextmenu.prevent>
    <li
      v-for="(item, index) in items"
      :key="item.label"
      class="menu-item"
      :class="{ danger: item.danger }"
      @click="emit('select', index)"
    >
      <span class="menu-icon">{{ item.icon }}</span>
      <span class="menu-label">{{ item.label }}</span>
    </li>
  </ul>
</template>

<style scoped>
.context-menu {
  position: fixed;
  z-index: 1200;
  list-style: none;
  margin: 0;
  padding: 4px;
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: 8px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.18);
}

.menu-item {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 32px;
  padding: 0 10px;
  border-radius: 5px;
  font-size: 13px;
  color: var(--text-primary);
  cursor: pointer;
  white-space: nowrap;
}

.menu-item:hover {
  background: var(--bg-tertiary);
}

.menu-item.danger {
  color: #d9534f;
}

.menu-item.danger:hover {
  background: rgba(217, 83, 79, 0.12);
}

.menu-icon {
  width: 16px;
  text-align: center;
  font-size: 12px;
}
</style>

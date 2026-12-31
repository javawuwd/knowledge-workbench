<script setup lang="ts">
withDefaults(
  defineProps<{
    message: string;
    detail?: string;
    confirmText?: string;
    danger?: boolean;
  }>(),
  { confirmText: "确定", danger: false, detail: "" }
);

const emit = defineEmits<{ confirm: []; cancel: [] }>();
</script>

<template>
  <div class="confirm-overlay" @click.self="emit('cancel')">
    <div class="confirm-box">
      <p class="confirm-message">{{ message }}</p>
      <p v-if="detail" class="confirm-detail">{{ detail }}</p>
      <div class="confirm-actions">
        <button class="btn-cancel" @click="emit('cancel')">取消</button>
        <button class="btn-ok" :class="{ danger }" @click="emit('confirm')">
          {{ confirmText }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.confirm-overlay {
  position: fixed;
  inset: 0;
  z-index: 1100;
  background: rgba(0, 0, 0, 0.35);
  display: flex;
  align-items: center;
  justify-content: center;
  backdrop-filter: blur(2px);
}

.confirm-box {
  width: 340px;
  padding: 20px;
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: 10px;
  box-shadow: 0 20px 50px rgba(0, 0, 0, 0.2);
}

.confirm-message {
  margin: 0;
  font-size: 14px;
  color: var(--text-primary);
  line-height: 1.5;
}

.confirm-detail {
  margin: 8px 0 0;
  font-size: 12px;
  color: var(--text-secondary);
}

.confirm-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 18px;
}

.btn-cancel,
.btn-ok {
  padding: 7px 16px;
  border-radius: 6px;
  font-size: 13px;
  cursor: pointer;
  border: 1px solid var(--border);
  background: var(--bg-tertiary);
  color: var(--text-primary);
}

.btn-cancel:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.btn-ok {
  border-color: var(--accent);
  background: var(--accent);
  color: #fff;
}

.btn-ok.danger {
  border-color: #d9534f;
  background: #d9534f;
}

.btn-ok:hover {
  opacity: 0.9;
}
</style>

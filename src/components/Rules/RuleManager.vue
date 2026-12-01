<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useKnowledgeStore } from "../../stores/knowledge";
import * as api from "../../api";
import type {
  ClassifyRule,
  ConditionItem,
  RuleConditions,
  RuleTarget,
  RulePayload,
} from "../../types";

const emit = defineEmits<{ (e: "close"): void }>();
const store = useKnowledgeStore();

const editingRule = ref<ClassifyRule | null>(null);
const showEditor = ref(false);

// 编辑中的表单
const form = ref({
  name: "",
  priority: 0,
  enabled: true,
  conditions: { logic: "OR" as "AND" | "OR", items: [] as ConditionItem[] },
  target: {
    notebook_id: null as string | null,
    notebook_name: null as string | null,
    action: "suggest",
    tag_names: null as string[] | null,
  } as RuleTarget,
});

const fieldOptions = [
  { label: "标题", value: "title" },
  { label: "正文", value: "content" },
  { label: "标签", value: "tag" },
  { label: "文件名", value: "filename" },
];

const operatorOptions = [
  { label: "包含 (contains)", value: "contains" },
  { label: "正则匹配 (regex)", value: "regex" },
  { label: "精确等于 (equals)", value: "equals" },
];

const actionOptions = [
  { label: "自动移动 (高置信度)", value: "auto_move" },
  { label: "建议移动 (保守)", value: "suggest" },
  { label: "只加标签", value: "auto_tag" },
];

onMounted(async () => {
  await store.loadRules();
  await store.loadNotebooks();
});

function openNewRule() {
  editingRule.value = null;
  form.value = {
    name: "",
    priority: 0,
    enabled: true,
    conditions: { logic: "OR", items: [{ field: "title", operator: "contains", values: [""] }] },
    target: {
      notebook_id: null,
      notebook_name: null,
      action: "suggest",
      tag_names: null,
    },
  };
  showEditor.value = true;
}

function openEditRule(rule: ClassifyRule) {
  editingRule.value = rule;
  form.value = JSON.parse(JSON.stringify({
    name: rule.name,
    priority: rule.priority,
    enabled: rule.enabled,
    conditions: rule.conditions,
    target: rule.target,
  }));
  showEditor.value = true;
}

async function saveRule() {
  if (!form.value.name.trim()) {
    alert("请输入规则名称");
    return;
  }

  // 清理空条件
  form.value.conditions.items = form.value.conditions.items.filter(
    (c) => c.values.some((v) => v.trim())
  );

  if (form.value.conditions.items.length === 0) {
    alert("请至少添加一个条件");
    return;
  }

  if (!form.value.target.notebook_id && form.value.target.action !== "auto_tag") {
    alert("请选择目标笔记本");
    return;
  }

  const payload: RulePayload = {
    name: form.value.name.trim(),
    priority: form.value.priority,
    enabled: form.value.enabled,
    conditions: form.value.conditions,
    target: {
      ...form.value.target,
      tag_names: form.value.target.tag_names?.filter((t) => t.trim()) ?? null,
    },
  };

  try {
    if (editingRule.value) {
      await api.updateRule(editingRule.value.id, payload);
    } else {
      await api.createRule(payload);
    }
    await store.loadRules();
    showEditor.value = false;
  } catch (e: any) {
    alert("保存失败: " + e);
  }
}

async function handleDelete(rule: ClassifyRule) {
  if (!confirm(`确定删除规则「${rule.name}」吗？`)) return;
  await api.deleteRule(rule.id);
  await store.loadRules();
}

function addCondition() {
  form.value.conditions.items.push({
    field: "title",
    operator: "contains",
    values: [""],
  });
}

function removeCondition(index: number) {
  form.value.conditions.items.splice(index, 1);
}

function addValue(index: number) {
  form.value.conditions.items[index].values.push("");
}

function removeValue(condIndex: number, valIndex: number) {
  const values = form.value.conditions.items[condIndex].values;
  if (values.length > 1) {
    values.splice(valIndex, 1);
  }
}

function updateTargetNotebook(e: Event) {
  const val = (e.target as HTMLSelectElement).value;
  const nb = store.notebooks.find((n) => n.id === val);
  form.value.target.notebook_id = val || null;
  form.value.target.notebook_name = nb?.name ?? null;
}

// 规则预览：一条笔记会匹配什么规则？
const previewNote = ref({ title: "", content: "", tags: "" });
const previewMatches = computed(() => {
  const title = previewNote.value.title.toLowerCase();
  const content = previewNote.value.content.toLowerCase();
  const tags = previewNote.value.tags.toLowerCase().split(",").map((s) => s.trim()).filter(Boolean);

  return store.rules
    .filter((r) => r.enabled)
    .map((rule) => {
      const items = rule.conditions.items;
      const results = items.map((item) => {
        const fieldVal = {
          title,
          content,
          tag: tags.join(" "),
          filename: title,
        }[item.field] ?? "";

        for (const v of item.values) {
          if (!v.trim()) continue;
          const vLower = v.toLowerCase();
          if (item.operator === "contains" && fieldVal.includes(vLower)) return true;
          if (item.operator === "equals" && fieldVal === vLower) return true;
          if (item.operator === "regex") {
            try {
              if (new RegExp(v).test(fieldVal)) return true;
            } catch {}
          }
        }
        return false;
      });

      const hit =
        rule.conditions.logic === "AND"
          ? results.every(Boolean)
          : results.some(Boolean);

      return { rule, hit };
    })
    .filter((r) => r.hit);
});
</script>

<template>
  <div class="modal-overlay" @click.self="emit('close')">
    <div class="modal-container">
      <header class="modal-header">
        <h2>⚙️ 分类规则管理</h2>
        <button class="close-btn" @click="emit('close')">✕</button>
      </header>

      <div class="modal-body">
        <!-- 规则列表 -->
        <div v-if="!showEditor" class="rules-view">
          <div class="rules-toolbar">
            <span class="count">共 {{ store.rules.length }} 条，{{ store.rules.filter(r => r.enabled).length }} 条启用</span>
            <button class="primary-btn" @click="openNewRule">+ 新建规则</button>
          </div>

          <div v-if="store.rules.length === 0" class="empty">
            <p>还没有任何规则</p>
            <p class="hint">点击「新建规则」开始配置自动分类</p>
          </div>

          <div v-for="rule in store.rules" :key="rule.id" class="rule-card">
            <div class="rule-header">
              <label class="switch">
                <input
                  type="checkbox"
                  :checked="rule.enabled"
                  @change="store.loadRules"
                />
                <span class="slider"></span>
              </label>
              <span class="rule-name">{{ rule.name }}</span>
              <span class="priority-badge">优先级 {{ rule.priority }}</span>
              <span class="logic-badge">{{ rule.conditions.logic }}</span>
              <span class="action-badge">{{ rule.target.action }}</span>
            </div>
            <div class="rule-detail">
              <div class="conditions">
                <span class="label">条件：</span>
                <span v-for="(c, i) in rule.conditions.items" :key="i" class="cond">
                  [{{ c.field }} {{ c.operator }} "{{ c.values.join(' | ') }}"]
                </span>
              </div>
              <div class="target">
                <span class="label">目标：</span>
                <template v-if="rule.target.action === 'auto_tag'">
                  加标签 {{ rule.target.tag_names?.join(', ') ?? '无' }}
                </template>
                <template v-else>
                  📁 {{ rule.target.notebook_name ?? '未设置' }}
                </template>
              </div>
            </div>
            <div class="rule-actions">
              <button @click="openEditRule(rule)">✏️ 编辑</button>
              <button class="danger" @click="handleDelete(rule)">🗑️ 删除</button>
            </div>
          </div>

          <!-- 规则预览区 -->
          <div class="preview-section">
            <h3>🔍 规则预览测试</h3>
            <p class="hint">输入笔记内容，测试当前哪些规则会命中</p>
            <div class="preview-inputs">
              <input v-model="previewNote.title" type="text" placeholder="笔记标题" />
              <input v-model="previewNote.content" type="text" placeholder="笔记内容（关键词）" />
              <input v-model="previewNote.tags" type="text" placeholder="标签（逗号分隔）" />
            </div>
            <div class="preview-result">
              <div v-if="previewMatches.length === 0 && (previewNote.title || previewNote.content)" class="no-match">
                没有规则命中
              </div>
              <div v-for="m in previewMatches" :key="m.rule.id" class="match">
                ✓ {{ m.rule.name }} → {{ m.rule.target.notebook_name ?? '(加标签)' }}
              </div>
            </div>
          </div>
        </div>

        <!-- 规则编辑器 -->
        <div v-else class="editor-view">
          <button class="back-btn" @click="showEditor = false">← 返回列表</button>

          <div class="form-group">
            <label>规则名称</label>
            <input v-model="form.name" type="text" placeholder="例如：Python 编程笔记" />
          </div>

          <div class="form-row">
            <div class="form-group half">
              <label>优先级（数字越大越优先）</label>
              <input v-model.number="form.priority" type="number" />
            </div>
            <div class="form-group half">
              <label>启用</label>
              <label class="switch">
                <input type="checkbox" v-model="form.enabled" />
                <span class="slider"></span>
              </label>
            </div>
          </div>

          <!-- 条件组 -->
          <div class="form-group">
            <label>匹配条件</label>
            <div class="logic-select">
              多条件关系：
              <label><input type="radio" v-model="form.conditions.logic" value="OR" /> OR (任一命中)</label>
              <label><input type="radio" v-model="form.conditions.logic" value="AND" /> AND (全部命中)</label>
            </div>

            <div class="conditions-list">
              <div v-for="(cond, cIdx) in form.conditions.items" :key="cIdx" class="condition-row">
                <select v-model="cond.field">
                  <option v-for="opt in fieldOptions" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
                </select>
                <select v-model="cond.operator">
                  <option v-for="opt in operatorOptions" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
                </select>
                <div class="values-group">
                  <div v-for="(_, vIdx) in cond.values" :key="vIdx" class="value-input">
                    <input v-model="cond.values[vIdx]" type="text" :placeholder="cond.operator === 'regex' ? '正则表达式' : '关键词'" />
                    <button v-if="cond.values.length > 1" class="icon-btn" @click="removeValue(cIdx, vIdx)">✕</button>
                  </div>
                  <button class="icon-btn add" @click="addValue(cIdx)">+</button>
                </div>
                <button v-if="form.conditions.items.length > 1" class="icon-btn remove" @click="removeCondition(cIdx)">🗑️</button>
              </div>
            </div>
            <button class="mini-add-btn" @click="addCondition">+ 添加条件</button>
          </div>

          <!-- 目标设置 -->
          <div class="form-group">
            <label>匹配后的动作</label>
            <select v-model="form.target.action">
              <option v-for="opt in actionOptions" :key="opt.value" :value="opt.value">{{ opt.label }}</option>
            </select>
          </div>

          <div class="form-group" v-if="form.target.action !== 'auto_tag'">
            <label>目标笔记本</label>
            <select :value="form.target.notebook_id ?? ''" @change="updateTargetNotebook">
              <option value="">请选择...</option>
              <option v-for="nb in store.notebooks" :key="nb.id" :value="nb.id">
                {{ nb.name }}
              </option>
            </select>
          </div>

          <div class="form-group" v-if="form.target.action === 'auto_tag'">
            <label>添加的标签（逗号分隔）</label>
            <input
              v-model="form.target.tag_names"
              type="text"
              placeholder="例如：工作, 重要"
              @input="form.target.tag_names = ($event.target as HTMLInputElement).value.split(',')"
            />
          </div>

          <div class="editor-actions">
            <button class="primary-btn" @click="saveRule">💾 保存规则</button>
            <button class="secondary-btn" @click="showEditor = false">取消</button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.6);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  backdrop-filter: blur(4px);
}

.modal-container {
  width: 800px;
  max-height: 85vh;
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
  padding: 16px 24px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-tertiary);
}

.modal-header h2 {
  font-size: 18px;
  font-weight: 600;
}

.close-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 20px;
  cursor: pointer;
  padding: 4px 8px;
  border-radius: 4px;
}

.close-btn:hover {
  background: var(--bg-primary);
  color: var(--text-primary);
}

.modal-body {
  flex: 1;
  overflow-y: auto;
  padding: 24px;
}

/* ===== 规则列表 ===== */
.rules-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}

.count {
  font-size: 12px;
  color: var(--text-secondary);
}

.empty {
  text-align: center;
  padding: 48px;
  color: var(--text-secondary);
}

.empty .hint {
  font-size: 13px;
  margin-top: 8px;
}

.rule-card {
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 16px;
  margin-bottom: 12px;
}

.rule-header {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
  flex-wrap: wrap;
}

.rule-name {
  font-weight: 600;
  font-size: 14px;
}

.priority-badge,
.logic-badge,
.action-badge {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 10px;
  background: var(--bg-tertiary);
  color: var(--text-secondary);
}

.logic-badge {
  background: rgba(74, 222, 128, 0.15);
  color: var(--success);
}

.action-badge {
  background: rgba(233, 69, 96, 0.15);
  color: var(--accent);
}

.rule-detail {
  font-size: 12px;
  color: var(--text-secondary);
  margin-bottom: 8px;
}

.rule-detail .label {
  color: var(--text-primary);
  font-weight: 500;
}

.conditions {
  margin-bottom: 4px;
}

.cond {
  display: inline-block;
  background: var(--bg-tertiary);
  padding: 2px 6px;
  border-radius: 4px;
  margin: 2px 4px 2px 0;
  font-family: monospace;
}

.rule-actions {
  display: flex;
  gap: 8px;
}

.rule-actions button {
  background: transparent;
  border: 1px solid var(--border);
  color: var(--text-secondary);
  padding: 4px 12px;
  border-radius: 4px;
  font-size: 12px;
  cursor: pointer;
}

.rule-actions button:hover {
  background: var(--bg-tertiary);
  color: var(--text-primary);
}

.rule-actions .danger:hover {
  background: rgba(233, 69, 96, 0.2);
}

/* Switch 开关 */
.switch {
  position: relative;
  display: inline-block;
  width: 36px;
  height: 20px;
}

.switch input {
  opacity: 0;
  width: 0;
  height: 0;
}

.slider {
  position: absolute;
  cursor: pointer;
  inset: 0;
  background: var(--bg-tertiary);
  transition: 0.3s;
  border-radius: 20px;
}

.slider::before {
  content: "";
  position: absolute;
  height: 14px;
  width: 14px;
  left: 3px;
  bottom: 3px;
  background: white;
  transition: 0.3s;
  border-radius: 50%;
}

.switch input:checked + .slider {
  background: var(--accent);
}

.switch input:checked + .slider::before {
  transform: translateX(16px);
}

/* 预览区 */
.preview-section {
  margin-top: 24px;
  padding: 16px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 8px;
}

.preview-section h3 {
  font-size: 14px;
  margin-bottom: 4px;
}

.preview-section .hint {
  font-size: 12px;
  color: var(--text-secondary);
  margin-bottom: 12px;
}

.preview-inputs {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
}

.preview-inputs input {
  flex: 1;
  padding: 6px 10px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  font-size: 13px;
}

.preview-result {
  min-height: 30px;
}

.no-match {
  color: var(--text-secondary);
  font-size: 12px;
}

.match {
  color: var(--success);
  font-size: 13px;
  margin: 4px 0;
}

/* ===== 规则编辑器 ===== */
.editor-view .back-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 13px;
  cursor: pointer;
  margin-bottom: 16px;
}

.editor-view .back-btn:hover {
  color: var(--accent);
}

.form-group {
  margin-bottom: 16px;
}

.form-group label {
  display: block;
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 6px;
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.form-group input[type="text"],
.form-group input[type="number"],
.form-group select {
  width: 100%;
  padding: 8px 12px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-primary);
  font-size: 14px;
  outline: none;
}

.form-group input:focus,
.form-group select:focus {
  border-color: var(--accent);
}

.form-row {
  display: flex;
  gap: 16px;
}

.form-group.half {
  flex: 1;
}

.form-group.half .switch {
  margin-top: 4px;
}

.logic-select {
  display: flex;
  gap: 16px;
  padding: 8px 12px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 6px;
  margin-bottom: 10px;
  font-size: 13px;
}

.logic-select label {
  font-weight: 400;
  text-transform: none;
  letter-spacing: 0;
  display: flex;
  align-items: center;
  gap: 4px;
  margin-bottom: 0;
  color: var(--text-primary);
}

.conditions-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.condition-row {
  display: flex;
  gap: 8px;
  align-items: flex-start;
  padding: 10px;
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: 6px;
}

.condition-row > select {
  padding: 6px 8px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  font-size: 13px;
  min-width: 120px;
}

.values-group {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.value-input {
  display: flex;
  gap: 4px;
}

.value-input input {
  flex: 1;
  padding: 6px 8px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  font-size: 13px;
}

.icon-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  cursor: pointer;
  padding: 4px;
  font-size: 14px;
}

.icon-btn:hover {
  color: var(--accent);
}

.icon-btn.add {
  color: var(--success);
  font-size: 16px;
}

.icon-btn.remove {
  color: var(--text-secondary);
}

.mini-add-btn {
  margin-top: 8px;
  background: transparent;
  border: 1px dashed var(--border);
  color: var(--text-secondary);
  padding: 6px 12px;
  border-radius: 6px;
  cursor: pointer;
  width: 100%;
  font-size: 13px;
}

.mini-add-btn:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.editor-actions {
  display: flex;
  gap: 12px;
  justify-content: flex-end;
  margin-top: 24px;
  padding-top: 16px;
  border-top: 1px solid var(--border);
}

.primary-btn {
  padding: 10px 20px;
  background: var(--accent);
  color: white;
  border: none;
  border-radius: 6px;
  font-size: 14px;
  cursor: pointer;
  font-weight: 500;
}

.primary-btn:hover {
  background: var(--accent-hover);
}

.secondary-btn {
  padding: 10px 20px;
  background: transparent;
  border: 1px solid var(--border);
  color: var(--text-primary);
  border-radius: 6px;
  font-size: 14px;
  cursor: pointer;
}

.secondary-btn:hover {
  background: var(--bg-tertiary);
}
</style>

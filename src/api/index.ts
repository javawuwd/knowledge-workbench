import { invoke } from "@tauri-apps/api/core";
import type {
  Notebook,
  Note,
  ClassifyRule,
  ClassifyResult,
  CreateNotePayload,
  UpdateNotePayload,
  RulePayload,
  Item,
  ItemLog,
  ItemPayload,
  ItemLogPayload,
  Task,
  Subtask,
  TaskPayload,
} from "../types";

// ============================================================
// 演示模式：在浏览器中直接打开（非 Tauri 环境）时使用的内存数据
// 打包后的桌面应用始终走真实 IPC，不会进入这里
// ============================================================
const IS_TAURI =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in (window as any);

const now = () => Math.floor(Date.now() / 1000);

const demoNotebooks: Notebook[] = [
  { id: "nb-1", name: "编程笔记", created_at: now(), updated_at: now() },
  { id: "nb-2", name: "工作", created_at: now(), updated_at: now() },
  { id: "nb-3", name: "读书笔记", created_at: now(), updated_at: now() },
];

const demoNotes: Note[] = [
  {
    id: "note-1",
    notebook_id: "nb-1",
    title: "Python asyncio 事件循环",
    file_name: "Python asyncio 事件循环.md",
    content:
      "# asyncio 事件循环\n\n`asyncio` 是 Python 标准库中的异步 IO 框架。\n\n## 核心概念\n\n- **协程**：`async def` 定义的函数\n- **任务**：`asyncio.create_task()` 包装协程\n- **事件循环**：调度所有协程与回调\n\n```python\nimport asyncio\n\nasync def main():\n    await asyncio.sleep(1)\n    print(\"done\")\n\nasyncio.run(main())\n```\n\n> 注意：不要在协程里调用阻塞函数，会卡住整个事件循环。",
    created_at: now() - 86400,
    updated_at: now() - 3600,
    tags: ["Python", "异步"],
  },
  {
    id: "note-2",
    notebook_id: "nb-2",
    title: "会议纪要 2026-11-28 产品评审",
    file_name: "会议纪要 2026-11-28 产品评审.md",
    content:
      "# 产品评审会议\n\n**参会人员**：张三、李四、王五\n\n## 结论\n\n1. 首页改版方案通过\n2. 下周三前输出交互稿\n3. 移动端适配优先级提升\n\n## 待办\n\n- [ ] 交互稿（张三）\n- [ ] 技术方案评审（李四）",
    created_at: now() - 259200,
    updated_at: now() - 7200,
    tags: ["会议"],
  },
  {
    id: "note-3",
    notebook_id: "nb-3",
    title: "《深度工作》读书笔记",
    file_name: "深度工作.md",
    content:
      "# 《深度工作》\n\n作者：卡尔·纽波特\n\n## 核心观点\n\n深度工作是指在无干扰状态下专注进行职业活动的能力，这种能力可以创造新价值、提升技能且难以复制。\n\n## 四条准则\n\n1. 工作要深入\n2. 拥抱无聊\n3. 远离社交媒体\n4. 摒弃浮浅\n\n> 你的注意力在哪里，你的人生就在哪里。",
    created_at: now() - 604800,
    updated_at: now() - 86400,
    tags: ["读书", "效率"],
  },
  {
    id: "note-4",
    notebook_id: "nb-2",
    title: "客户退货物流处理流程",
    file_name: "客户退货物流处理流程.md",
    content:
      "# 退货处理流程\n\n1. 客户提交退货申请\n2. 客服核对订单与物流单号\n3. 仓库收到退货后质检\n4. 财务 3 个工作日内退款\n\n退货物流异常时联系承运商。",
    created_at: now() - 172800,
    updated_at: now() - 10800,
    tags: ["流程"],
  },
];

const demoRules: ClassifyRule[] = [
  {
    id: "rule-1",
    name: "Python 技术笔记",
    priority: 100,
    enabled: true,
    conditions: {
      logic: "OR",
      items: [
        { field: "title", operator: "contains", values: ["Python", "asyncio"] },
        { field: "tag", operator: "contains", values: ["Python"] },
      ],
    },
    target: {
      notebook_id: "nb-1",
      notebook_name: "编程笔记",
      action: "auto_move",
      tag_names: null,
    },
    created_at: now(),
    updated_at: now(),
  },
  {
    id: "rule-2",
    name: "会议纪要自动归档",
    priority: 80,
    enabled: true,
    conditions: {
      logic: "AND",
      items: [
        { field: "title", operator: "regex", values: ["^会议纪要.*\\d{4}-\\d{2}-\\d{2}"] },
        { field: "content", operator: "contains", values: ["参会人员"] },
      ],
    },
    target: {
      notebook_id: "nb-2",
      notebook_name: "工作",
      action: "suggest",
      tag_names: ["会议"],
    },
    created_at: now(),
    updated_at: now(),
  },
  {
    id: "rule-3",
    name: "读书笔记打标签",
    priority: 50,
    enabled: true,
    conditions: {
      logic: "OR",
      items: [{ field: "content", operator: "contains", values: ["读书笔记", "作者："] }],
    },
    target: {
      notebook_id: "nb-3",
      notebook_name: "读书笔记",
      action: "auto_tag",
      tag_names: ["读书"],
    },
    created_at: now(),
    updated_at: now(),
  },
];

let noteSeq = demoNotes.length;

// 演示模式下的图片附件（内存存储，刷新即失）
const demoAttachments = new Map<string, string>();

function demoClassify(noteId: string): ClassifyResult | null {
  const note = demoNotes.find((n) => n.id === noteId);
  if (!note) return null;

  let best: { rule: ClassifyRule; hit: number } | null = null;

  for (const rule of demoRules.filter((r) => r.enabled)) {
    const results = rule.conditions.items.map((item) => {
      const fieldVal = (
        item.field === "title"
          ? note.title
          : item.field === "content"
            ? note.content
            : item.field === "tag"
              ? note.tags.join(" ")
              : note.file_name
      ).toLowerCase();

      return item.values.some((v) => {
        if (!v) return false;
        if (item.operator === "contains") return fieldVal.includes(v.toLowerCase());
        if (item.operator === "equals") return fieldVal === v.toLowerCase();
        if (item.operator === "regex") {
          try {
            return new RegExp(v).test(fieldVal) || new RegExp(v).test(note.title);
          } catch {
            return false;
          }
        }
        return false;
      });
    });

    const hit =
      rule.conditions.logic === "AND" ? results.every(Boolean) : results.some(Boolean);
    if (hit && (!best || rule.priority > best.rule.priority)) {
      best = { rule, hit: results.filter(Boolean).length };
    }
  }

  if (!best) return null;
  const rule = best.rule;
  const total = rule.conditions.items.length;
  const confidence = Math.min(1, (best.hit / total) * 0.6 + 0.35);
  const action =
    rule.target.action === "auto_move" && confidence < 0.7 ? "suggest" : rule.target.action;

  return {
    rule_id: rule.id,
    rule_name: rule.name,
    target_notebook_id: rule.target.notebook_id,
    target_notebook_name: rule.target.notebook_name,
    action,
    confidence,
    added_tags: rule.target.tag_names ?? [],
    matched_conditions: rule.conditions.items.map(
      (i) => `${i.field} ${i.operator} ${i.values.join("|")}`
    ),
  };
}

// 演示模式下的物品数据
const DAY = 86400;
const demoItems: Item[] = [
  {
    id: "item-1",
    name: "索尼 A7M3 相机",
    category: "数码",
    photo: null,
    location: "书房防潮箱",
    note: "含 24-70 镜头",
    created_at: now() - DAY * 120,
    updated_at: now() - DAY * 20,
    status: "borrowed",
    borrower: "李四",
    borrowed_at: now() - DAY * 20,
    last_action_at: now() - DAY * 20,
  },
  {
    id: "item-2",
    name: "博世电动螺丝刀",
    category: "工具",
    photo: null,
    location: "工具柜第二层",
    note: "",
    created_at: now() - DAY * 200,
    updated_at: now() - DAY * 10,
    status: "in_stock",
    borrower: null,
    borrowed_at: null,
    last_action_at: now() - DAY * 10,
  },
  {
    id: "item-3",
    name: "戴尔 U2419H 显示器",
    category: "数码",
    photo: null,
    location: "已送出",
    note: "送给了表弟",
    created_at: now() - DAY * 400,
    updated_at: now() - DAY * 60,
    status: "gifted",
    borrower: null,
    borrowed_at: null,
    last_action_at: now() - DAY * 60,
  },
];

const demoItemLogs: ItemLog[] = [
  {
    id: "log-1",
    item_id: "item-1",
    action: "borrow",
    person: "李四",
    location: "",
    note: "周末拍婚礼",
    at: now() - DAY * 20,
  },
  {
    id: "log-2",
    item_id: "item-1",
    action: "move",
    person: "",
    location: "书房防潮箱",
    note: "从客厅柜子挪过来",
    at: now() - DAY * 60,
  },
  {
    id: "log-3",
    item_id: "item-2",
    action: "move",
    person: "",
    location: "工具柜第二层",
    note: "",
    at: now() - DAY * 10,
  },
  {
    id: "log-4",
    item_id: "item-3",
    action: "gift",
    person: "表弟",
    location: "",
    note: "旧显示器淘汰",
    at: now() - DAY * 60,
  },
];

// 演示模式下按流水推导状态，与后端逻辑保持一致
function demoItemState(itemId: string, fallbackAt: number) {
  const latest = demoItemLogs
    .filter(
      (l) =>
        l.item_id === itemId &&
        (l.action === "borrow" || l.action === "return" || l.action === "gift")
    )
    .sort((a, b) => b.at - a.at)[0];

  if (!latest) {
    return {
      status: "in_stock" as const,
      borrower: null,
      borrowed_at: null,
      last_action_at: fallbackAt,
    };
  }
  const borrowed = latest.action === "borrow";
  return {
    status: (latest.action === "borrow"
      ? "borrowed"
      : latest.action === "gift"
        ? "gifted"
        : "in_stock") as Item["status"],
    borrower: borrowed && latest.person ? latest.person : null,
    borrowed_at: borrowed ? latest.at : null,
    last_action_at: latest.at,
  };
}

function withState(item: Item): Item {
  return { ...item, ...demoItemState(item.id, item.updated_at) };
}

// 演示模式下的任务数据
const demoTasks: Task[] = [
  {
    id: "task-1",
    title: "整理 Q4 硬件测试报告",
    note: "汇总三块板子的温升与 DDR 压测数据",
    priority: 2,
    due_at: now() - DAY * 3,
    done: false,
    done_at: null,
    tags: ["工作", "报告"],
    created_at: now() - DAY * 10,
    updated_at: now() - DAY * 3,
    subtasks: [
      { id: "st-1", task_id: "task-1", title: "导出温升曲线", done: true, sort_order: 0 },
      { id: "st-2", task_id: "task-1", title: "补充 DDR 压测结论", done: true, sort_order: 1 },
      { id: "st-3", task_id: "task-1", title: "发给项目经理评审", done: false, sort_order: 2 },
    ],
  },
  {
    id: "task-2",
    title: "买防潮箱除湿卡",
    note: "",
    priority: 1,
    due_at: now(),
    done: false,
    done_at: null,
    tags: ["生活"],
    created_at: now() - DAY * 2,
    updated_at: now() - DAY * 2,
    subtasks: [
      { id: "st-4", task_id: "task-2", title: "对比两家店铺价格", done: false, sort_order: 0 },
    ],
  },
  {
    id: "task-3",
    title: "学习 Rust 所有权与借用",
    note: "配合官方 Book 第 4 章",
    priority: 0,
    due_at: null,
    done: false,
    done_at: null,
    tags: ["学习", "Rust"],
    created_at: now() - DAY * 6,
    updated_at: now() - DAY,
    subtasks: [
      { id: "st-5", task_id: "task-3", title: "读完第 4 章", done: true, sort_order: 0 },
      { id: "st-6", task_id: "task-3", title: "写 3 段示例代码", done: false, sort_order: 1 },
    ],
  },
  {
    id: "task-4",
    title: "预约年度体检",
    note: "",
    priority: 1,
    due_at: now() - DAY * 5,
    done: true,
    done_at: now() - DAY * 4,
    tags: ["生活", "健康"],
    created_at: now() - DAY * 12,
    updated_at: now() - DAY * 4,
    subtasks: [],
  },
];

function demoFindTask(id: string) {
  return demoTasks.find((t) => t.id === id);
}

// ============================================================
// 统一导出
// ============================================================

// ========== 笔记本 ==========
export const getNotebooks = () =>
  IS_TAURI ? invoke<Notebook[]>("get_notebooks") : Promise.resolve([...demoNotebooks]);

export const createNotebook = (name: string) => {
  if (IS_TAURI) return invoke<Notebook>("create_notebook", { name });
  const nb: Notebook = { id: `nb-${Date.now()}`, name, created_at: now(), updated_at: now() };
  demoNotebooks.push(nb);
  return Promise.resolve(nb);
};

export const deleteNotebook = (id: string) => {
  if (IS_TAURI) return invoke<void>("delete_notebook", { id });
  const i = demoNotebooks.findIndex((n) => n.id === id);
  if (i >= 0) demoNotebooks.splice(i, 1);
  return Promise.resolve();
};

// ========== 笔记 ==========
export const getNotes = (notebookId?: string) => {
  if (IS_TAURI) return invoke<Note[]>("get_notes", { notebookId: notebookId ?? null });
  return Promise.resolve(
    demoNotes.filter((n) => (notebookId ? n.notebook_id === notebookId : true))
  );
};

export const getNote = (id: string) => {
  if (IS_TAURI) return invoke<Note | null>("get_note", { id });
  return Promise.resolve(demoNotes.find((n) => n.id === id) ?? null);
};

export const createNote = (payload: CreateNotePayload) => {
  if (IS_TAURI) return invoke<Note>("create_note", { payload });
  const note: Note = {
    id: `note-${++noteSeq}`,
    notebook_id: payload.notebook_id,
    title: payload.title,
    file_name: `${payload.title}.md`,
    content: payload.content ?? "",
    created_at: now(),
    updated_at: now(),
    tags: [],
  };
  demoNotes.unshift(note);
  return Promise.resolve(note);
};

export const updateNote = (payload: UpdateNotePayload) => {
  if (IS_TAURI) return invoke<void>("update_note", { payload });
  const note = demoNotes.find((n) => n.id === payload.id);
  if (note) {
    note.title = payload.title;
    note.content = payload.content;
    note.updated_at = now();
  }
  return Promise.resolve();
};

export const deleteNote = (id: string) => {
  if (IS_TAURI) return invoke<void>("delete_note", { id });
  const i = demoNotes.findIndex((n) => n.id === id);
  if (i >= 0) demoNotes.splice(i, 1);
  return Promise.resolve();
};

// 彻底清理已软删除的笔记（演示模式里删除即移除，无可清理数据）
export const purgeDeletedNotes = () => {
  if (IS_TAURI) return invoke<number>("purge_deleted_notes");
  return Promise.resolve(0);
};

export const moveNote = (id: string, newNotebookId: string) => {
  if (IS_TAURI) return invoke<void>("move_note", { id, newNotebookId });
  const note = demoNotes.find((n) => n.id === id);
  if (note) note.notebook_id = newNotebookId;
  return Promise.resolve();
};

export const searchNotes = (query: string) => {
  if (IS_TAURI) return invoke<Note[]>("search_notes", { query });
  const q = query.toLowerCase();
  return Promise.resolve(
    demoNotes.filter(
      (n) =>
        n.title.toLowerCase().includes(q) || n.content.toLowerCase().includes(q)
    )
  );
};

// ========== 标签 ==========
export const getTags = () => {
  if (IS_TAURI) return invoke<any[]>("get_tags");
  return Promise.resolve([]);
};

export const addTagToNote = (noteId: string, tagName: string) => {
  if (IS_TAURI) return invoke<void>("add_tag_to_note", { noteId, tagName });
  const note = demoNotes.find((n) => n.id === noteId);
  if (note && !note.tags.includes(tagName)) note.tags.push(tagName);
  return Promise.resolve();
};

export const removeTagFromNote = (noteId: string, tagName: string) => {
  if (IS_TAURI) return invoke<void>("remove_tag_from_note", { noteId, tagName });
  const note = demoNotes.find((n) => n.id === noteId);
  if (note) note.tags = note.tags.filter((t) => t !== tagName);
  return Promise.resolve();
};

// ========== 分类规则 ==========
export const getRules = () => {
  if (IS_TAURI) return invoke<ClassifyRule[]>("get_rules");
  return Promise.resolve([...demoRules]);
};

export const createRule = (payload: RulePayload) => {
  if (IS_TAURI) return invoke<ClassifyRule>("create_rule", { payload });
  const rule: ClassifyRule = {
    id: `rule-${Date.now()}`,
    ...payload,
    created_at: now(),
    updated_at: now(),
  };
  demoRules.push(rule);
  return Promise.resolve(rule);
};

export const updateRule = (id: string, payload: RulePayload) => {
  if (IS_TAURI) return invoke<void>("update_rule", { id, payload });
  const rule = demoRules.find((r) => r.id === id);
  if (rule) Object.assign(rule, payload, { updated_at: now() });
  return Promise.resolve();
};

export const deleteRule = (id: string) => {
  if (IS_TAURI) return invoke<void>("delete_rule", { id });
  const i = demoRules.findIndex((r) => r.id === id);
  if (i >= 0) demoRules.splice(i, 1);
  return Promise.resolve();
};

export const classifyNote = (noteId: string) => {
  if (IS_TAURI) return invoke<ClassifyResult | null>("classify_note", { noteId });
  return Promise.resolve(demoClassify(noteId));
};

// ========== 物品流转 ==========
export const getItems = () => {
  if (IS_TAURI) return invoke<Item[]>("get_items");
  return Promise.resolve(demoItems.map(withState));
};

export const createItem = (payload: ItemPayload) => {
  if (IS_TAURI) return invoke<Item>("create_item", { payload });
  const ts = now();
  const item: Item = {
    id: `item-${Date.now()}`,
    name: payload.name,
    category: payload.category ?? "",
    photo: payload.photo ?? null,
    location: payload.location ?? "",
    note: payload.note ?? "",
    created_at: ts,
    updated_at: ts,
    status: "in_stock",
    borrower: null,
    borrowed_at: null,
    last_action_at: ts,
  };
  demoItems.unshift(item);
  return Promise.resolve(withState(item));
};

export const updateItem = (id: string, payload: ItemPayload) => {
  if (IS_TAURI) return invoke<void>("update_item", { id, payload });
  const item = demoItems.find((i) => i.id === id);
  if (item) {
    item.name = payload.name;
    item.category = payload.category ?? "";
    item.photo = payload.photo ?? null;
    item.location = payload.location ?? "";
    item.note = payload.note ?? "";
    item.updated_at = now();
  }
  return Promise.resolve();
};

export const deleteItem = (id: string) => {
  if (IS_TAURI) return invoke<void>("delete_item", { id });
  const i = demoItems.findIndex((it) => it.id === id);
  if (i >= 0) demoItems.splice(i, 1);
  for (let j = demoItemLogs.length - 1; j >= 0; j--) {
    if (demoItemLogs[j].item_id === id) demoItemLogs.splice(j, 1);
  }
  return Promise.resolve();
};

export const getItemLogs = (itemId: string) => {
  if (IS_TAURI) return invoke<ItemLog[]>("get_item_logs", { itemId });
  return Promise.resolve(
    demoItemLogs.filter((l) => l.item_id === itemId).sort((a, b) => b.at - a.at)
  );
};

export const addItemLog = (payload: ItemLogPayload) => {
  if (IS_TAURI) {
    return invoke<ItemLog>("add_item_log", {
      itemId: payload.itemId,
      action: payload.action,
      person: payload.person ?? "",
      location: payload.location ?? "",
      note: payload.note ?? "",
      at: payload.at ?? null,
    });
  }
  const ts = now();
  const log: ItemLog = {
    id: `log-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
    item_id: payload.itemId,
    action: payload.action,
    person: payload.person ?? "",
    location: payload.location ?? "",
    note: payload.note ?? "",
    at: payload.at ?? ts,
  };
  demoItemLogs.push(log);
  const item = demoItems.find((i) => i.id === payload.itemId);
  if (item) {
    if (payload.action === "move" && log.location) item.location = log.location;
    item.updated_at = ts;
  }
  return Promise.resolve(log);
};

// ========== 个人任务 ==========
export const getTasks = () => {
  if (IS_TAURI) return invoke<Task[]>("get_tasks");
  return Promise.resolve(
    demoTasks.map((t) => ({ ...t, subtasks: t.subtasks.map((s) => ({ ...s })) }))
  );
};

export const createTask = (payload: TaskPayload) => {
  if (IS_TAURI) return invoke<Task>("create_task", { payload });
  const ts = now();
  const task: Task = {
    id: `task-${Date.now()}`,
    title: payload.title,
    note: payload.note ?? "",
    priority: payload.priority ?? 1,
    due_at: payload.due_at ?? null,
    done: false,
    done_at: null,
    tags: payload.tags ?? [],
    created_at: ts,
    updated_at: ts,
    subtasks: [],
  };
  demoTasks.unshift(task);
  return Promise.resolve(task);
};

export const updateTask = (id: string, payload: TaskPayload) => {
  if (IS_TAURI) return invoke<void>("update_task", { id, payload });
  const task = demoFindTask(id);
  if (task) {
    task.title = payload.title;
    task.note = payload.note ?? "";
    task.priority = payload.priority ?? 1;
    task.due_at = payload.due_at ?? null;
    task.tags = payload.tags ?? [];
    task.updated_at = now();
  }
  return Promise.resolve();
};

export const setTaskDone = (id: string, done: boolean) => {
  if (IS_TAURI) return invoke<void>("set_task_done", { id, done });
  const task = demoFindTask(id);
  if (task) {
    task.done = done;
    task.done_at = done ? now() : null;
    task.updated_at = now();
  }
  return Promise.resolve();
};

export const deleteTask = (id: string) => {
  if (IS_TAURI) return invoke<void>("delete_task", { id });
  const i = demoTasks.findIndex((t) => t.id === id);
  if (i >= 0) demoTasks.splice(i, 1);
  return Promise.resolve();
};

export const addSubtask = (taskId: string, title: string) => {
  if (IS_TAURI) return invoke<Subtask>("add_subtask", { taskId, title });
  const task = demoFindTask(taskId);
  const sub: Subtask = {
    id: `st-${Date.now()}-${Math.random().toString(36).slice(2, 5)}`,
    task_id: taskId,
    title,
    done: false,
    sort_order: task ? task.subtasks.length : 0,
  };
  task?.subtasks.push(sub);
  return Promise.resolve(sub);
};

export const setSubtaskDone = (id: string, done: boolean) => {
  if (IS_TAURI) return invoke<void>("set_subtask_done", { id, done });
  for (const task of demoTasks) {
    const sub = task.subtasks.find((s) => s.id === id);
    if (sub) sub.done = done;
  }
  return Promise.resolve();
};

export const deleteSubtask = (id: string) => {
  if (IS_TAURI) return invoke<void>("delete_subtask", { id });
  for (const task of demoTasks) {
    const i = task.subtasks.findIndex((s) => s.id === id);
    if (i >= 0) task.subtasks.splice(i, 1);
  }
  return Promise.resolve();
};

// ========== 系统 ==========
export const getDataDir = () => {
  if (IS_TAURI) return invoke<string>("get_data_dir");
  return Promise.resolve("（浏览器演示模式，无本地数据目录）");
};

export const openDataDir = () => {
  if (IS_TAURI) return invoke<void>("open_data_dir");
  return Promise.resolve();
};

// ========== 附件（图片） ==========
export const saveAttachment = (filename: string, base64Data: string) => {
  if (IS_TAURI) {
    return invoke<string>("save_attachment", { filename, base64Data });
  }
  const ext = filename.split(".").pop()?.toLowerCase() || "png";
  const path = `assets/${Date.now()}-${Math.random().toString(36).slice(2, 8)}.${ext}`;
  demoAttachments.set(path, base64Data);
  return Promise.resolve(path);
};

export const readAttachment = (relPath: string) => {
  if (IS_TAURI) {
    return invoke<string>("read_attachment", { relPath });
  }
  const b64 = demoAttachments.get(relPath);
  return Promise.resolve(b64 ?? "");
};

// 清理未被任何未删除笔记引用的图片附件，返回删除数量
export const cleanupOrphanAssets = () => {
  if (IS_TAURI) {
    return invoke<number>("cleanup_orphan_assets");
  }
  const referenced = new Set<string>();
  const re = /assets\/([^)\s"'?#<>]+)/g;
  for (const note of demoNotes) {
    for (const m of note.content.matchAll(re)) referenced.add(m[1]);
  }
  // 物品照片同样受保护
  for (const item of demoItems) {
    if (item.photo?.startsWith("assets/")) {
      referenced.add(item.photo.slice("assets/".length));
    }
  }
  let removed = 0;
  for (const key of [...demoAttachments.keys()]) {
    const name = key.slice("assets/".length);
    if (!referenced.has(name)) {
      demoAttachments.delete(key);
      removed++;
    }
  }
  return Promise.resolve(removed);
};

// ========== PDF 导出 ==========
export const savePdf = (fileName: string, base64Data: string) => {
  if (IS_TAURI) {
    return invoke<string>("save_pdf", { fileName, base64Data });
  }
  // 演示模式：直接触发浏览器下载
  const bin = atob(base64Data);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  const url = URL.createObjectURL(new Blob([bytes], { type: "application/pdf" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = fileName.endsWith(".pdf") ? fileName : `${fileName}.pdf`;
  a.click();
  URL.revokeObjectURL(url);
  return Promise.resolve(`（浏览器演示模式）已下载 ${a.download}`);
};

export const revealPath = (path: string) => {
  if (IS_TAURI) return invoke<void>("reveal_path", { path });
  return Promise.resolve();
};

import { invoke } from "@tauri-apps/api/core";
import type {
  Notebook,
  Note,
  ClassifyRule,
  ClassifyResult,
  CreateNotePayload,
  UpdateNotePayload,
  RulePayload,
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

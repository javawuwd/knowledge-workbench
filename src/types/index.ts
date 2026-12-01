// 对应 Rust 后端的所有 TypeScript 类型定义

export interface Notebook {
  id: string;
  name: string;
  created_at: number;
  updated_at: number;
}

export interface Note {
  id: string;
  notebook_id: string;
  title: string;
  file_name: string;
  content: string;
  created_at: number;
  updated_at: number;
  tags: string[];
}

export interface Tag {
  id: string;
  name: string;
  color: string | null;
}

export interface ConditionItem {
  field: "title" | "content" | "tag" | "filename" | string;
  operator: "contains" | "regex" | "equals" | string;
  values: string[];
}

export interface RuleConditions {
  logic: "AND" | "OR" | string;
  items: ConditionItem[];
}

export interface RuleTarget {
  notebook_id: string | null;
  notebook_name: string | null;
  action: "auto_move" | "suggest" | "auto_tag" | string;
  tag_names: string[] | null;
}

export interface ClassifyRule {
  id: string;
  name: string;
  priority: number;
  enabled: boolean;
  conditions: RuleConditions;
  target: RuleTarget;
  created_at: number;
  updated_at: number;
}

export interface ClassifyResult {
  rule_id: string | null;
  rule_name: string | null;
  target_notebook_id: string | null;
  target_notebook_name: string | null;
  action: "auto_move" | "suggest" | "auto_tag" | string;
  confidence: number;
  added_tags: string[];
  matched_conditions: string[];
}

export interface CreateNotePayload {
  notebook_id: string;
  title: string;
  content?: string;
}

export interface UpdateNotePayload {
  id: string;
  title: string;
  content: string;
}

export interface RulePayload {
  name: string;
  priority: number;
  enabled: boolean;
  conditions: RuleConditions;
  target: RuleTarget;
}

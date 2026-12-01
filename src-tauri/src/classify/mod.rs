//! L1 + L2 自动分类引擎
//!
//! 架构（三层门控，避免经验中的分层混淆问题）：
//! 第一层：硬分流 — 低成本强判别，直接短路
//! 第二层：主判定 — 加权打分，选最高分者
//! 第三层：动作执行 — 根据置信度决定 auto_move / suggest / auto_tag

use crate::db::{ClassifyRule, Database, Note};
use anyhow::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassifyResult {
    pub rule_id: Option<String>,
    pub rule_name: Option<String>,
    pub target_notebook_id: Option<String>,
    pub target_notebook_name: Option<String>,
    pub action: String,        // "auto_move" | "suggest" | "auto_tag"
    pub confidence: f64,        // 0.0 ~ 1.0
    pub added_tags: Vec<String>,
    pub matched_conditions: Vec<String>,
}

#[derive(Debug, Default)]
struct ScoreBreakdown {
    total: f64,
    rule: Option<ClassifyRule>,
    matched: Vec<String>,
}

/// 对一条笔记运行所有启用的规则，返回最佳匹配结果
pub fn classify(db: &Database, note: &Note) -> Result<Option<ClassifyResult>> {
    let rules = crate::db::get_rules(db)?;
    let enabled_rules: Vec<ClassifyRule> = rules.into_iter().filter(|r| r.enabled).collect();

    if enabled_rules.is_empty() {
        return Ok(None);
    }

    // ===== 第一层：硬分流 =====
    // 规则：如果笔记已经在某个笔记本中，且该笔记本有一条独占规则，跳过
    // （简化实现：直接进入主判定层，因为用户可能想改分类）

    // ===== 第二层：主判定（加权打分） =====
    let mut best: Option<ScoreBreakdown> = None;

    for rule in &enabled_rules {
        let score = evaluate_rule(rule, note);

        let current = ScoreBreakdown {
            total: score.score,
            rule: Some(rule.clone()),
            matched: score.matched_conditions,
        };

        match &mut best {
            None => best = Some(current),
            Some(b) => {
                // 先比分数，同分比优先级
                if current.total > b.total
                    || (current.total == b.total && rule.priority > b.rule.as_ref().unwrap().priority)
                {
                    *b = current;
                }
            }
        }
    }

    // ===== 第三层：动作执行决策 =====
    if let Some(best) = best {
        if best.total <= 0.0 {
            return Ok(None); // 没有规则命中
        }

        let rule = best.rule.unwrap();

        // 置信度 = 得分 / 理论最大分（简单归一化）
        let max_possible = rule.conditions.items.len() as f64 * 10.0;
        let confidence = if max_possible > 0.0 {
            (best.total / max_possible).min(1.0)
        } else {
            0.0
        };

        // 根据动作类型 + 置信度决定最终行为
        let final_action = match rule.target.action.as_str() {
            "auto_move" => {
                if confidence >= 0.7 {
                    "auto_move"
                } else {
                    "suggest" // 置信度不够高时降级为建议
                }
            }
            "auto_tag" => "auto_tag",
            _ => "suggest", // suggest 为默认
        };

        let result = ClassifyResult {
            rule_id: Some(rule.id.clone()),
            rule_name: Some(rule.name.clone()),
            target_notebook_id: rule.target.notebook_id.clone(),
            target_notebook_name: rule.target.notebook_name.clone(),
            action: final_action.to_string(),
            confidence,
            added_tags: rule.target.tag_names.clone().unwrap_or_default(),
            matched_conditions: best.matched,
        };

        Ok(Some(result))
    } else {
        Ok(None)
    }
}

struct RuleScore {
    score: f64,
    matched_conditions: Vec<String>,
}

fn evaluate_rule(rule: &ClassifyRule, note: &Note) -> RuleScore {
    let logic = rule.conditions.logic.to_uppercase();
    let items = &rule.conditions.items;

    let mut all_matched = Vec::new();
    let mut any_matched = false;
    let mut total_score = 0.0;

    for item in items {
        let cond_result = evaluate_condition(item, note);
        if cond_result.matched {
            any_matched = true;
            total_score += cond_result.score;
            all_matched.push(format!(
                "{} {} {:?}",
                item.field, item.operator, item.values
            ));
        } else if logic == "AND" {
            // AND 模式下有一个不命中，直接 0 分
            return RuleScore {
                score: 0.0,
                matched_conditions: vec![],
            };
        }
    }

    // AND 需要全部命中，OR 只需一个
    let final_score = match logic.as_str() {
        "AND" => {
            if all_matched.len() == items.len() {
                total_score * 1.2 // 全命中加成
            } else {
                0.0
            }
        }
        _ => {
            if any_matched {
                total_score
            } else {
                0.0
            }
        }
    };

    RuleScore {
        score: final_score,
        matched_conditions: all_matched,
    }
}

struct ConditionResult {
    matched: bool,
    score: f64,
}

fn evaluate_condition(cond: &crate::db::ConditionItem, note: &Note) -> ConditionResult {
    // 提取待匹配字段值
    let field_value: String = match cond.field.as_str() {
        "title" => note.title.clone(),
        "content" => note.content.clone(),
        "tag" => note.tags.join(" "),
        "filename" => note.file_name.clone(),
        _ => return ConditionResult { matched: false, score: 0.0 },
    };

    let field_value_lower = field_value.to_lowercase();

    // 不同 operator 的匹配逻辑
    match cond.operator.as_str() {
        "contains" | "in" => {
            // ANY value 匹配即算命中
            for val in &cond.values {
                let val_lower = val.to_lowercase();
                if field_value_lower.contains(&val_lower) {
                    // 字段权重：title > filename > tag > content
                    let weight = field_weight(&cond.field);
                    let bonus = bonus_for_field(&cond.field, &field_value_lower, &val_lower);
                    return ConditionResult {
                        matched: true,
                        score: weight + bonus,
                    };
                }
            }
            ConditionResult { matched: false, score: 0.0 }
        }
        "regex" => {
            for pattern in &cond.values {
                if let Ok(re) = Regex::new(pattern) {
                    if re.is_match(&field_value) {
                        // 正则匹配加分
                        let weight = field_weight(&cond.field);
                        return ConditionResult {
                            matched: true,
                            score: weight + 5.0, // 正则命中额外 +5
                        };
                    }
                }
            }
            ConditionResult { matched: false, score: 0.0 }
        }
        "equals" => {
            for val in &cond.values {
                if field_value_lower == val.to_lowercase() {
                    let weight = field_weight(&cond.field);
                    return ConditionResult {
                        matched: true,
                        score: weight + 3.0, // 精确匹配额外 +3
                    };
                }
            }
            ConditionResult { matched: false, score: 0.0 }
        }
        _ => ConditionResult { matched: false, score: 0.0 },
    }
}

fn field_weight(field: &str) -> f64 {
    match field {
        "title" => 10.0,    // 标题权重最高
        "filename" => 8.0,  // 文件名次高
        "tag" => 5.0,       // 标签中等
        "content" => 3.0,   // 正文最低（太宽泛）
        _ => 1.0,
    }
}

fn bonus_for_field(field: &str, haystack: &str, needle: &str) -> f64 {
    // 检查是否是 "整词匹配"（而非子串），额外加分
    if !haystack.contains(needle) {
        return 0.0;
    }
    // 简化：看 needle 长度，越长越有区分度
    let len_bonus = (needle.len() as f64).min(10.0) * 0.5;
    // 出现在开头额外加
    let position_bonus = if haystack.starts_with(needle) { 3.0 } else { 0.0 };
    // tag 命中在字段名里额外加
    let tag_bonus = if field == "tag" { 2.0 } else { 0.0 };
    len_bonus + position_bonus + tag_bonus
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_note(title: &str, content: &str, tags: Vec<&str>) -> Note {
        Note {
            id: "test".into(),
            notebook_id: "nb1".into(),
            title: title.into(),
            file_name: format!("{}.md", title),
            content: content.into(),
            created_at: 0,
            updated_at: 0,
            tags: tags.into_iter().map(|s| s.into()).collect(),
        }
    }

    #[test]
    fn test_simple_keyword() {
        let rule = ClassifyRule {
            id: "r1".into(),
            name: "Python 笔记".into(),
            priority: 10,
            enabled: true,
            conditions: crate::db::RuleConditions {
                logic: "OR".into(),
                items: vec![crate::db::ConditionItem {
                    field: "title".into(),
                    operator: "contains".into(),
                    values: vec!["Python".into()],
                }],
            },
            target: crate::db::RuleTarget {
                notebook_id: Some("nb_python".into()),
                notebook_name: Some("Python".into()),
                action: "auto_move".into(),
                tag_names: None,
            },
            created_at: 0,
            updated_at: 0,
        };

        let note = make_note("Python asyncio 深入", "关于 asyncio 的笔记", vec![]);
        let score = evaluate_rule(&rule, &note);
        assert!(score.score > 0.0);
    }

    #[test]
    fn test_regex_condition() {
        let rule = ClassifyRule {
            id: "r1".into(),
            name: "会议纪要".into(),
            priority: 10,
            enabled: true,
            conditions: crate::db::RuleConditions {
                logic: "OR".into(),
                items: vec![crate::db::ConditionItem {
                    field: "title".into(),
                    operator: "regex".into(),
                    values: vec!["^会议纪要.*\\d{4}".into()],
                }],
            },
            target: crate::db::RuleTarget {
                notebook_id: Some("nb_meeting".into()),
                notebook_name: None,
                action: "suggest".into(),
                tag_names: None,
            },
            created_at: 0,
            updated_at: 0,
        };

        let note_hit = make_note("会议纪要 2026-12-01", "内容", vec![]);
        let score_hit = evaluate_rule(&rule, &note_hit);
        assert!(score_hit.score > 0.0);

        let note_miss = make_note("我的周末", "内容", vec![]);
        let score_miss = evaluate_rule(&rule, &note_miss);
        assert_eq!(score_miss.score, 0.0);
    }

    #[test]
    fn test_and_logic() {
        let rule = ClassifyRule {
            id: "r1".into(),
            name: "客户退货".into(),
            priority: 10,
            enabled: true,
            conditions: crate::db::RuleConditions {
                logic: "AND".into(),
                items: vec![
                    crate::db::ConditionItem {
                        field: "content".into(),
                        operator: "contains".into(),
                        values: vec!["退货".into()],
                    },
                    crate::db::ConditionItem {
                        field: "content".into(),
                        operator: "contains".into(),
                        values: vec!["物流".into()],
                    },
                ],
            },
            target: crate::db::RuleTarget {
                notebook_id: Some("nb_work".into()),
                notebook_name: None,
                action: "suggest".into(),
                tag_names: None,
            },
            created_at: 0,
            updated_at: 0,
        };

        let note_hit = make_note("标题", "客户退货物流处理流程", vec![]);
        assert!(evaluate_rule(&rule, &note_hit).score > 0.0);

        let note_miss = make_note("标题", "只有退货没有物流", vec![]);
        assert_eq!(evaluate_rule(&rule, &note_miss).score, 0.0);
    }
}

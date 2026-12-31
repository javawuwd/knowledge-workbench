pub mod schema {
    pub const INIT_SQL: &str = r#"
        CREATE TABLE IF NOT EXISTS notebooks (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            created_at  INTEGER NOT NULL,
            updated_at  INTEGER NOT NULL,
            is_deleted  INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS notes (
            id          TEXT PRIMARY KEY,
            notebook_id TEXT NOT NULL REFERENCES notebooks(id),
            title       TEXT NOT NULL,
            file_name   TEXT NOT NULL,
            content     TEXT NOT NULL DEFAULT '',
            created_at  INTEGER NOT NULL,
            updated_at  INTEGER NOT NULL,
            is_deleted  INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS tags (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL UNIQUE,
            color       TEXT
        );

        CREATE TABLE IF NOT EXISTS note_tags (
            note_id     TEXT NOT NULL REFERENCES notes(id),
            tag_id      TEXT NOT NULL REFERENCES tags(id),
            PRIMARY KEY (note_id, tag_id)
        );

        CREATE TABLE IF NOT EXISTS classify_rules (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            priority    INTEGER NOT NULL DEFAULT 0,
            enabled     INTEGER NOT NULL DEFAULT 1,
            conditions  TEXT NOT NULL,
            target      TEXT NOT NULL,
            created_at  INTEGER NOT NULL,
            updated_at  INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS items (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            category    TEXT NOT NULL DEFAULT '',
            photo       TEXT,
            location    TEXT NOT NULL DEFAULT '',
            note        TEXT NOT NULL DEFAULT '',
            created_at  INTEGER NOT NULL,
            updated_at  INTEGER NOT NULL,
            is_deleted  INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS item_logs (
            id          TEXT PRIMARY KEY,
            item_id     TEXT NOT NULL REFERENCES items(id),
            action      TEXT NOT NULL,
            person      TEXT NOT NULL DEFAULT '',
            location    TEXT NOT NULL DEFAULT '',
            note        TEXT NOT NULL DEFAULT '',
            at          INTEGER NOT NULL,
            created_at  INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_notes_notebook ON notes(notebook_id);
        CREATE INDEX IF NOT EXISTS idx_notes_title ON notes(title);
        CREATE INDEX IF NOT EXISTS idx_rules_priority ON classify_rules(priority DESC);
        CREATE INDEX IF NOT EXISTS idx_items_deleted ON items(is_deleted);
        CREATE INDEX IF NOT EXISTS idx_item_logs_item ON item_logs(item_id, at DESC);

        CREATE TABLE IF NOT EXISTS tasks (
            id          TEXT PRIMARY KEY,
            title       TEXT NOT NULL,
            note        TEXT NOT NULL DEFAULT '',
            priority    INTEGER NOT NULL DEFAULT 1,
            due_at      INTEGER,
            done        INTEGER NOT NULL DEFAULT 0,
            done_at     INTEGER,
            tags        TEXT NOT NULL DEFAULT '',
            created_at  INTEGER NOT NULL,
            updated_at  INTEGER NOT NULL,
            is_deleted  INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS task_subtasks (
            id          TEXT PRIMARY KEY,
            task_id     TEXT NOT NULL REFERENCES tasks(id),
            title       TEXT NOT NULL,
            done        INTEGER NOT NULL DEFAULT 0,
            sort_order  INTEGER NOT NULL DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS idx_tasks_deleted ON tasks(is_deleted);
        CREATE INDEX IF NOT EXISTS idx_subtasks_task ON task_subtasks(task_id, sort_order);
    "#;
}

use rusqlite::Connection;
use std::path::Path;

pub struct Database {
    pub conn: Connection,
}

impl Database {
    pub fn init(path: &Path) -> anyhow::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(schema::INIT_SQL)?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    // 老版本 data.db 补齐后加的列（CREATE TABLE IF NOT EXISTS 不会给已存在的表加列）
    fn migrate(&self) -> anyhow::Result<()> {
        let columns = [
            ("notebooks", "is_deleted", "INTEGER NOT NULL DEFAULT 0"),
            ("notes", "is_deleted", "INTEGER NOT NULL DEFAULT 0"),
            ("items", "category", "TEXT NOT NULL DEFAULT ''"),
            ("items", "photo", "TEXT"),
            ("items", "note", "TEXT NOT NULL DEFAULT ''"),
            ("tasks", "tags", "TEXT NOT NULL DEFAULT ''"),
            ("tasks", "done_at", "INTEGER"),
        ];
        for (table, column, decl) in columns {
            if !self.has_column(table, column)? {
                self.conn.execute_batch(&format!(
                    "ALTER TABLE {} ADD COLUMN {} {}",
                    table, column, decl
                ))?;
            }
        }
        Ok(())
    }

    fn has_column(&self, table: &str, column: &str) -> anyhow::Result<bool> {
        let mut stmt = self.conn.prepare(&format!("PRAGMA table_info({})", table))?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let name: String = row.get(1)?;
            if name == column {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn init_defaults(&self) -> anyhow::Result<()> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM notebooks WHERE is_deleted = 0",
            [],
            |row| row.get(0),
        )?;

        if count == 0 {
            let now = chrono::Utc::now().timestamp();
            let id = uuid::Uuid::new_v4().to_string();
            self.conn.execute(
                "INSERT INTO notebooks (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
                rusqlite::params![id, "默认笔记本", now],
            )?;
        }
        Ok(())
    }
}

use anyhow::Result;
use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};

// ========== 数据模型 ==========

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notebook {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub notebook_id: String,
    pub title: String,
    pub file_name: String,
    pub content: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassifyRule {
    pub id: String,
    pub name: String,
    pub priority: i32,
    pub enabled: bool,
    pub conditions: RuleConditions,
    pub target: RuleTarget,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleConditions {
    pub logic: String, // "AND" | "OR"
    pub items: Vec<ConditionItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionItem {
    pub field: String,    // "title" | "content" | "tag" | "filename"
    pub operator: String, // "contains" | "regex" | "equals"
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleTarget {
    pub notebook_id: Option<String>,
    pub notebook_name: Option<String>, // 方便前端显示
    pub action: String, // "auto_move" | "suggest" | "auto_tag"
    pub tag_names: Option<Vec<String>>,
}

// ========== 物品流转 ==========

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub category: String,
    pub photo: Option<String>,
    pub location: String,
    pub note: String,
    pub created_at: i64,
    pub updated_at: i64,
    /// in_stock | borrowed | gifted（由流水推导，不落库）
    pub status: String,
    /// 当前借用人（仅 borrowed 有值）
    pub borrower: Option<String>,
    /// 本次借出时间（仅 borrowed 有值）
    pub borrowed_at: Option<i64>,
    /// 最近一条流水时间，无流水时等于创建时间
    pub last_action_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemLog {
    pub id: String,
    pub item_id: String,
    pub action: String,
    pub person: String,
    pub location: String,
    pub note: String,
    pub at: i64,
}

// ========== 个人任务 ==========

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subtask {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub done: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub note: String,
    /// 0 低 / 1 中 / 2 高
    pub priority: i32,
    pub due_at: Option<i64>,
    pub done: bool,
    pub done_at: Option<i64>,
    pub tags: Vec<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub subtasks: Vec<Subtask>,
}

// ========== Notebook CRUD ==========

pub fn get_notebooks(db: &Database) -> Result<Vec<Notebook>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, name, created_at, updated_at FROM notebooks WHERE is_deleted = 0 ORDER BY created_at DESC",
    )?;
    let notebooks = stmt
        .query_map([], |row| {
            Ok(Notebook {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(notebooks)
}

pub fn create_notebook(db: &Database, name: &str) -> Result<Notebook> {
    let now = Utc::now().timestamp();
    let id = uuid::Uuid::new_v4().to_string();
    db.conn.execute(
        "INSERT INTO notebooks (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
        params![id, name, now],
    )?;
    Ok(Notebook {
        id,
        name: name.to_string(),
        created_at: now,
        updated_at: now,
    })
}

pub fn delete_notebook(db: &Database, id: &str) -> Result<()> {
    // 软删除：笔记行仍需保留（存在外键引用），笔记本本身也标记删除而不是物理删除
    let now = Utc::now().timestamp();
    db.conn.execute(
        "UPDATE notes SET is_deleted = 1 WHERE notebook_id = ?1",
        params![id],
    )?;
    db.conn.execute(
        "UPDATE notebooks SET is_deleted = 1, updated_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    Ok(())
}

// ========== Note CRUD ==========

pub fn get_notes(db: &Database, notebook_id: Option<&str>) -> Result<Vec<Note>> {
    // 单条 SQL 兼容两种查询，避免 match 分支返回不同闭包类型
    let mut stmt = db.conn.prepare(
        "SELECT id, notebook_id, title, file_name, content, created_at, updated_at FROM notes WHERE is_deleted = 0 AND (?1 IS NULL OR notebook_id = ?1) ORDER BY updated_at DESC",
    )?;
    let notes_iter = stmt.query_map(params![notebook_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, i64>(5)?,
            row.get::<_, i64>(6)?,
        ))
    })?;

    let mut notes = Vec::new();
    for row in notes_iter {
        let (id, notebook_id, title, file_name, content, created_at, updated_at) = row?;
        let tags = get_note_tags(db, &id)?;
        notes.push(Note {
            id,
            notebook_id,
            title,
            file_name,
            content,
            created_at,
            updated_at,
            tags,
        });
    }
    Ok(notes)
}

pub fn get_note(db: &Database, id: &str) -> Result<Option<Note>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, notebook_id, title, file_name, content, created_at, updated_at FROM notes WHERE id = ?1 AND is_deleted = 0",
    )?;
    let note = stmt
        .query_row(params![id], |row| {
            Ok(Note {
                id: row.get(0)?,
                notebook_id: row.get(1)?,
                title: row.get(2)?,
                file_name: row.get(3)?,
                content: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
                tags: vec![],
            })
        })
        .ok();

    if let Some(mut n) = note {
        n.tags = get_note_tags(db, &id)?;
        Ok(Some(n))
    } else {
        Ok(None)
    }
}

pub fn create_note(
    db: &Database,
    notebook_id: &str,
    title: &str,
    content: &str,
) -> Result<Note> {
    let now = Utc::now().timestamp();
    let id = uuid::Uuid::new_v4().to_string();
    let safe_title = title.replace('/', "-").replace('\\', "-");
    let file_name = format!("{}.md", safe_title);

    db.conn.execute(
        "INSERT INTO notes (id, notebook_id, title, file_name, content, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![id, notebook_id, title, file_name, content, now],
    )?;

    Ok(Note {
        id,
        notebook_id: notebook_id.to_string(),
        title: title.to_string(),
        file_name,
        content: content.to_string(),
        created_at: now,
        updated_at: now,
        tags: vec![],
    })
}

pub fn update_note(db: &Database, id: &str, title: &str, content: &str) -> Result<()> {
    let now = Utc::now().timestamp();
    db.conn.execute(
        "UPDATE notes SET title = ?1, content = ?2, updated_at = ?3 WHERE id = ?4",
        params![title, content, now, id],
    )?;
    Ok(())
}

pub fn delete_note(db: &Database, id: &str) -> Result<()> {
    db.conn
        .execute("UPDATE notes SET is_deleted = 1 WHERE id = ?1", params![id])?;
    Ok(())
}

// 彻底清理软删数据：物理删除已删除笔记、关联标签和已删除笔记本，并压缩数据库文件
pub fn purge_deleted_notes(db: &Database) -> Result<usize> {
    let count: i64 = db.conn.query_row(
        "SELECT COUNT(*) FROM notes WHERE is_deleted = 1",
        [],
        |row| row.get(0),
    )?;

    db.conn.execute(
        "DELETE FROM note_tags WHERE note_id IN (SELECT id FROM notes WHERE is_deleted = 1)",
        [],
    )?;
    db.conn
        .execute("DELETE FROM notes WHERE is_deleted = 1", [])?;
    // 已删除笔记本此时已无笔记引用，可以安全物理删除
    db.conn
        .execute("DELETE FROM notebooks WHERE is_deleted = 1", [])?;
    // VACUUM 不能在事务中执行，放在最后单独执行以收缩文件
    db.conn.execute_batch("VACUUM;")?;

    Ok(count as usize)
}

// 返回所有未删除笔记的正文，用于统计图片附件引用
pub fn get_active_note_contents(db: &Database) -> Result<Vec<String>> {
    let mut stmt = db
        .conn
        .prepare("SELECT content FROM notes WHERE is_deleted = 0")?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
    let mut contents = Vec::new();
    for r in rows {
        contents.push(r?);
    }
    Ok(contents)
}

pub fn move_note(db: &Database, id: &str, new_notebook_id: &str) -> Result<()> {    let now = Utc::now().timestamp();
    db.conn.execute(
        "UPDATE notes SET notebook_id = ?1, updated_at = ?2 WHERE id = ?3",
        params![new_notebook_id, now, id],
    )?;
    Ok(())
}

pub fn search_notes(db: &Database, query: &str) -> Result<Vec<Note>> {
    let like = format!("%{}%", query);
    let mut stmt = db.conn.prepare(
        "SELECT id, notebook_id, title, file_name, content, created_at, updated_at FROM notes WHERE is_deleted = 0 AND (title LIKE ?1 OR content LIKE ?1) ORDER BY updated_at DESC",
    )?;
    let notes_iter = stmt.query_map(params![like], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, i64>(5)?,
            row.get::<_, i64>(6)?,
        ))
    })?;

    let mut notes = Vec::new();
    for row in notes_iter {
        let (id, notebook_id, title, file_name, content, created_at, updated_at) = row?;
        let tags = get_note_tags(db, &id)?;
        notes.push(Note {
            id,
            notebook_id,
            title,
            file_name,
            content,
            created_at,
            updated_at,
            tags,
        });
    }
    Ok(notes)
}

// ========== Tag 管理 ==========

fn get_note_tags(db: &Database, note_id: &str) -> Result<Vec<String>> {
    let mut stmt = db.conn.prepare(
        "SELECT t.name FROM tags t JOIN note_tags nt ON t.id = nt.tag_id WHERE nt.note_id = ?1",
    )?;
    let tags = stmt
        .query_map(params![note_id], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(tags)
}

pub fn get_all_tags(db: &Database) -> Result<Vec<Tag>> {
    let mut stmt = db
        .conn
        .prepare("SELECT id, name, color FROM tags ORDER BY name")?;
    let tags = stmt
        .query_map([], |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(tags)
}

pub fn add_tag_to_note(db: &Database, note_id: &str, tag_name: &str) -> Result<()> {
    // 获取或创建 tag
    let tag_id: String = {
        let mut stmt = db
            .conn
            .prepare("SELECT id FROM tags WHERE name = ?1")?;
        match stmt.query_row(params![tag_name], |row| row.get(0)) {
            Ok(id) => id,
            Err(_) => {
                let id = uuid::Uuid::new_v4().to_string();
                db.conn.execute(
                    "INSERT INTO tags (id, name, color) VALUES (?1, ?2, NULL)",
                    params![id, tag_name],
                )?;
                id
            }
        }
    };

    db.conn.execute(
        "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
        params![note_id, tag_id],
    )?;
    Ok(())
}

pub fn remove_tag_from_note(db: &Database, note_id: &str, tag_name: &str) -> Result<()> {
    db.conn.execute(
        "DELETE FROM note_tags WHERE note_id = ?1 AND tag_id IN (SELECT id FROM tags WHERE name = ?2)",
        params![note_id, tag_name],
    )?;
    Ok(())
}

// ========== Rule CRUD ==========

pub fn get_rules(db: &Database) -> Result<Vec<ClassifyRule>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, name, priority, enabled, conditions, target, created_at, updated_at FROM classify_rules ORDER BY priority DESC",
    )?;
    let rules = stmt
        .query_map([], |row| {
            let conditions_json: String = row.get(4)?;
            let target_json: String = row.get(5)?;
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i32>(2)?,
                row.get::<_, i32>(3)?,
                conditions_json,
                target_json,
                row.get::<_, i64>(6)?,
                row.get::<_, i64>(7)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut result = Vec::new();
    for (id, name, priority, enabled, c_json, t_json, created_at, updated_at) in rules {
        let conditions: RuleConditions = serde_json::from_str(&c_json)?;
        let mut target: RuleTarget = serde_json::from_str(&t_json)?;

        // 补充 notebook_name
        if let Some(nb_id) = &target.notebook_id {
            let nb_name: Option<String> = db.conn.query_row(
                "SELECT name FROM notebooks WHERE id = ?1",
                params![nb_id],
                |row| row.get(0),
            ).ok();
            target.notebook_name = nb_name;
        }

        result.push(ClassifyRule {
            id,
            name,
            priority,
            enabled: enabled == 1,
            conditions,
            target,
            created_at,
            updated_at,
        });
    }
    Ok(result)
}

pub fn create_rule(
    db: &Database,
    name: &str,
    priority: i32,
    enabled: bool,
    conditions: &RuleConditions,
    target: &RuleTarget,
) -> Result<ClassifyRule> {
    let now = Utc::now().timestamp();
    let id = uuid::Uuid::new_v4().to_string();
    let c_json = serde_json::to_string(conditions)?;
    let t_json = serde_json::to_string(target)?;

    db.conn.execute(
        "INSERT INTO classify_rules (id, name, priority, enabled, conditions, target, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![id, name, priority, enabled as i32, c_json, t_json, now],
    )?;

    Ok(ClassifyRule {
        id,
        name: name.to_string(),
        priority,
        enabled,
        conditions: conditions.clone(),
        target: target.clone(),
        created_at: now,
        updated_at: now,
    })
}

pub fn update_rule(
    db: &Database,
    id: &str,
    name: &str,
    priority: i32,
    enabled: bool,
    conditions: &RuleConditions,
    target: &RuleTarget,
) -> Result<()> {
    let now = Utc::now().timestamp();
    let c_json = serde_json::to_string(conditions)?;
    let t_json = serde_json::to_string(target)?;

    db.conn.execute(
        "UPDATE classify_rules SET name = ?1, priority = ?2, enabled = ?3, conditions = ?4, target = ?5, updated_at = ?6 WHERE id = ?7",
        params![name, priority, enabled as i32, c_json, t_json, now, id],
    )?;
    Ok(())
}

pub fn delete_rule(db: &Database, id: &str) -> Result<()> {
    db.conn
        .execute("DELETE FROM classify_rules WHERE id = ?1", params![id])?;
    Ok(())
}

// ========== 物品 CRUD ==========

// 由流水推导物品状态：只看影响状态的流水（借出/归还/转赠），位置变更不影响状态
fn derive_item_state(
    db: &Database,
    item_id: &str,
    fallback_at: i64,
) -> Result<(String, Option<String>, Option<i64>, i64)> {
    let mut stmt = db.conn.prepare(
        "SELECT action, person, at FROM item_logs WHERE item_id = ?1 AND action IN ('borrow','return','gift') ORDER BY at DESC, created_at DESC LIMIT 1",
    )?;
    let latest = stmt
        .query_row(params![item_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })
        .ok();

    match latest {
        Some((action, person, at)) => {
            let status = match action.as_str() {
                "borrow" => "borrowed",
                "gift" => "gifted",
                _ => "in_stock",
            };
            let borrower = if status == "borrowed" && !person.trim().is_empty() {
                Some(person)
            } else {
                None
            };
            let borrowed_at = if status == "borrowed" { Some(at) } else { None };
            Ok((status.to_string(), borrower, borrowed_at, at))
        }
        None => Ok(("in_stock".to_string(), None, None, fallback_at)),
    }
}

pub fn get_items(db: &Database) -> Result<Vec<Item>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, name, category, photo, location, note, created_at, updated_at FROM items WHERE is_deleted = 0 ORDER BY updated_at DESC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, i64>(7)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut items = Vec::new();
    for (id, name, category, photo, location, note, created_at, updated_at) in rows {
        let (status, borrower, borrowed_at, last_action_at) =
            derive_item_state(db, &id, updated_at)?;
        items.push(Item {
            id,
            name,
            category,
            photo,
            location,
            note,
            created_at,
            updated_at,
            status,
            borrower,
            borrowed_at,
            last_action_at,
        });
    }
    Ok(items)
}

pub fn get_item(db: &Database, id: &str) -> Result<Option<Item>> {
    let row = db
        .conn
        .query_row(
            "SELECT id, name, category, photo, location, note, created_at, updated_at FROM items WHERE id = ?1 AND is_deleted = 0",
            params![id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, i64>(7)?,
                ))
            },
        )
        .ok();

    let Some((id, name, category, photo, location, note, created_at, updated_at)) = row else {
        return Ok(None);
    };
    let (status, borrower, borrowed_at, last_action_at) = derive_item_state(db, &id, updated_at)?;
    Ok(Some(Item {
        id,
        name,
        category,
        photo,
        location,
        note,
        created_at,
        updated_at,
        status,
        borrower,
        borrowed_at,
        last_action_at,
    }))
}

pub fn create_item(
    db: &Database,
    name: &str,
    category: &str,
    photo: Option<&str>,
    location: &str,
    note: &str,
) -> Result<Item> {
    let now = Utc::now().timestamp();
    let id = uuid::Uuid::new_v4().to_string();
    db.conn.execute(
        "INSERT INTO items (id, name, category, photo, location, note, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![id, name, category, photo, location, note, now],
    )?;
    Ok(Item {
        id,
        name: name.to_string(),
        category: category.to_string(),
        photo: photo.map(|p| p.to_string()),
        location: location.to_string(),
        note: note.to_string(),
        created_at: now,
        updated_at: now,
        status: "in_stock".to_string(),
        borrower: None,
        borrowed_at: None,
        last_action_at: now,
    })
}

pub fn update_item(
    db: &Database,
    id: &str,
    name: &str,
    category: &str,
    photo: Option<&str>,
    location: &str,
    note: &str,
) -> Result<()> {
    let now = Utc::now().timestamp();
    db.conn.execute(
        "UPDATE items SET name = ?1, category = ?2, photo = ?3, location = ?4, note = ?5, updated_at = ?6 WHERE id = ?7",
        params![name, category, photo, location, note, now, id],
    )?;
    Ok(())
}

pub fn delete_item(db: &Database, id: &str) -> Result<()> {
    db.conn.execute(
        "UPDATE items SET is_deleted = 1 WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

pub fn get_item_logs(db: &Database, item_id: &str) -> Result<Vec<ItemLog>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, item_id, action, person, location, note, at FROM item_logs WHERE item_id = ?1 ORDER BY at DESC, created_at DESC",
    )?;
    let logs = stmt
        .query_map(params![item_id], |row| {
            Ok(ItemLog {
                id: row.get(0)?,
                item_id: row.get(1)?,
                action: row.get(2)?,
                person: row.get(3)?,
                location: row.get(4)?,
                note: row.get(5)?,
                at: row.get(6)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(logs)
}

// 追加一条流转记录；位置变更会同步物品的当前位置
pub fn add_item_log(
    db: &Database,
    item_id: &str,
    action: &str,
    person: &str,
    location: &str,
    note: &str,
    at: Option<i64>,
) -> Result<ItemLog> {
    let now = Utc::now().timestamp();
    let at = at.unwrap_or(now);
    let id = uuid::Uuid::new_v4().to_string();

    let tx = db.conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO item_logs (id, item_id, action, person, location, note, at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![id, item_id, action, person, location, note, at, now],
    )?;
    if action == "move" && !location.trim().is_empty() {
        tx.execute(
            "UPDATE items SET location = ?1, updated_at = ?2 WHERE id = ?3",
            params![location, now, item_id],
        )?;
    } else {
        tx.execute(
            "UPDATE items SET updated_at = ?1 WHERE id = ?2",
            params![now, item_id],
        )?;
    }
    tx.commit()?;

    Ok(ItemLog {
        id,
        item_id: item_id.to_string(),
        action: action.to_string(),
        person: person.to_string(),
        location: location.to_string(),
        note: note.to_string(),
        at,
    })
}

// 所有未删除物品的照片，用于附件清理时排除
pub fn get_active_item_photos(db: &Database) -> Result<Vec<String>> {
    let mut stmt = db
        .conn
        .prepare("SELECT photo FROM items WHERE is_deleted = 0 AND photo IS NOT NULL AND photo <> ''")?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
    let mut photos = Vec::new();
    for r in rows {
        photos.push(r?);
    }
    Ok(photos)
}

// ========== 任务 CRUD ==========

fn split_tags(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

fn join_tags(tags: &[String]) -> String {
    tags.iter()
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(",")
}

fn get_subtasks(db: &Database, task_id: &str) -> Result<Vec<Subtask>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, task_id, title, done, sort_order FROM task_subtasks WHERE task_id = ?1 ORDER BY sort_order, title",
    )?;
    let rows = stmt
        .query_map(params![task_id], |row| {
            Ok(Subtask {
                id: row.get(0)?,
                task_id: row.get(1)?,
                title: row.get(2)?,
                done: row.get::<_, i32>(3)? == 1,
                sort_order: row.get(4)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_tasks(db: &Database) -> Result<Vec<Task>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, title, note, priority, due_at, done, done_at, tags, created_at, updated_at FROM tasks WHERE is_deleted = 0 ORDER BY done ASC, (due_at IS NULL) ASC, due_at ASC, priority DESC, created_at DESC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i32>(3)?,
                row.get::<_, Option<i64>>(4)?,
                row.get::<_, i32>(5)? == 1,
                row.get::<_, Option<i64>>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, i64>(8)?,
                row.get::<_, i64>(9)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut tasks = Vec::new();
    for (id, title, note, priority, due_at, done, done_at, tags, created_at, updated_at) in rows
    {
        let subtasks = get_subtasks(db, &id)?;
        tasks.push(Task {
            id,
            title,
            note,
            priority,
            due_at,
            done,
            done_at,
            tags: split_tags(&tags),
            created_at,
            updated_at,
            subtasks,
        });
    }
    Ok(tasks)
}

pub fn create_task(
    db: &Database,
    title: &str,
    note: &str,
    priority: i32,
    due_at: Option<i64>,
    tags: &[String],
) -> Result<Task> {
    let now = Utc::now().timestamp();
    let id = uuid::Uuid::new_v4().to_string();
    let tags_raw = join_tags(tags);
    db.conn.execute(
        "INSERT INTO tasks (id, title, note, priority, due_at, done, tags, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, ?7)",
        params![id, title, note, priority, due_at, tags_raw, now],
    )?;
    Ok(Task {
        id,
        title: title.to_string(),
        note: note.to_string(),
        priority,
        due_at,
        done: false,
        done_at: None,
        tags: tags.to_vec(),
        created_at: now,
        updated_at: now,
        subtasks: vec![],
    })
}

pub fn update_task(
    db: &Database,
    id: &str,
    title: &str,
    note: &str,
    priority: i32,
    due_at: Option<i64>,
    tags: &[String],
) -> Result<()> {
    let now = Utc::now().timestamp();
    let tags_raw = join_tags(tags);
    db.conn.execute(
        "UPDATE tasks SET title = ?1, note = ?2, priority = ?3, due_at = ?4, tags = ?5, updated_at = ?6 WHERE id = ?7",
        params![title, note, priority, due_at, tags_raw, now, id],
    )?;
    Ok(())
}

pub fn set_task_done(db: &Database, id: &str, done: bool) -> Result<()> {
    let now = Utc::now().timestamp();
    let done_at: Option<i64> = if done { Some(now) } else { None };
    db.conn.execute(
        "UPDATE tasks SET done = ?1, done_at = ?2, updated_at = ?3 WHERE id = ?4",
        params![done as i32, done_at, now, id],
    )?;
    Ok(())
}

pub fn delete_task(db: &Database, id: &str) -> Result<()> {
    db.conn.execute(
        "UPDATE tasks SET is_deleted = 1 WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

pub fn add_subtask(db: &Database, task_id: &str, title: &str) -> Result<Subtask> {
    let next: i32 = db.conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM task_subtasks WHERE task_id = ?1",
        params![task_id],
        |row| row.get(0),
    )?;
    let id = uuid::Uuid::new_v4().to_string();
    db.conn.execute(
        "INSERT INTO task_subtasks (id, task_id, title, done, sort_order) VALUES (?1, ?2, ?3, 0, ?4)",
        params![id, task_id, title, next],
    )?;
    Ok(Subtask {
        id,
        task_id: task_id.to_string(),
        title: title.to_string(),
        done: false,
        sort_order: next,
    })
}

pub fn set_subtask_done(db: &Database, id: &str, done: bool) -> Result<()> {
    db.conn.execute(
        "UPDATE task_subtasks SET done = ?1 WHERE id = ?2",
        params![done as i32, id],
    )?;
    Ok(())
}

pub fn delete_subtask(db: &Database, id: &str) -> Result<()> {
    db.conn
        .execute("DELETE FROM task_subtasks WHERE id = ?1", params![id])?;
    Ok(())
}

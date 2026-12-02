pub mod schema {
    pub const INIT_SQL: &str = r#"
        CREATE TABLE IF NOT EXISTS notebooks (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            created_at  INTEGER NOT NULL,
            updated_at  INTEGER NOT NULL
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

        CREATE INDEX IF NOT EXISTS idx_notes_notebook ON notes(notebook_id);
        CREATE INDEX IF NOT EXISTS idx_notes_title ON notes(title);
        CREATE INDEX IF NOT EXISTS idx_rules_priority ON classify_rules(priority DESC);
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
        Ok(Self { conn })
    }

    pub fn init_defaults(&self) -> anyhow::Result<()> {
        let count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM notebooks", [], |row| row.get(0))?;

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

// ========== Notebook CRUD ==========

pub fn get_notebooks(db: &Database) -> Result<Vec<Notebook>> {
    let mut stmt = db.conn.prepare(
        "SELECT id, name, created_at, updated_at FROM notebooks ORDER BY created_at DESC",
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
    // 软删除该笔记本下的笔记
    db.conn.execute(
        "UPDATE notes SET is_deleted = 1 WHERE notebook_id = ?1",
        params![id],
    )?;
    db.conn
        .execute("DELETE FROM notebooks WHERE id = ?1", params![id])?;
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

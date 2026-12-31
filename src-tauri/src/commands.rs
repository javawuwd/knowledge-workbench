use crate::classify;
use crate::db::{
    self, ClassifyRule, Note, Notebook, RuleConditions, RuleTarget,
};
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

// ========== 笔记本命令 ==========

#[tauri::command]
pub fn get_notebooks(state: State<'_, AppState>) -> Result<Vec<Notebook>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_notebooks(&db).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_notebook(name: String, state: State<'_, AppState>) -> Result<Notebook, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::create_notebook(&db, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_notebook(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_notebook(&db, &id).map_err(|e| e.to_string())
}

// ========== 笔记命令 ==========

#[tauri::command]
pub fn get_notes(
    notebook_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Note>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_notes(&db, notebook_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_note(id: String, state: State<'_, AppState>) -> Result<Option<Note>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_note(&db, &id).map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct CreateNotePayload {
    pub notebook_id: String,
    pub title: String,
    #[serde(default)]
    pub content: String,
}

#[tauri::command]
pub fn create_note(
    payload: CreateNotePayload,
    state: State<'_, AppState>,
) -> Result<Note, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::create_note(&db, &payload.notebook_id, &payload.title, &payload.content)
        .map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct UpdateNotePayload {
    pub id: String,
    pub title: String,
    pub content: String,
}

#[tauri::command]
pub fn update_note(payload: UpdateNotePayload, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::update_note(&db, &payload.id, &payload.title, &payload.content)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_note(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_note(&db, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn purge_deleted_notes(state: State<'_, AppState>) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::purge_deleted_notes(&db).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn move_note(
    id: String,
    new_notebook_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::move_note(&db, &id, &new_notebook_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_notes(query: String, state: State<'_, AppState>) -> Result<Vec<Note>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::search_notes(&db, &query).map_err(|e| e.to_string())
}

// ========== 标签命令 ==========

#[tauri::command]
pub fn get_tags(state: State<'_, AppState>) -> Result<Vec<db::Tag>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_all_tags(&db).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_tag_to_note(
    note_id: String,
    tag_name: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::add_tag_to_note(&db, &note_id, &tag_name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_tag_from_note(
    note_id: String,
    tag_name: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::remove_tag_from_note(&db, &note_id, &tag_name).map_err(|e| e.to_string())
}

// ========== 分类规则命令 ==========

#[tauri::command]
pub fn get_rules(state: State<'_, AppState>) -> Result<Vec<ClassifyRule>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_rules(&db).map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
pub struct RulePayload {
    pub name: String,
    #[serde(default = "default_priority")]
    pub priority: i32,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    pub conditions: RuleConditions,
    pub target: RuleTarget,
}

fn default_priority() -> i32 { 0 }
fn default_enabled() -> bool { true }

#[tauri::command]
pub fn create_rule(payload: RulePayload, state: State<'_, AppState>) -> Result<ClassifyRule, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::create_rule(
        &db,
        &payload.name,
        payload.priority,
        payload.enabled,
        &payload.conditions,
        &payload.target,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_rule(
    id: String,
    payload: RulePayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::update_rule(
        &db,
        &id,
        &payload.name,
        payload.priority,
        payload.enabled,
        &payload.conditions,
        &payload.target,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_rule(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_rule(&db, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn classify_note(note_id: String, state: State<'_, AppState>) -> Result<Option<classify::ClassifyResult>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let note = db::get_note(&db, &note_id).map_err(|e| e.to_string())?;
    match note {
        Some(n) => classify::classify(&db, &n).map_err(|e| e.to_string()),
        None => Err("Note not found".into()),
    }
}

// ========== 物品流转命令 ==========

#[derive(Debug, Deserialize)]
pub struct ItemPayload {
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub photo: Option<String>,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub note: String,
}

fn normalize_photo(photo: Option<&str>) -> Option<&str> {
    photo.filter(|p| !p.trim().is_empty())
}

#[tauri::command]
pub fn get_items(state: State<'_, AppState>) -> Result<Vec<db::Item>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_items(&db).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_item(payload: ItemPayload, state: State<'_, AppState>) -> Result<db::Item, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::create_item(
        &db,
        &payload.name,
        &payload.category,
        normalize_photo(payload.photo.as_deref()),
        &payload.location,
        &payload.note,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_item(
    id: String,
    payload: ItemPayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::update_item(
        &db,
        &id,
        &payload.name,
        &payload.category,
        normalize_photo(payload.photo.as_deref()),
        &payload.location,
        &payload.note,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_item(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_item(&db, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_item_logs(
    item_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<db::ItemLog>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_item_logs(&db, &item_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_item_log(
    item_id: String,
    action: String,
    person: String,
    location: String,
    note: String,
    at: Option<i64>,
    state: State<'_, AppState>,
) -> Result<db::ItemLog, String> {
    if !matches!(action.as_str(), "borrow" | "return" | "move" | "gift") {
        return Err("未知的流转类型".into());
    }
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::add_item_log(
        &db,
        &item_id,
        &action,
        person.trim(),
        location.trim(),
        note.trim(),
        at,
    )
    .map_err(|e| e.to_string())
}

// ========== 个人任务命令 ==========

#[derive(Debug, Deserialize)]
pub struct TaskPayload {
    pub title: String,
    #[serde(default)]
    pub note: String,
    #[serde(default = "default_task_priority")]
    pub priority: i32,
    #[serde(default)]
    pub due_at: Option<i64>,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_task_priority() -> i32 {
    1
}

#[tauri::command]
pub fn get_tasks(state: State<'_, AppState>) -> Result<Vec<db::Task>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::get_tasks(&db).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_task(payload: TaskPayload, state: State<'_, AppState>) -> Result<db::Task, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::create_task(
        &db,
        &payload.title,
        &payload.note,
        payload.priority,
        payload.due_at,
        &payload.tags,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task(
    id: String,
    payload: TaskPayload,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::update_task(
        &db,
        &id,
        &payload.title,
        &payload.note,
        payload.priority,
        payload.due_at,
        &payload.tags,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_task_done(id: String, done: bool, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::set_task_done(&db, &id, done).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_task(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_task(&db, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_subtask(
    task_id: String,
    title: String,
    state: State<'_, AppState>,
) -> Result<db::Subtask, String> {
    if title.trim().is_empty() {
        return Err("子任务内容不能为空".into());
    }
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::add_subtask(&db, &task_id, title.trim()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_subtask_done(
    id: String,
    done: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::set_subtask_done(&db, &id, done).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_subtask(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_subtask(&db, &id).map_err(|e| e.to_string())
}

// ========== 系统命令 ==========

#[tauri::command]
pub fn get_data_dir(state: State<'_, AppState>) -> Result<String, String> {
    Ok(state.data_dir.display().to_string())
}

#[tauri::command]
pub fn open_data_dir(state: State<'_, AppState>) -> Result<(), String> {
    let path = state.data_dir.display().to_string();
    #[cfg(target_os = "windows")]
    std::process::Command::new("explorer")
        .arg(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .arg(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    std::process::Command::new("xdg-open")
        .arg(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ========== 附件（图片）命令 ==========

#[tauri::command]
pub fn save_attachment(
    state: State<'_, AppState>,
    filename: String,
    base64_data: String,
) -> Result<String, String> {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD
        .decode(base64_data.trim())
        .map_err(|e| format!("base64 解码失败: {}", e))?;

    // 只允许常见图片扩展名，防止写入可执行文件
    let ext = std::path::Path::new(&filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .filter(|e| {
            matches!(
                e.as_str(),
                "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp"
            )
        })
        .unwrap_or_else(|| "png".to_string());

    let name = format!("{}.{}", uuid::Uuid::new_v4().simple(), ext);
    let assets_dir = state.data_dir.join("assets");
    std::fs::create_dir_all(&assets_dir).map_err(|e| e.to_string())?;
    std::fs::write(assets_dir.join(&name), &data).map_err(|e| e.to_string())?;
    Ok(format!("assets/{}", name))
}

#[tauri::command]
pub fn read_attachment(state: State<'_, AppState>, rel_path: String) -> Result<String, String> {
    // 路径穿越防护
    if rel_path.contains("..")
        || rel_path.starts_with('/')
        || rel_path.starts_with('\\')
        || rel_path.is_empty()
    {
        return Err("非法的附件路径".into());
    }
    use base64::Engine;
    let full = state.data_dir.join(&rel_path);
    let data = std::fs::read(&full).map_err(|e| e.to_string())?;
    Ok(base64::engine::general_purpose::STANDARD.encode(&data))
}

// 从 Markdown 正文里提取所有 assets/xxx 引用（返回文件名部分）
fn extract_asset_names(content: &str) -> Vec<String> {
    const NEEDLE: &str = "assets/";
    let mut names = Vec::new();
    let mut idx = 0;
    while let Some(pos) = content[idx..].find(NEEDLE) {
        let start = idx + pos + NEEDLE.len();
        let mut end = start;
        for (i, ch) in content[start..].char_indices() {
            if ch.is_whitespace()
                || matches!(ch, ')' | '"' | '\'' | '?' | '#' | '>' | '<' | ']')
            {
                break;
            }
            end = start + i + ch.len_utf8();
        }
        if end > start {
            names.push(content[start..end].to_string());
        }
        idx = end.max(start);
        if idx >= content.len() {
            break;
        }
    }
    names
}

// 清理未被任何未删除笔记引用的图片附件，返回删除的文件数
#[tauri::command]
pub fn cleanup_orphan_assets(state: State<'_, AppState>) -> Result<usize, String> {
    let contents = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db::get_active_note_contents(&db).map_err(|e| e.to_string())?
    };

    let mut referenced = std::collections::HashSet::new();
    for c in &contents {
        for name in extract_asset_names(c) {
            referenced.insert(name);
        }
    }
    // 物品照片同样受保护，避免被当成孤儿附件删掉
    let item_photos = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db::get_active_item_photos(&db).map_err(|e| e.to_string())?
    };
    for p in item_photos {
        if let Some(name) = p.strip_prefix("assets/") {
            referenced.insert(name.to_string());
        }
    }

    let assets_dir = state.data_dir.join("assets");
    if !assets_dir.exists() {
        return Ok(0);
    }

    let mut removed = 0usize;
    for entry in std::fs::read_dir(&assets_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.path().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !referenced.contains(&name) {
            std::fs::remove_file(entry.path()).map_err(|e| e.to_string())?;
            removed += 1;
        }
    }
    Ok(removed)
}

// ========== PDF 导出命令 ==========

// 把前端生成的 PDF（base64）保存到 data/exports/，返回完整路径
#[tauri::command]
pub fn save_pdf(
    state: State<'_, AppState>,
    file_name: String,
    base64_data: String,
) -> Result<String, String> {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD
        .decode(base64_data.trim())
        .map_err(|e| format!("PDF 解码失败: {}", e))?;

    // 去掉文件名里的非法字符
    let safe: String = file_name
        .chars()
        .map(|c| {
            if c.is_control()
                || matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                '_'
            } else {
                c
            }
        })
        .collect();
    let mut safe = safe.trim().to_string();
    if safe.is_empty() {
        safe = "笔记".to_string();
    }
    if !safe.to_lowercase().ends_with(".pdf") {
        safe.push_str(".pdf");
    }

    let dir = state.data_dir.join("exports");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(&safe);
    std::fs::write(&path, &data).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

// 在系统文件管理器中定位文件（仅允许 data 目录内的文件）
#[tauri::command]
pub fn reveal_path(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let full = std::path::PathBuf::from(&path);
    if !full.starts_with(&state.data_dir) {
        return Err("非法的文件路径".into());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // explorer 不按常规命令行规则解析，必须原样传入 /select,"<path>"
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", full.display()))
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .arg("-R")
        .arg(&full)
        .spawn()
        .map_err(|e| e.to_string())?;

    #[cfg(target_os = "linux")]
    std::process::Command::new("xdg-open")
        .arg(full.parent().unwrap_or(&full))
        .spawn()
        .map_err(|e| e.to_string())?;

    Ok(())
}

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

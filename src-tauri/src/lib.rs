mod commands;
mod classify;
mod db;

use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub db: Mutex<db::Database>,
    pub data_dir: std::path::PathBuf,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // 确定数据目录：便携模式用 exe 同级，否则用系统默认
            let data_dir = if cfg!(debug_assertions) {
                std::env::current_dir()?.join("data")
            } else {
                let exe_dir = std::env::current_exe()?
                    .parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .to_path_buf();
                exe_dir.join("data")
            };
            std::fs::create_dir_all(&data_dir)?;

            let db_path = data_dir.join("data.db");
            let db = db::Database::init(&db_path)?;

            // 初始化默认笔记本
            db.init_defaults()?;

            app.manage(AppState {
                db: Mutex::new(db),
                data_dir,
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 笔记本
            commands::get_notebooks,
            commands::create_notebook,
            commands::delete_notebook,
            // 笔记
            commands::get_notes,
            commands::get_note,
            commands::create_note,
            commands::update_note,
            commands::delete_note,
            commands::purge_deleted_notes,
            commands::move_note,
            commands::search_notes,
            // 标签
            commands::get_tags,
            commands::add_tag_to_note,
            commands::remove_tag_from_note,
            // 分类规则
            commands::get_rules,
            commands::create_rule,
            commands::update_rule,
            commands::delete_rule,
            commands::classify_note,
            // 物品流转
            commands::get_items,
            commands::create_item,
            commands::update_item,
            commands::delete_item,
            commands::get_item_logs,
            commands::add_item_log,
            // 个人任务
            commands::get_tasks,
            commands::create_task,
            commands::update_task,
            commands::set_task_done,
            commands::delete_task,
            commands::add_subtask,
            commands::set_subtask_done,
            commands::delete_subtask,
            // 系统
            commands::get_data_dir,
            commands::open_data_dir,
            // 附件
            commands::save_attachment,
            commands::read_attachment,
            commands::cleanup_orphan_assets,
            commands::save_pdf,
            commands::reveal_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

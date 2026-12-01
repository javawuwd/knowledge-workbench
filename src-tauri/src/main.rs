// 发布模式下隐藏 Windows 控制台黑窗口
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    knowledge_workbench_lib::run()
}

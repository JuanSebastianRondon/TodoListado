// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod commands;
mod db;
mod error;
mod models;
mod paths;
mod repository;
mod state;

use std::sync::Arc;

use tauri::Manager;

use crate::repository::SqliteTasks;
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let candidates = paths::candidates(app.handle()).map_err(|e| e.to_string())?;

            let mut last_error = None;
            for path in &candidates {
                match db::open(path) {
                    Ok(conn) => {
                        println!("[db] {}", path.display());
                        app.manage(AppState {
                            repo: Arc::new(SqliteTasks::new(conn)),
                        });
                        return Ok(());
                    }
                    Err(e) => last_error = Some(e),
                }
            }

            Err(last_error
                .map(|e| e.to_string())
                .unwrap_or_else(|| "no hay ruta de base de datos".into())
                .into())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_tasks,
            commands::create_task,
            commands::set_task_completed,
            commands::delete_task
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar la aplicación");
}
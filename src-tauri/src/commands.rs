use tauri::State;

use crate::error::AppError;
use crate::models::{Board, Filter};
use crate::state::AppState;

#[tauri::command]
pub fn list_tasks(filter: Filter, state: State<'_, AppState>) -> Result<Board, AppError> {
    state.repo.board(filter)
}

#[tauri::command]
pub fn create_task(title: String, state: State<'_, AppState>) -> Result<i64, AppError> {
    state.repo.create(&title)
}

#[tauri::command]
pub fn set_task_completed(
    id: i64,
    completed: bool,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    state.repo.set_completed(id, completed)
}

#[tauri::command]
pub fn delete_task(id: i64, state: State<'_, AppState>) -> Result<(), AppError> {
    state.repo.delete(id)
}
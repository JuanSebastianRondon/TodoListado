use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use crate::error::AppError;

pub fn candidates(app: &AppHandle)-> Result<Vec<PathBuf>,AppError>{
    //1. Override explicito(tests, desarrollo, etc)
    if let Ok(custom)= std::env::var("TODO_DB_PATH"){
        return Ok(vec![PathBuf::from(custom)]);
    }

    let mut paths = Vec:: new();

    // 2. Release: primero junto al .exe para la portabilidad
    if !cfg!(debug_assertions){
        if let Some(dir)= std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
        {
            paths.push(dir.join("todolistaddo.db"));
        }
    }

    //3. Siempre: carpeta de datos (para el fallback y el modo dev)
    let data =app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Path(e.to_string()))?;
    std::fs::create_dir_all(&data).map_err(|e| AppError::Path(e.to_string()))?;
    paths.push(data.join("todolistado.db"));

    Ok(paths)
}
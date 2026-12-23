use std::path::Path;

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use meu_fluxo_core::models::{BackupInfo, BackupResult, RestoreResult};
use meu_fluxo_core::services::{backup, commitments};
use meu_fluxo_core::utils::today_local;

use crate::error::{ApiError, ApiResult};
use crate::state::{lock_db, AppState};

#[tauri::command]
pub async fn pick_folder(app: AppHandle) -> ApiResult<Option<String>> {
    let chosen = app.dialog().file().blocking_pick_folder();
    match chosen {
        Some(file_path) => Ok(Some(
            file_path
                .into_path()
                .map_err(|error| ApiError::new(format!("Pasta inválida: {error}")))?
                .to_string_lossy()
                .to_string(),
        )),
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn pick_backup_file(app: AppHandle) -> ApiResult<Option<String>> {
    let chosen = app
        .dialog()
        .file()
        .add_filter("Backup do Meu Fluxo", &["sqlite", "sqlite3", "db"])
        .blocking_pick_file();
    match chosen {
        Some(file_path) => Ok(Some(
            file_path
                .into_path()
                .map_err(|error| ApiError::new(format!("Arquivo inválido: {error}")))?
                .to_string_lossy()
                .to_string(),
        )),
        None => Ok(None),
    }
}

#[tauri::command]
pub fn create_backup(state: State<'_, AppState>, folder: String) -> ApiResult<BackupResult> {
    let folder = folder.trim();
    if folder.is_empty() {
        return Err(ApiError::new("Selecione uma pasta de destino para o backup."));
    }
    let conn = lock_db(&state)?;
    Ok(backup::create(&conn, Path::new(folder), "manual")?)
}

#[tauri::command]
pub fn list_backups(folder: String) -> ApiResult<Vec<BackupInfo>> {
    let folder = folder.trim();
    if folder.is_empty() {
        return Ok(Vec::new());
    }
    Ok(backup::list(Path::new(folder))?)
}

#[tauri::command]
pub fn restore_backup(
    state: State<'_, AppState>,
    app: AppHandle,
    path: String,
) -> ApiResult<RestoreResult> {
    let _ = &app;
    let mut conn = lock_db(&state)?;
    let safety_dir = state.backups_dir.join("pre_restore");
    std::fs::create_dir_all(&safety_dir)?;
    let result = backup::restore(&mut conn, Path::new(&path), &safety_dir)?;
    commitments::ensure_recurrences(&mut conn, today_local())?;
    Ok(result)
}

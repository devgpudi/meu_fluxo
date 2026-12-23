use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use meu_fluxo_core::models::ReportSummary;
use meu_fluxo_core::services::reports;
use meu_fluxo_core::utils::today_local;

use crate::error::{ApiError, ApiResult};
use crate::state::{lock_db, AppState};

#[tauri::command]
pub fn get_report(
    state: State<'_, AppState>,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> ApiResult<ReportSummary> {
    let conn = lock_db(&state)?;
    Ok(reports::summary(&conn, start_date, end_date, today_local())?)
}

#[tauri::command]
pub async fn export_report(
    state: State<'_, AppState>,
    app: AppHandle,
    kind: String,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> ApiResult<Option<String>> {
    let default_name = format!(
        "meu_fluxo_{}_{}_{}.csv",
        kind,
        start_date.format("%Y%m%d"),
        end_date.format("%Y%m%d")
    );
    let chosen = app
        .dialog()
        .file()
        .set_file_name(default_name)
        .add_filter("Arquivo CSV", &["csv"])
        .blocking_save_file();
    let Some(file_path) = chosen else {
        return Ok(None);
    };
    let mut path: PathBuf = file_path
        .into_path()
        .map_err(|error| ApiError::new(format!("Caminho inválido: {error}")))?;
    if path.extension().is_none() {
        path.set_extension("csv");
    }
    let csv = {
        let conn = lock_db(&state)?;
        reports::export_csv(&conn, &kind, start_date, end_date, today_local())?
    };
    fs::write(&path, csv.as_bytes())?;
    Ok(Some(path.to_string_lossy().to_string()))
}

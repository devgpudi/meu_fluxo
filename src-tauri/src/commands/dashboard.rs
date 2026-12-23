use tauri::State;

use meu_fluxo_core::models::{DashboardSummary, TransactionFilter, TransactionView};
use meu_fluxo_core::repositories::transactions;
use meu_fluxo_core::services::{dashboard, reports};
use meu_fluxo_core::utils::today_local;

use crate::error::ApiResult;
use crate::state::{lock_db, AppState};

#[tauri::command]
pub fn get_dashboard(state: State<'_, AppState>, month: String) -> ApiResult<DashboardSummary> {
    let conn = lock_db(&state)?;
    Ok(dashboard::get(&conn, &month, today_local())?)
}

#[tauri::command]
pub fn get_calendar_month(
    state: State<'_, AppState>,
    month: String,
) -> ApiResult<Vec<TransactionView>> {
    let conn = lock_db(&state)?;
    Ok(reports::list_month(&conn, &month, today_local())?)
}

#[tauri::command]
pub fn list_transactions(
    state: State<'_, AppState>,
    filter: TransactionFilter,
) -> ApiResult<Vec<TransactionView>> {
    let conn = lock_db(&state)?;
    Ok(transactions::list_views(&conn, &filter, today_local())?)
}

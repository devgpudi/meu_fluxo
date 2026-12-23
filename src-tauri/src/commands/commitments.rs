use chrono::NaiveDate;
use tauri::State;

use meu_fluxo_core::models::{CommitmentInput, TransactionView};
use meu_fluxo_core::repositories::transactions;
use meu_fluxo_core::services::commitments;
use meu_fluxo_core::utils::today_local;

use crate::error::{ApiError, ApiResult};
use crate::state::{lock_db, AppState};

#[tauri::command]
pub fn create_commitment(
    state: State<'_, AppState>,
    input: CommitmentInput,
) -> ApiResult<TransactionView> {
    let mut conn = lock_db(&state)?;
    let today = today_local();
    let id = commitments::create(&mut conn, &input, today)?;
    Ok(transactions::get_view(&conn, id, today)?)
}

#[tauri::command]
pub fn get_commitment(state: State<'_, AppState>, transaction_id: i64) -> ApiResult<TransactionView> {
    let conn = lock_db(&state)?;
    Ok(transactions::get_view(&conn, transaction_id, today_local())?)
}

#[tauri::command]
pub fn update_commitment(
    state: State<'_, AppState>,
    transaction_id: i64,
    scope: String,
    input: CommitmentInput,
) -> ApiResult<TransactionView> {
    let mut conn = lock_db(&state)?;
    let today = today_local();
    match scope.as_str() {
        "single" => Ok(commitments::update_single(&mut conn, transaction_id, &input, today)?),
        "series" => Ok(commitments::update_series(&mut conn, transaction_id, &input, today)?),
        other => Err(ApiError::new(format!(
            "Escopo de edição inválido: {other}"
        ))),
    }
}

#[tauri::command]
pub fn delete_commitment(
    state: State<'_, AppState>,
    transaction_id: i64,
    scope: Option<String>,
) -> ApiResult<()> {
    let mut conn = lock_db(&state)?;
    match scope.as_deref().unwrap_or("single") {
        "single" => commitments::delete_single(&mut conn, transaction_id)?,
        "series" => commitments::delete_series(&mut conn, transaction_id)?,
        other => {
            return Err(ApiError::new(format!(
                "Escopo de exclusão inválido: {other}"
            )))
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_commitment_done(
    state: State<'_, AppState>,
    transaction_id: i64,
    done: bool,
    effective_date: Option<NaiveDate>,
) -> ApiResult<TransactionView> {
    let mut conn = lock_db(&state)?;
    let today = today_local();
    Ok(commitments::set_done(
        &mut conn,
        transaction_id,
        done,
        effective_date,
        today,
    )?)
}

#[tauri::command]
pub fn cancel_recurrence(state: State<'_, AppState>, transaction_id: i64) -> ApiResult<()> {
    let mut conn = lock_db(&state)?;
    commitments::cancel_recurrence(&mut conn, transaction_id, today_local())?;
    Ok(())
}

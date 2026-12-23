use chrono::Local;
use tauri::{AppHandle, State};

use meu_fluxo_core::models::PendingReminder;
use meu_fluxo_core::services::notifications as notification_service;

use crate::error::ApiResult;
use crate::state::{lock_db, AppState};

#[tauri::command]
pub fn list_pending_reminders(state: State<'_, AppState>) -> ApiResult<Vec<PendingReminder>> {
    let conn = lock_db(&state)?;
    Ok(notification_service::pending_acknowledgements(
        &conn,
        Local::now().timestamp(),
    )?)
}

#[tauri::command]
pub fn acknowledge_reminder(
    app: AppHandle,
    state: State<'_, AppState>,
    reminder_id: i64,
) -> ApiResult<()> {
    let conn = lock_db(&state)?;
    notification_service::acknowledge(&conn, reminder_id)?;
    drop(conn);
    crate::notifications::sync_acknowledgement_window(&app);
    Ok(())
}

#[tauri::command]
pub fn snooze_reminder(
    app: AppHandle,
    state: State<'_, AppState>,
    reminder_id: i64,
    minutes: u32,
) -> ApiResult<()> {
    let minutes = minutes.clamp(1, 24 * 60) as i64;
    let until = Local::now().timestamp() + minutes * 60;
    let conn = lock_db(&state)?;
    notification_service::snooze(&conn, reminder_id, until)?;
    drop(conn);
    crate::notifications::sync_acknowledgement_window(&app);
    Ok(())
}

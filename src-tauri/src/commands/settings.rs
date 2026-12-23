use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_notification::NotificationExt;

use meu_fluxo_core::models::AppSettings;
use meu_fluxo_core::services::settings as settings_service;

use crate::error::{ApiError, ApiResult};
use crate::state::{lock_db, AppState};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataInfo {
    pub version: String,
    pub db_path: String,
    pub data_dir: String,
    pub backups_dir: String,
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> ApiResult<AppSettings> {
    let conn = lock_db(&state)?;
    Ok(settings_service::load(&conn)?)
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut settings: AppSettings,
) -> ApiResult<AppSettings> {
    let conn = lock_db(&state)?;
    let current = settings_service::load(&conn)?;
    settings.last_auto_backup = current.last_auto_backup;
    let saved = settings_service::save(&conn, &settings)?;
    let ack_disabled =
        current.reminder_acknowledgement && !saved.reminder_acknowledgement;
    let reminders_disabled = current.reminders_enabled && !saved.reminders_enabled;
    if ack_disabled || reminders_disabled {
        meu_fluxo_core::services::notifications::acknowledge_all_pending(&conn)?;
    }
    drop(conn);
    crate::notifications::sync_acknowledgement_window(&app);
    Ok(saved)
}

#[tauri::command]
pub fn send_test_notification(app: AppHandle, state: State<'_, AppState>) -> ApiResult<()> {
    app.notification()
        .builder()
        .title("Meu Fluxo")
        .body("Notificações locais configuradas com sucesso. Nenhum dado sai do seu computador.")
        .show()
        .map_err(|error| ApiError::new(format!("Não foi possível exibir a notificação: {error}")))?;

    let sound_enabled = {
        let conn = lock_db(&state)?;
        settings_service::load(&conn)?.notification_sound
    };
    if sound_enabled {
        crate::sound::play_notification_chime();
    }
    Ok(())
}

#[tauri::command]
pub fn play_notification_sound() -> ApiResult<()> {
    crate::sound::play_notification_chime();
    Ok(())
}

#[tauri::command]
pub fn get_data_info(app: AppHandle, state: State<'_, AppState>) -> ApiResult<DataInfo> {
    let package_info = app.package_info();
    Ok(DataInfo {
        version: package_info.version.to_string(),
        db_path: state.db_path.to_string_lossy().to_string(),
        data_dir: state.data_dir.to_string_lossy().to_string(),
        backups_dir: state.backups_dir.to_string_lossy().to_string(),
    })
}

#[tauri::command]
pub fn quit_app(app: AppHandle, state: State<'_, AppState>) -> ApiResult<()> {
    state.quitting.store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub fn hide_main_window(app: AppHandle) -> ApiResult<()> {
    if let Some(window) = app.get_webview_window("main") {
        window
            .hide()
            .map_err(|error| ApiError::new(format!("Não foi possível ocultar a janela: {error}")))?;
    }
    Ok(())
}

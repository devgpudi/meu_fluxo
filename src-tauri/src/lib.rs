mod commands;
mod error;
mod notifications;
mod sound;
mod state;
mod tray;

use std::fs;
use std::sync::atomic::Ordering;

use tauri::Manager;

use meu_fluxo_core::db;
use meu_fluxo_core::services::{commitments, settings as settings_service};
use meu_fluxo_core::utils::today_local;

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::dashboard::get_dashboard,
            commands::dashboard::get_calendar_month,
            commands::dashboard::list_transactions,
            commands::commitments::create_commitment,
            commands::commitments::get_commitment,
            commands::commitments::update_commitment,
            commands::commitments::delete_commitment,
            commands::commitments::set_commitment_done,
            commands::commitments::cancel_recurrence,
            commands::categories::list_categories,
            commands::categories::create_category,
            commands::categories::update_category,
            commands::categories::delete_category,
            commands::reports::get_report,
            commands::reports::export_report,
            commands::backup::pick_folder,
            commands::backup::pick_backup_file,
            commands::backup::create_backup,
            commands::backup::list_backups,
            commands::backup::restore_backup,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::send_test_notification,
            commands::settings::play_notification_sound,
            commands::notifications::list_pending_reminders,
            commands::notifications::acknowledge_reminder,
            commands::notifications::snooze_reminder,
            commands::settings::get_data_info,
            commands::settings::quit_app,
            commands::settings::hide_main_window,
        ])
        .setup(|app| {
            let app_handle = app.handle().clone();
            let data_dir = app.path().app_data_dir()?;
            let backups_dir = data_dir.join("backups");
            let db_path = data_dir.join("meu_fluxo.sqlite3");
            fs::create_dir_all(&data_dir)?;
            fs::create_dir_all(&backups_dir)?;

            let mut conn = db::open(&db_path)?;
            commitments::ensure_recurrences(&mut conn, today_local())?;

            let state = AppState::new(conn, db_path, data_dir, backups_dir);
            app.manage(state);

            tray::setup(&app_handle)?;
            notifications::spawn_scheduler(app_handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "ack" {
                    api.prevent_close();
                    notifications::handle_ack_window_close(window.app_handle());
                    return;
                }
                let app = window.app_handle();
                let state = app.state::<AppState>();
                if state.quitting.load(Ordering::SeqCst) {
                    return;
                }
                let run_in_background = state
                    .db
                    .lock()
                    .ok()
                    .and_then(|conn| settings_service::load(&conn).ok())
                    .map(|settings| settings.run_in_background)
                    .unwrap_or(true);
                if run_in_background {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Meu Fluxo");
}

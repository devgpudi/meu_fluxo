use std::time::Duration;

use chrono::Local;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_notification::NotificationExt;

use meu_fluxo_core::models::ReminderNotification;
use meu_fluxo_core::services::{backup, commitments, notifications as notification_service, settings};
use meu_fluxo_core::utils::today_local;

use crate::sound;
use crate::state::AppState;

const INTERVAL_SECONDS: u64 = 60;
const ACK_WINDOW_LABEL: &str = "ack";
const ACK_EVENT: &str = "meu-fluxo:ack-updated";
const SNOOZE_MINUTES: i64 = 10;

pub fn spawn_scheduler(app: AppHandle) {
    let result = std::thread::Builder::new()
        .name("meu-fluxo-agendador".to_string())
        .spawn(move || loop {
            run_cycle(&app);
            std::thread::sleep(Duration::from_secs(INTERVAL_SECONDS));
        });
    if let Err(error) = result {
        eprintln!("Não foi possível iniciar o agendador local: {error}");
    }
}

fn run_cycle(app: &AppHandle) {
    let today = today_local();
    let state = app.state::<AppState>();

    let (due, sound_enabled): (Vec<ReminderNotification>, bool) = {
        let mut conn = match state.db.lock() {
            Ok(conn) => conn,
            Err(_) => return,
        };

        if let Err(error) = commitments::ensure_recurrences(&mut conn, today) {
            eprintln!("Falha ao gerar recorrências: {error}");
        }

        let reminders = match notification_service::take_due(&conn, today) {
            Ok(reminders) => reminders,
            Err(error) => {
                eprintln!("Falha ao verificar lembretes: {error}");
                Vec::new()
            }
        };

        let sound_enabled = match settings::load(&conn) {
            Ok(app_settings) => {
                if let Err(error) = backup::maybe_auto_backup(&conn, &app_settings, today) {
                    eprintln!("Falha no backup automático: {error}");
                }
                app_settings.notification_sound
            }
            Err(error) => {
                eprintln!("Falha ao carregar configurações: {error}");
                true
            }
        };

        (reminders, sound_enabled)
    };

    let has_due_reminders = !due.is_empty();
    for reminder in due {
        if let Err(error) = app
            .notification()
            .builder()
            .title(reminder.title)
            .body(reminder.body)
            .show()
        {
            eprintln!("Falha ao exibir notificação local: {error}");
        }
    }

    if has_due_reminders && sound_enabled {
        sound::play_notification_chime();
    }

    sync_acknowledgement_window(app);
}

/// Mantém a janela de ciência sincronizada com os lembretes pendentes.
pub fn sync_acknowledgement_window(app: &AppHandle) {
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        sync_acknowledgement_window_on_main(&app);
    });
}

fn sync_acknowledgement_window_on_main(app: &AppHandle) {
    let state = app.state::<AppState>();
    let ack_enabled;
    let has_pending;

    {
        let conn = match state.db.lock() {
            Ok(conn) => conn,
            Err(_) => return,
        };
        let app_settings = match settings::load(&conn) {
            Ok(settings) => settings,
            Err(error) => {
                eprintln!("Falha ao carregar configurações: {error}");
                return;
            }
        };
        ack_enabled = app_settings.reminders_enabled && app_settings.reminder_acknowledgement;
        has_pending = if ack_enabled {
            match notification_service::pending_acknowledgements(&conn, Local::now().timestamp()) {
                Ok(items) => !items.is_empty(),
                Err(error) => {
                    eprintln!("Falha ao listar lembretes pendentes: {error}");
                    return;
                }
            }
        } else {
            false
        };
    }

    if !ack_enabled || !has_pending {
        if let Some(window) = app.get_webview_window(ACK_WINDOW_LABEL) {
            let _ = window.hide();
        }
        return;
    }

    if let Some(window) = app.get_webview_window(ACK_WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        let _ = window.emit(ACK_EVENT, ());
        return;
    }

    if let Err(error) = build_ack_window(app) {
        eprintln!("Falha ao abrir a janela de confirmação: {error}");
    }
}

fn build_ack_window(app: &AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    let window = WebviewWindowBuilder::new(
        app,
        ACK_WINDOW_LABEL,
        WebviewUrl::App("ack.html".into()),
    )
    .title("Meu Fluxo · Confirmação de vencimento")
    .inner_size(470.0, 560.0)
    .min_inner_size(400.0, 360.0)
    .resizable(false)
    .maximizable(false)
    .always_on_top(true)
    .center()
    .build()?;
    let _ = window.show();
    let _ = window.set_focus();
    Ok(window)
}

/// Fechar a janela de ciência não confirma o lembrete: ele é adiado por 10 minutos.
pub fn handle_ack_window_close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(ACK_WINDOW_LABEL) {
        let _ = window.hide();
    }
    let state = app.state::<AppState>();
    let conn = match state.db.lock() {
        Ok(conn) => conn,
        Err(_) => return,
    };
    let now = Local::now().timestamp();
    let until = now + SNOOZE_MINUTES * 60;
    if let Err(error) = notification_service::snooze_due(&conn, now, until) {
        eprintln!("Falha ao adiar lembretes pendentes: {error}");
    }
    drop(conn);
}

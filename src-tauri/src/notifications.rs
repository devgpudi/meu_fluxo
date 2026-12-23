use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use meu_fluxo_core::models::ReminderNotification;
use meu_fluxo_core::services::{backup, commitments, notifications as notification_service, settings};
use meu_fluxo_core::utils::today_local;

use crate::state::AppState;

const INTERVAL_SECONDS: u64 = 60;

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

    let due: Vec<ReminderNotification> = {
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

        match settings::load(&conn) {
            Ok(app_settings) => {
                if let Err(error) = backup::maybe_auto_backup(&conn, &app_settings, today) {
                    eprintln!("Falha no backup automático: {error}");
                }
            }
            Err(error) => eprintln!("Falha ao carregar configurações: {error}"),
        }

        reminders
    };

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
}

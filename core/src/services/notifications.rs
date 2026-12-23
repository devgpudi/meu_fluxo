use chrono::NaiveDate;
use rusqlite::Connection;

use crate::error::Result;
use crate::models::{PendingReminder, ReminderNotification};
use crate::repositories::{notifications, settings};

/// Retorna os lembretes devidos hoje. Se os lembretes globais estiverem desativados,
/// nada é reservado nem disparado. Quando a confirmação de ciência está desligada,
/// o lembrete já é registrado como ciente.
pub fn take_due(conn: &Connection, today: NaiveDate) -> Result<Vec<ReminderNotification>> {
    let app_settings = settings::load(conn)?;
    if !app_settings.reminders_enabled {
        return Ok(Vec::new());
    }
    notifications::take_due_reminders(conn, today, !app_settings.reminder_acknowledgement)
}

pub fn pending_acknowledgements(
    conn: &Connection,
    now_epoch: i64,
) -> Result<Vec<PendingReminder>> {
    notifications::list_pending_acknowledgements(conn, now_epoch)
}

pub fn acknowledge(conn: &Connection, reminder_id: i64) -> Result<()> {
    notifications::acknowledge_reminder(conn, reminder_id)
}

pub fn acknowledge_all_pending(conn: &Connection) -> Result<()> {
    notifications::acknowledge_all_pending(conn)
}

pub fn snooze(conn: &Connection, reminder_id: i64, until_epoch: i64) -> Result<()> {
    notifications::snooze_reminder(conn, reminder_id, until_epoch)
}

pub fn snooze_due(conn: &Connection, now_epoch: i64, until_epoch: i64) -> Result<()> {
    notifications::snooze_due_acknowledgements(conn, now_epoch, until_epoch)
}

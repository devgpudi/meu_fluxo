use chrono::NaiveDate;
use rusqlite::Connection;

use crate::error::Result;
use crate::models::ReminderNotification;
use crate::repositories::{notifications, settings};

/// Retorna os lembretes devidos hoje. Se os lembretes globais estiverem desativados,
/// nada é reservado nem disparado.
pub fn take_due(conn: &Connection, today: NaiveDate) -> Result<Vec<ReminderNotification>> {
    let app_settings = settings::load(conn)?;
    if !app_settings.reminders_enabled {
        return Ok(Vec::new());
    }
    notifications::take_due_reminders(conn, today)
}

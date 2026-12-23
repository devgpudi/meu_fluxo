use std::collections::HashMap;

use rusqlite::{params, Connection};

use crate::error::{CoreError, Result};
use crate::models::AppSettings;
use crate::utils::now_iso;

pub fn get_all(conn: &Connection) -> Result<HashMap<String, String>> {
    let mut stmt = conn.prepare("SELECT key, value FROM application_settings")?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    let mut map = HashMap::new();
    for row in rows {
        let (key, value) = row?;
        map.insert(key, value);
    }
    Ok(map)
}

pub fn get(conn: &Connection, key: &str) -> Result<Option<String>> {
    let mut stmt = conn.prepare("SELECT value FROM application_settings WHERE key = ?1")?;
    let mut rows = stmt.query([key])?;
    if let Some(row) = rows.next()? {
        Ok(Some(row.get(0)?))
    } else {
        Ok(None)
    }
}

pub fn set(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO application_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        params![key, value, now_iso()],
    )?;
    Ok(())
}

pub fn load(conn: &Connection) -> Result<AppSettings> {
    let values = get_all(conn)?;
    let defaults = AppSettings::default();
    Ok(AppSettings {
        theme: values
            .get("theme")
            .cloned()
            .unwrap_or_else(|| defaults.theme.clone()),
        reminders_enabled: parse_bool(&values, "reminders_enabled", defaults.reminders_enabled),
        notification_sound: parse_bool(
            &values,
            "notification_sound",
            defaults.notification_sound,
        ),
        reminder_acknowledgement: parse_bool(
            &values,
            "reminder_acknowledgement",
            defaults.reminder_acknowledgement,
        ),
        run_in_background: parse_bool(&values, "run_in_background", defaults.run_in_background),
        auto_backup_enabled: parse_bool(
            &values,
            "auto_backup_enabled",
            defaults.auto_backup_enabled,
        ),
        backup_folder: values
            .get("backup_folder")
            .cloned()
            .unwrap_or_else(|| defaults.backup_folder.clone()),
        backup_keep: values
            .get("backup_keep")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(defaults.backup_keep)
            .clamp(1, 100),
        last_auto_backup: values
            .get("last_auto_backup")
            .cloned()
            .unwrap_or_default(),
    })
}

pub fn save(conn: &Connection, settings: &AppSettings) -> Result<AppSettings> {
    if settings.theme != "light" && settings.theme != "dark" {
        return Err(CoreError::validation("Tema inválido."));
    }
    if !(1..=100).contains(&settings.backup_keep) {
        return Err(CoreError::validation(
            "A retenção de backups deve ficar entre 1 e 100 arquivos.",
        ));
    }
    set(conn, "theme", &settings.theme)?;
    set(
        conn,
        "reminders_enabled",
        if settings.reminders_enabled { "true" } else { "false" },
    )?;
    set(
        conn,
        "notification_sound",
        if settings.notification_sound { "true" } else { "false" },
    )?;
    set(
        conn,
        "reminder_acknowledgement",
        if settings.reminder_acknowledgement { "true" } else { "false" },
    )?;
    set(
        conn,
        "run_in_background",
        if settings.run_in_background { "true" } else { "false" },
    )?;
    set(
        conn,
        "auto_backup_enabled",
        if settings.auto_backup_enabled { "true" } else { "false" },
    )?;
    set(conn, "backup_folder", &settings.backup_folder)?;
    set(conn, "backup_keep", &settings.backup_keep.to_string())?;
    set(conn, "last_auto_backup", &settings.last_auto_backup)?;
    load(conn)
}

fn parse_bool(values: &HashMap<String, String>, key: &str, default: bool) -> bool {
    values
        .get(key)
        .map(|value| value == "true" || value == "1")
        .unwrap_or(default)
}

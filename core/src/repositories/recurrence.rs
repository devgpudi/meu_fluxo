use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::{CoreError, Result};
use crate::models::{CommitmentType, RecurrenceFrequency, RecurrenceRule};
use crate::utils::{date_to_iso, now_iso, parse_days, parse_iso_date, join_days};

fn parse_date(value: &str, column: usize) -> rusqlite::Result<NaiveDate> {
    parse_iso_date(value).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            column,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}

fn map_rule(row: &Row<'_>) -> rusqlite::Result<RecurrenceRule> {
    let type_raw: String = row.get("type")?;
    let commitment_type = CommitmentType::parse(&type_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let frequency_raw: String = row.get("frequency")?;
    let frequency = RecurrenceFrequency::parse(&frequency_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            7,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })?;
    let start_date_raw: String = row.get("start_date")?;
    let end_date_raw: Option<String> = row.get("end_date")?;
    let reminder_days_raw: String = row.get("reminder_days")?;
    Ok(RecurrenceRule {
        id: row.get("id")?,
        commitment_type,
        description: row.get("description")?,
        amount_cents: row.get("amount_cents")?,
        category_id: row.get("category_id")?,
        notes: row.get("notes")?,
        frequency,
        start_date: parse_date(&start_date_raw, 8)?,
        end_date: match end_date_raw {
            Some(value) => Some(parse_date(&value, 9)?),
            None => None,
        },
        reminders_enabled: row.get::<_, i64>("reminders_enabled")? != 0,
        reminder_days: parse_days(&reminder_days_raw),
        active: row.get::<_, i64>("active")? != 0,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

pub fn create(conn: &Connection, rule: &RecurrenceRule) -> Result<i64> {
    let now = now_iso();
    conn.execute(
        "INSERT INTO recurrence_rules
            (type, description, amount_cents, category_id, notes, frequency, start_date, end_date,
             reminders_enabled, reminder_days, active, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            rule.commitment_type.as_str(),
            rule.description,
            rule.amount_cents,
            rule.category_id,
            rule.notes,
            rule.frequency.as_str(),
            date_to_iso(rule.start_date),
            rule.end_date.map(date_to_iso),
            rule.reminders_enabled as i64,
            join_days(&rule.reminder_days),
            rule.active as i64,
            now,
            now,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get(conn: &Connection, id: i64) -> Result<RecurrenceRule> {
    conn.query_row(
        "SELECT id, type, description, amount_cents, category_id, notes, frequency, start_date,
                end_date, reminders_enabled, reminder_days, active, created_at, updated_at
         FROM recurrence_rules WHERE id = ?1",
        [id],
        map_rule,
    )
    .optional()?
    .ok_or_else(|| CoreError::not_found("Regra de recorrência não encontrada."))
}

pub fn update(conn: &Connection, rule: &RecurrenceRule) -> Result<()> {
    get(conn, rule.id)?;
    conn.execute(
        "UPDATE recurrence_rules SET
            type = ?1, description = ?2, amount_cents = ?3, category_id = ?4, notes = ?5,
            frequency = ?6, start_date = ?7, end_date = ?8, reminders_enabled = ?9,
            reminder_days = ?10, active = ?11, updated_at = ?12
         WHERE id = ?13",
        params![
            rule.commitment_type.as_str(),
            rule.description,
            rule.amount_cents,
            rule.category_id,
            rule.notes,
            rule.frequency.as_str(),
            date_to_iso(rule.start_date),
            rule.end_date.map(date_to_iso),
            rule.reminders_enabled as i64,
            join_days(&rule.reminder_days),
            rule.active as i64,
            now_iso(),
            rule.id,
        ],
    )?;
    Ok(())
}

pub fn set_active(conn: &Connection, id: i64, active: bool) -> Result<()> {
    conn.execute(
        "UPDATE recurrence_rules SET active = ?1, updated_at = ?2 WHERE id = ?3",
        params![active as i64, now_iso(), id],
    )?;
    Ok(())
}

pub fn list_active(conn: &Connection) -> Result<Vec<RecurrenceRule>> {
    let mut stmt = conn.prepare(
        "SELECT id, type, description, amount_cents, category_id, notes, frequency, start_date,
                end_date, reminders_enabled, reminder_days, active, created_at, updated_at
         FROM recurrence_rules WHERE active = 1 ORDER BY id",
    )?;
    let rows = stmt.query_map([], map_rule)?;
    let mut rules = Vec::new();
    for row in rows {
        rules.push(row?);
    }
    Ok(rules)
}

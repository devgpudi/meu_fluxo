use chrono::NaiveDate;
use rusqlite::Connection;

use crate::error::Result;
use crate::models::{RecurrenceFrequency, RecurrenceRule};
use crate::repositories::{recurrence, transactions};
use crate::utils::{add_months_clamped, add_years_clamped};

pub const MONTHLY_HORIZON_MONTHS: i32 = 24;
pub const YEARLY_HORIZON_YEARS: i32 = 10;
const MAX_OCCURRENCES: i32 = 1000;

pub fn horizon_end(frequency: RecurrenceFrequency, today: NaiveDate) -> NaiveDate {
    match frequency {
        RecurrenceFrequency::Monthly => add_months_clamped(today, MONTHLY_HORIZON_MONTHS),
        RecurrenceFrequency::Yearly => add_years_clamped(today, YEARLY_HORIZON_YEARS),
    }
}

pub fn occurrence_date(
    start: NaiveDate,
    frequency: RecurrenceFrequency,
    index: i32,
) -> NaiveDate {
    match frequency {
        RecurrenceFrequency::Monthly => add_months_clamped(start, index),
        RecurrenceFrequency::Yearly => add_years_clamped(start, index),
    }
}

/// Gera as ocorrências de uma regra até o horizonte local. A operação é idempotente.
pub fn generate_occurrences(
    conn: &Connection,
    rule: &RecurrenceRule,
    today: NaiveDate,
    not_before: Option<NaiveDate>,
) -> Result<Vec<i64>> {
    let horizon = horizon_end(rule.frequency, today).max(rule.start_date);
    let mut inserted = Vec::new();
    let mut index = 0_i32;
    loop {
        if index > MAX_OCCURRENCES {
            break;
        }
        let date = occurrence_date(rule.start_date, rule.frequency, index);
        if date > horizon {
            break;
        }
        if let Some(end_date) = rule.end_date {
            if date > end_date {
                break;
            }
        }
        let should_insert = not_before.map(|limit| date >= limit).unwrap_or(true);
        if should_insert {
            let new = transactions::NewTransaction {
                commitment_type: rule.commitment_type,
                description: &rule.description,
                amount_cents: rule.amount_cents,
                category_id: rule.category_id,
                due_date: date,
                notes: &rule.notes,
                recurrence_id: Some(rule.id),
                occurrence_date: Some(date),
                is_exception: false,
            };
            if let Some(id) = transactions::insert_occurrence(conn, &new)? {
                transactions::set_reminder_settings(
                    conn,
                    id,
                    rule.reminders_enabled,
                    &rule.reminder_days,
                )?;
                inserted.push(id);
            }
        }
        index += 1;
    }
    Ok(inserted)
}

pub fn ensure_all(conn: &mut Connection, today: NaiveDate) -> Result<usize> {
    let rules = recurrence::list_active(conn)?;
    let tx = conn.transaction()?;
    let mut count = 0;
    for rule in rules {
        count += generate_occurrences(&tx, &rule, today, None)?.len();
    }
    tx.commit()?;
    Ok(count)
}

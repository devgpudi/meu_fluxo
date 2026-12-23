use chrono::NaiveDate;
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};

use crate::error::{CoreError, Result};
use crate::models::{
    CommitmentType, DisplayStatus, RecurrenceFrequency, ReminderSettings, StatusFilter, Transaction,
    TransactionFilter, TransactionStatus, TransactionView,
};
use crate::utils::{date_to_iso, now_iso, parse_days, parse_iso_date};

pub const DEFAULT_LIMIT: u32 = 10_000;

const VIEW_SELECT: &str = "SELECT t.id, t.type, t.description, t.amount_cents, t.category_id,
        t.due_date, t.status, t.effective_date, t.notes, t.recurrence_id, t.occurrence_date,
        t.is_exception, t.created_at, t.updated_at,
        c.name AS category_name, c.color AS category_color,
        ns.enabled AS reminder_enabled, ns.days_before AS reminder_days,
        rr.frequency AS recurrence_frequency, rr.end_date AS recurrence_end_date
    FROM transactions t
    LEFT JOIN categories c ON c.id = t.category_id
    LEFT JOIN notification_settings ns ON ns.transaction_id = t.id
    LEFT JOIN recurrence_rules rr ON rr.id = t.recurrence_id";

fn parse_date(value: &str, column: usize) -> rusqlite::Result<NaiveDate> {
    parse_iso_date(value).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            column,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}

fn map_transaction(row: &Row<'_>) -> rusqlite::Result<Transaction> {
    let type_raw: String = row.get("type")?;
    let commitment_type = CommitmentType::parse(&type_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let status_raw: String = row.get("status")?;
    let status = TransactionStatus::parse(&status_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let due_date_raw: String = row.get("due_date")?;
    let effective_date_raw: Option<String> = row.get("effective_date")?;
    let occurrence_date_raw: Option<String> = row.get("occurrence_date")?;
    Ok(Transaction {
        id: row.get("id")?,
        commitment_type,
        description: row.get("description")?,
        amount_cents: row.get("amount_cents")?,
        category_id: row.get("category_id")?,
        due_date: parse_date(&due_date_raw, 5)?,
        status,
        effective_date: match effective_date_raw {
            Some(value) => Some(parse_date(&value, 7)?),
            None => None,
        },
        notes: row.get("notes")?,
        recurrence_id: row.get("recurrence_id")?,
        occurrence_date: match occurrence_date_raw {
            Some(value) => Some(parse_date(&value, 10)?),
            None => None,
        },
        is_exception: row.get::<_, i64>("is_exception")? != 0,
        deleted_at: row.get("deleted_at")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

fn map_view(row: &Row<'_>, today: NaiveDate) -> rusqlite::Result<TransactionView> {
    let type_raw: String = row.get("type")?;
    let commitment_type = CommitmentType::parse(&type_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let status_raw: String = row.get("status")?;
    let status = TransactionStatus::parse(&status_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let due_date_raw: String = row.get("due_date")?;
    let due_date = parse_date(&due_date_raw, 5)?;
    let effective_date_raw: Option<String> = row.get("effective_date")?;
    let occurrence_date_raw: Option<String> = row.get("occurrence_date")?;
    let display_status = match status {
        TransactionStatus::Done => DisplayStatus::Done,
        TransactionStatus::Pending if due_date < today => DisplayStatus::Overdue,
        TransactionStatus::Pending => DisplayStatus::Pending,
    };
    let reminder_enabled = row
        .get::<_, Option<i64>>("reminder_enabled")?
        .unwrap_or(0)
        != 0;
    let reminder_days_raw: Option<String> = row.get("reminder_days")?;
    let recurrence_frequency_raw: Option<String> = row.get("recurrence_frequency")?;
    let recurrence_frequency = match recurrence_frequency_raw {
        Some(value) => Some(RecurrenceFrequency::parse(&value).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                19,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?),
        None => None,
    };
    let recurrence_id: Option<i64> = row.get("recurrence_id")?;
    let recurrence_end_date_raw: Option<String> = row.get("recurrence_end_date")?;
    Ok(TransactionView {
        id: row.get("id")?,
        commitment_type,
        description: row.get("description")?,
        amount_cents: row.get("amount_cents")?,
        category_id: row.get("category_id")?,
        category_name: row.get("category_name")?,
        category_color: row.get("category_color")?,
        due_date,
        status,
        display_status,
        effective_date: match effective_date_raw {
            Some(value) => Some(parse_date(&value, 7)?),
            None => None,
        },
        notes: row.get("notes")?,
        recurrence_id,
        occurrence_date: match occurrence_date_raw {
            Some(value) => Some(parse_date(&value, 10)?),
            None => None,
        },
        is_exception: row.get::<_, i64>("is_exception")? != 0,
        is_recurring: recurrence_id.is_some(),
        recurrence_frequency,
        recurrence_end_date: match recurrence_end_date_raw {
            Some(value) => Some(parse_date(&value, 20)?),
            None => None,
        },
        reminder_enabled,
        reminder_days: reminder_days_raw.map(|value| parse_days(&value)).unwrap_or_default(),
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

pub struct NewTransaction<'a> {
    pub commitment_type: CommitmentType,
    pub description: &'a str,
    pub amount_cents: i64,
    pub category_id: Option<i64>,
    pub due_date: NaiveDate,
    pub notes: &'a str,
    pub recurrence_id: Option<i64>,
    pub occurrence_date: Option<NaiveDate>,
    pub is_exception: bool,
}

pub fn insert_single(conn: &Connection, new: &NewTransaction<'_>) -> Result<i64> {
    let now = now_iso();
    conn.execute(
        "INSERT INTO transactions
            (type, description, amount_cents, category_id, due_date, status, notes, recurrence_id,
             occurrence_date, is_exception, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'pending', ?6, NULL, NULL, ?7, ?8, ?8)",
        params![
            new.commitment_type.as_str(),
            new.description,
            new.amount_cents,
            new.category_id,
            date_to_iso(new.due_date),
            new.notes,
            new.is_exception as i64,
            now,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Insere uma ocorrência de série. O índice único garante idempotência e impede duplicidade.
pub fn insert_occurrence(conn: &Connection, new: &NewTransaction<'_>) -> Result<Option<i64>> {
    let now = now_iso();
    let changed = conn.execute(
        "INSERT OR IGNORE INTO transactions
            (type, description, amount_cents, category_id, due_date, status, notes, recurrence_id,
             occurrence_date, is_exception, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'pending', ?6, ?7, ?8, ?9, ?10, ?10)",
        params![
            new.commitment_type.as_str(),
            new.description,
            new.amount_cents,
            new.category_id,
            date_to_iso(new.due_date),
            new.notes,
            new.recurrence_id,
            new.occurrence_date.map(date_to_iso),
            new.is_exception as i64,
            now,
        ],
    )?;
    if changed == 1 {
        Ok(Some(conn.last_insert_rowid()))
    } else {
        Ok(None)
    }
}

pub fn get(conn: &Connection, id: i64) -> Result<Transaction> {
    conn.query_row(
        "SELECT id, type, description, amount_cents, category_id, due_date, status, effective_date,
                notes, recurrence_id, occurrence_date, is_exception, deleted_at, created_at, updated_at
         FROM transactions WHERE id = ?1 AND deleted_at IS NULL",
        [id],
        map_transaction,
    )
    .optional()?
    .ok_or_else(|| CoreError::not_found("Compromisso não encontrado."))
}

pub fn get_any(conn: &Connection, id: i64) -> Result<Transaction> {
    conn.query_row(
        "SELECT id, type, description, amount_cents, category_id, due_date, status, effective_date,
                notes, recurrence_id, occurrence_date, is_exception, deleted_at, created_at, updated_at
         FROM transactions WHERE id = ?1",
        [id],
        map_transaction,
    )
    .optional()?
    .ok_or_else(|| CoreError::not_found("Compromisso não encontrado."))
}

pub fn list_views(
    conn: &Connection,
    filter: &TransactionFilter,
    today: NaiveDate,
) -> Result<Vec<TransactionView>> {
    let mut sql = format!("{VIEW_SELECT} WHERE t.deleted_at IS NULL");
    let mut values: Vec<Value> = Vec::new();

    if let Some(commitment_type) = filter.commitment_type {
        sql.push_str(" AND t.type = ?");
        values.push(Value::Text(commitment_type.as_str().to_string()));
    }
    if let Some(category_id) = filter.category_id {
        sql.push_str(" AND t.category_id = ?");
        values.push(Value::Integer(category_id));
    }
    match filter.status.unwrap_or(StatusFilter::All) {
        StatusFilter::All => {}
        StatusFilter::Pending => {
            sql.push_str(" AND t.status = 'pending'");
        }
        StatusFilter::Done => {
            sql.push_str(" AND t.status = 'done'");
        }
        StatusFilter::Overdue => {
            sql.push_str(" AND t.status = 'pending' AND t.due_date < ?");
            values.push(Value::Text(date_to_iso(today)));
        }
    }
    if let Some(start_date) = filter.start_date {
        sql.push_str(" AND t.due_date >= ?");
        values.push(Value::Text(date_to_iso(start_date)));
    }
    if let Some(end_date) = filter.end_date {
        sql.push_str(" AND t.due_date <= ?");
        values.push(Value::Text(date_to_iso(end_date)));
    }
    if let Some(search) = filter.search.as_deref() {
        let term = search.trim();
        if !term.is_empty() {
            let pattern = format!("%{}%", crate::utils::escape_like(term));
            sql.push_str(
                " AND (t.description LIKE ? ESCAPE '\\' OR t.notes LIKE ? ESCAPE '\\' OR IFNULL(c.name, '') LIKE ? ESCAPE '\\')",
            );
            values.push(Value::Text(pattern.clone()));
            values.push(Value::Text(pattern.clone()));
            values.push(Value::Text(pattern));
        }
    }

    if filter.sort_desc {
        sql.push_str(" ORDER BY t.due_date DESC, t.id DESC");
    } else {
        sql.push_str(" ORDER BY t.due_date ASC, t.id ASC");
    }

    let limit = filter.limit.unwrap_or(DEFAULT_LIMIT).max(1) as i64;
    sql.push_str(" LIMIT ?");
    values.push(Value::Integer(limit));

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_from_iter(values.iter()), |row| map_view(row, today))?;
    let mut views = Vec::new();
    for row in rows {
        views.push(row?);
    }
    Ok(views)
}

pub fn get_view(conn: &Connection, id: i64, today: NaiveDate) -> Result<TransactionView> {
    let sql = format!("{VIEW_SELECT} WHERE t.id = ?1 AND t.deleted_at IS NULL");
    conn.query_row(&sql, [id], |row| map_view(row, today))
        .optional()?
        .ok_or_else(|| CoreError::not_found("Compromisso não encontrado."))
}

pub fn update_content(
    conn: &Connection,
    id: i64,
    commitment_type: CommitmentType,
    description: &str,
    amount_cents: i64,
    category_id: Option<i64>,
    due_date: NaiveDate,
    notes: &str,
    mark_exception: bool,
) -> Result<()> {
    conn.execute(
        "UPDATE transactions SET
            type = ?1, description = ?2, amount_cents = ?3, category_id = ?4, due_date = ?5,
            notes = ?6, is_exception = CASE WHEN ?7 THEN 1 ELSE is_exception END, updated_at = ?8
         WHERE id = ?9 AND deleted_at IS NULL",
        params![
            commitment_type.as_str(),
            description,
            amount_cents,
            category_id,
            date_to_iso(due_date),
            notes,
            mark_exception as i64,
            now_iso(),
            id,
        ],
    )?;
    Ok(())
}

pub fn update_occurrence_date(
    conn: &Connection,
    id: i64,
    occurrence_date: NaiveDate,
) -> Result<()> {
    conn.execute(
        "UPDATE transactions SET occurrence_date = ?1, updated_at = ?2 WHERE id = ?3",
        params![date_to_iso(occurrence_date), now_iso(), id],
    )?;
    Ok(())
}

pub fn set_status(
    conn: &Connection,
    id: i64,
    status: TransactionStatus,
    effective_date: Option<NaiveDate>,
) -> Result<()> {
    conn.execute(
        "UPDATE transactions SET status = ?1, effective_date = ?2, updated_at = ?3
         WHERE id = ?4 AND deleted_at IS NULL",
        params![
            status.as_str(),
            effective_date.map(date_to_iso),
            now_iso(),
            id,
        ],
    )?;
    Ok(())
}

pub fn soft_delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute(
        "UPDATE transactions SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
        params![now_iso(), id],
    )?;
    Ok(())
}

pub fn soft_delete_pending_series_from(
    conn: &Connection,
    recurrence_id: i64,
    from_due_date: NaiveDate,
) -> Result<usize> {
    let changed = conn.execute(
        "UPDATE transactions SET deleted_at = ?1, updated_at = ?1
         WHERE recurrence_id = ?2 AND status = 'pending' AND is_exception = 0
           AND deleted_at IS NULL AND due_date >= ?3",
        params![now_iso(), recurrence_id, date_to_iso(from_due_date)],
    )?;
    Ok(changed)
}

pub fn soft_delete_all_pending_series(conn: &Connection, recurrence_id: i64) -> Result<usize> {
    let changed = conn.execute(
        "UPDATE transactions SET deleted_at = ?1, updated_at = ?1
         WHERE recurrence_id = ?2 AND status = 'pending' AND is_exception = 0
           AND deleted_at IS NULL",
        params![now_iso(), recurrence_id],
    )?;
    Ok(changed)
}

pub fn hard_delete_pending_series_except(
    conn: &Connection,
    recurrence_id: i64,
    keep_id: Option<i64>,
) -> Result<usize> {
    let changed = match keep_id {
        Some(keep_id) => conn.execute(
            "DELETE FROM transactions
             WHERE recurrence_id = ?1 AND status = 'pending' AND is_exception = 0
               AND deleted_at IS NULL AND id <> ?2",
            params![recurrence_id, keep_id],
        )?,
        None => conn.execute(
            "DELETE FROM transactions
             WHERE recurrence_id = ?1 AND status = 'pending' AND is_exception = 0
               AND deleted_at IS NULL",
            [recurrence_id],
        )?,
    };
    Ok(changed)
}

pub fn set_reminder_settings(
    conn: &Connection,
    transaction_id: i64,
    enabled: bool,
    days_before: &[u32],
) -> Result<()> {
    let days = crate::utils::join_days(days_before);
    conn.execute(
        "INSERT INTO notification_settings (transaction_id, enabled, days_before, updated_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(transaction_id) DO UPDATE SET
            enabled = excluded.enabled,
            days_before = excluded.days_before,
            updated_at = excluded.updated_at",
        params![transaction_id, enabled as i64, days, now_iso()],
    )?;
    Ok(())
}

pub fn get_reminder_settings(conn: &Connection, transaction_id: i64) -> Result<ReminderSettings> {
    let row: Option<(i64, String)> = conn
        .query_row(
            "SELECT enabled, days_before FROM notification_settings WHERE transaction_id = ?1",
            [transaction_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(match row {
        Some((enabled, days)) => ReminderSettings {
            enabled: enabled != 0,
            days_before: parse_days(&days),
        },
        None => ReminderSettings {
            enabled: false,
            days_before: Vec::new(),
        },
    })
}

pub fn list_pending_series(
    conn: &Connection,
    recurrence_id: i64,
) -> Result<Vec<Transaction>> {
    let mut stmt = conn.prepare(
        "SELECT id, type, description, amount_cents, category_id, due_date, status, effective_date,
                notes, recurrence_id, occurrence_date, is_exception, deleted_at, created_at, updated_at
         FROM transactions
         WHERE recurrence_id = ?1 AND deleted_at IS NULL AND status = 'pending' AND is_exception = 0
         ORDER BY due_date",
    )?;
    let rows = stmt.query_map([recurrence_id], map_transaction)?;
    let mut list = Vec::new();
    for row in rows {
        list.push(row?);
    }
    Ok(list)
}

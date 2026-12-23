use chrono::NaiveDate;
use rusqlite::{params, Connection};

use crate::error::{CoreError, Result};
use crate::models::{CommitmentType, PendingReminder, ReminderNotification};
use crate::utils::{
    date_to_iso, format_brl, format_date_br, now_iso, parse_days, parse_iso_date, reminder_text,
};

fn reminder_content(
    commitment_type: CommitmentType,
    description: &str,
    amount_cents: i64,
    due_date: NaiveDate,
    days_before: u32,
) -> (String, String) {
    let kind_label = match commitment_type {
        CommitmentType::Receivable => "Recebimento",
        CommitmentType::Payable => "Pagamento",
    };
    let title = format!("Meu Fluxo · {kind_label}");
    let body = format!(
        "{description} — {} ({}) · {}",
        reminder_text(days_before),
        format_date_br(due_date),
        format_brl(amount_cents)
    );
    (title, body)
}

/// Reserva e devolve os lembretes que devem ser disparados hoje.
/// A tabela notification_history tem chave única (transação, dias antes, data agendada),
/// portanto cada lembrete é devolvido no máximo uma vez.
pub fn take_due_reminders(
    conn: &Connection,
    today: NaiveDate,
    acknowledge_immediately: bool,
) -> Result<Vec<ReminderNotification>> {
    let horizon = today + chrono::Duration::days(7);
    let mut stmt = conn.prepare(
        "SELECT t.id, t.type, t.description, t.amount_cents, t.due_date, ns.days_before
         FROM transactions t
         INNER JOIN notification_settings ns ON ns.transaction_id = t.id
         WHERE t.deleted_at IS NULL AND t.status = 'pending' AND ns.enabled = 1
           AND t.due_date >= ?1 AND t.due_date <= ?2
         ORDER BY t.due_date, t.id",
    )?;
    let rows = stmt.query_map(params![date_to_iso(today), date_to_iso(horizon)], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
        ))
    })?;

    let mut candidates = Vec::new();
    for row in rows {
        candidates.push(row?);
    }

    let mut due = Vec::new();
    for (transaction_id, type_raw, description, amount_cents, due_date_raw, reminder_days_raw) in
        candidates
    {
        let commitment_type = match CommitmentType::parse(&type_raw) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let due_date = match parse_iso_date(&due_date_raw) {
            Ok(value) => value,
            Err(_) => continue,
        };
        for days_before in parse_days(&reminder_days_raw) {
            let scheduled = due_date - chrono::Duration::days(days_before as i64);
            if scheduled != today {
                continue;
            }
            let sent_at = now_iso();
            let acknowledged_at = if acknowledge_immediately {
                Some(sent_at.clone())
            } else {
                None
            };
            let inserted = conn.execute(
                "INSERT OR IGNORE INTO notification_history
                    (transaction_id, days_before, scheduled_date, sent_at, acknowledged_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    transaction_id,
                    days_before as i64,
                    date_to_iso(scheduled),
                    sent_at,
                    acknowledged_at
                ],
            )?;
            if inserted == 0 {
                continue;
            }
            let (title, body) =
                reminder_content(commitment_type, &description, amount_cents, due_date, days_before);
            due.push(ReminderNotification {
                transaction_id,
                days_before,
                scheduled_date: today,
                title,
                body,
            });
        }
    }
    Ok(due)
}

pub fn list_pending_acknowledgements(
    conn: &Connection,
    now_epoch: i64,
) -> Result<Vec<PendingReminder>> {
    let mut stmt = conn.prepare(
        "SELECT nh.id, t.id, t.type, t.description, t.amount_cents, t.due_date,
                nh.days_before, nh.scheduled_date
         FROM notification_history nh
         INNER JOIN transactions t ON t.id = nh.transaction_id
         WHERE nh.acknowledged_at IS NULL
           AND (nh.snoozed_until IS NULL OR nh.snoozed_until <= ?1)
           AND t.deleted_at IS NULL AND t.status = 'pending'
         ORDER BY t.due_date ASC, nh.id ASC",
    )?;
    let rows = stmt.query_map([now_epoch], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, i64>(6)?,
            row.get::<_, String>(7)?,
        ))
    })?;

    let mut pending = Vec::new();
    for row in rows {
        let (
            id,
            transaction_id,
            type_raw,
            description,
            amount_cents,
            due_date_raw,
            days_before,
            scheduled_date_raw,
        ) = row?;
        let commitment_type = match CommitmentType::parse(&type_raw) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let due_date = match parse_iso_date(&due_date_raw) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let scheduled_date = match parse_iso_date(&scheduled_date_raw) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let days_before = days_before.max(0) as u32;
        let (title, body) =
            reminder_content(commitment_type, &description, amount_cents, due_date, days_before);
        pending.push(PendingReminder {
            id,
            transaction_id,
            commitment_type,
            description,
            amount_cents,
            due_date,
            days_before,
            scheduled_date,
            title,
            body,
        });
    }
    Ok(pending)
}

pub fn acknowledge_reminder(conn: &Connection, reminder_id: i64) -> Result<()> {
    let updated = conn.execute(
        "UPDATE notification_history
         SET acknowledged_at = ?1, snoozed_until = NULL
         WHERE id = ?2 AND acknowledged_at IS NULL",
        params![now_iso(), reminder_id],
    )?;
    if updated == 0 && !history_exists(conn, reminder_id)? {
        return Err(CoreError::not_found("Lembrete não encontrado."));
    }
    Ok(())
}

pub fn acknowledge_all_pending(conn: &Connection) -> Result<()> {
    conn.execute(
        "UPDATE notification_history
         SET acknowledged_at = ?1, snoozed_until = NULL
         WHERE acknowledged_at IS NULL",
        [now_iso()],
    )?;
    Ok(())
}

pub fn snooze_reminder(conn: &Connection, reminder_id: i64, until_epoch: i64) -> Result<()> {
    let updated = conn.execute(
        "UPDATE notification_history
         SET snoozed_until = ?1
         WHERE id = ?2 AND acknowledged_at IS NULL",
        params![until_epoch, reminder_id],
    )?;
    if updated == 0 && !history_exists(conn, reminder_id)? {
        return Err(CoreError::not_found("Lembrete não encontrado."));
    }
    Ok(())
}

pub fn snooze_due_acknowledgements(
    conn: &Connection,
    now_epoch: i64,
    until_epoch: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE notification_history
         SET snoozed_until = ?1
         WHERE acknowledged_at IS NULL
           AND (snoozed_until IS NULL OR snoozed_until <= ?2)",
        params![until_epoch, now_epoch],
    )?;
    Ok(())
}

fn history_exists(conn: &Connection, reminder_id: i64) -> Result<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM notification_history WHERE id = ?1",
        [reminder_id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn history_count(conn: &Connection, transaction_id: i64) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM notification_history WHERE transaction_id = ?1",
        [transaction_id],
        |row| row.get(0),
    )?)
}

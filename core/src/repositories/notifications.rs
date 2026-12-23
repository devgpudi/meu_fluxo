use chrono::NaiveDate;
use rusqlite::{params, Connection};

use crate::error::Result;
use crate::models::{CommitmentType, ReminderNotification};
use crate::utils::{
    date_to_iso, format_brl, format_date_br, now_iso, parse_days, parse_iso_date, reminder_text,
};

/// Reserva e devolve os lembretes que devem ser disparados hoje.
/// A tabela notification_history tem chave única (transação, dias antes, data agendada),
/// portanto cada lembrete é devolvido no máximo uma vez.
pub fn take_due_reminders(conn: &Connection, today: NaiveDate) -> Result<Vec<ReminderNotification>> {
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
            let inserted = conn.execute(
                "INSERT OR IGNORE INTO notification_history
                    (transaction_id, days_before, scheduled_date, sent_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    transaction_id,
                    days_before as i64,
                    date_to_iso(scheduled),
                    now_iso()
                ],
            )?;
            if inserted == 0 {
                continue;
            }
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

pub fn history_count(conn: &Connection, transaction_id: i64) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM notification_history WHERE transaction_id = ?1",
        [transaction_id],
        |row| row.get(0),
    )?)
}

use chrono::{Datelike, NaiveDate};
use rusqlite::Connection;

use crate::error::{CoreError, Result};
use crate::models::{
    CommitmentInput, RecurrenceFrequency, RecurrenceRule, TransactionStatus, TransactionView,
};
use crate::repositories::{categories, recurrence, transactions};
use crate::utils::{now_iso, normalize_description, normalize_notes, validate_reminder_days};

use super::recurrence::generate_occurrences;

struct Validated {
    description: String,
    notes: String,
    reminder_days: Vec<u32>,
}

fn validate(conn: &Connection, input: &CommitmentInput) -> Result<Validated> {
    let description = normalize_description(&input.description)?;
    let notes = normalize_notes(&input.notes)?;
    if input.amount_cents <= 0 {
        return Err(CoreError::validation("O valor deve ser maior que zero."));
    }
    if input.amount_cents > 999_999_999_999 {
        return Err(CoreError::validation("O valor informado é muito alto."));
    }
    if !(1900..=2200).contains(&input.due_date.year()) {
        return Err(CoreError::validation("Data do compromisso inválida."));
    }
    if let Some(category_id) = input.category_id {
        let category = categories::get(conn, category_id)?;
        if !category.kind.accepts(input.commitment_type) {
            return Err(CoreError::validation(
                "A categoria selecionada não corresponde ao tipo do compromisso.",
            ));
        }
    }
    let reminder_days = validate_reminder_days(&input.reminder_days)?;
    if input.reminders_enabled && reminder_days.is_empty() {
        return Err(CoreError::validation(
            "Selecione ao menos uma opção de lembrete ou desative os lembretes.",
        ));
    }
    if let Some(rule) = &input.recurrence {
        if let Some(end_date) = rule.end_date {
            if end_date < input.due_date {
                return Err(CoreError::validation(
                    "A data final da recorrência não pode ser anterior à data do compromisso.",
                ));
            }
        }
    }
    Ok(Validated {
        description,
        notes,
        reminder_days,
    })
}

fn rule_from_input(
    input: &CommitmentInput,
    validated: &Validated,
    frequency: RecurrenceFrequency,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
) -> RecurrenceRule {
    let now = now_iso();
    RecurrenceRule {
        id: 0,
        commitment_type: input.commitment_type,
        description: validated.description.clone(),
        amount_cents: input.amount_cents,
        category_id: input.category_id,
        notes: validated.notes.clone(),
        frequency,
        start_date,
        end_date,
        reminders_enabled: input.reminders_enabled,
        reminder_days: validated.reminder_days.clone(),
        active: true,
        created_at: now.clone(),
        updated_at: now,
    }
}

pub fn create(conn: &mut Connection, input: &CommitmentInput, today: NaiveDate) -> Result<i64> {
    let validated = validate(conn, input)?;
    let tx = conn.transaction()?;
    let result = (|| -> Result<i64> {
        if let Some(recurrence_input) = &input.recurrence {
            let mut rule = rule_from_input(
                input,
                &validated,
                recurrence_input.frequency,
                input.due_date,
                recurrence_input.end_date,
            );
            let rule_id = recurrence::create(&tx, &rule)?;
            rule.id = rule_id;
            let inserted = generate_occurrences(&tx, &rule, today, None)?;
            inserted
                .into_iter()
                .next()
                .ok_or_else(|| CoreError::Other("Não foi possível gerar as ocorrências.".to_string()))
        } else {
            let id = transactions::insert_single(
                &tx,
                &transactions::NewTransaction {
                    commitment_type: input.commitment_type,
                    description: &validated.description,
                    amount_cents: input.amount_cents,
                    category_id: input.category_id,
                    due_date: input.due_date,
                    notes: &validated.notes,
                    recurrence_id: None,
                    occurrence_date: None,
                    is_exception: false,
                },
            )?;
            transactions::set_reminder_settings(
                &tx,
                id,
                input.reminders_enabled,
                &validated.reminder_days,
            )?;
            Ok(id)
        }
    })();
    match result {
        Ok(id) => {
            tx.commit()?;
            Ok(id)
        }
        Err(error) => Err(error),
    }
}

pub fn update_single(
    conn: &mut Connection,
    id: i64,
    input: &CommitmentInput,
    today: NaiveDate,
) -> Result<TransactionView> {
    let validated = validate(conn, input)?;
    let existing = transactions::get(conn, id)?;
    let tx = conn.transaction()?;
    transactions::update_content(
        &tx,
        id,
        input.commitment_type,
        &validated.description,
        input.amount_cents,
        input.category_id,
        input.due_date,
        &validated.notes,
        existing.recurrence_id.is_some(),
    )?;
    transactions::set_reminder_settings(
        &tx,
        id,
        input.reminders_enabled,
        &validated.reminder_days,
    )?;
    tx.commit()?;
    transactions::get_view(conn, id, today)
}

pub fn update_series(
    conn: &mut Connection,
    id: i64,
    input: &CommitmentInput,
    today: NaiveDate,
) -> Result<TransactionView> {
    let validated = validate(conn, input)?;
    let existing = transactions::get(conn, id)?;
    let rule_id = existing
        .recurrence_id
        .ok_or_else(|| CoreError::validation("Este compromisso não faz parte de uma recorrência."))?;
    let old_rule = recurrence::get(conn, rule_id)?;

    let new_frequency = input
        .recurrence
        .as_ref()
        .map(|value| value.frequency)
        .unwrap_or(old_rule.frequency);
    let new_end_date = input
        .recurrence
        .as_ref()
        .map(|value| value.end_date)
        .unwrap_or(old_rule.end_date);
    if let Some(end_date) = new_end_date {
        if end_date < input.due_date {
            return Err(CoreError::validation(
                "A data final da recorrência não pode ser anterior à data do compromisso.",
            ));
        }
    }

    let date_changed = input.due_date != existing.due_date;
    let schedule_changed =
        date_changed || new_frequency != old_rule.frequency || new_end_date != old_rule.end_date;
    let new_start_date = if date_changed {
        input.due_date
    } else {
        old_rule.start_date
    };

    let tx = conn.transaction()?;
    let mut updated_rule = rule_from_input(
        input,
        &validated,
        new_frequency,
        new_start_date,
        new_end_date,
    );
    updated_rule.id = rule_id;
    updated_rule.created_at = old_rule.created_at;
    updated_rule.active = true;
    recurrence::update(&tx, &updated_rule)?;

    if schedule_changed {
        let keep_current = existing.status == TransactionStatus::Pending && !existing.is_exception;
        transactions::hard_delete_pending_series_except(
            &tx,
            rule_id,
            if keep_current { Some(id) } else { None },
        )?;
        if keep_current {
            transactions::update_content(
                &tx,
                id,
                input.commitment_type,
                &validated.description,
                input.amount_cents,
                input.category_id,
                input.due_date,
                &validated.notes,
                false,
            )?;
            let new_occurrence_date = if date_changed {
                input.due_date
            } else {
                existing.occurrence_date.unwrap_or(existing.due_date)
            };
            transactions::update_occurrence_date(&tx, id, new_occurrence_date)?;
            transactions::set_reminder_settings(
                &tx,
                id,
                input.reminders_enabled,
                &validated.reminder_days,
            )?;
        }
        generate_occurrences(&tx, &updated_rule, today, None)?;
    } else {
        let pending = transactions::list_pending_series(&tx, rule_id)?;
        for item in pending {
            transactions::update_content(
                &tx,
                item.id,
                input.commitment_type,
                &validated.description,
                input.amount_cents,
                input.category_id,
                item.due_date,
                &validated.notes,
                false,
            )?;
            transactions::set_reminder_settings(
                &tx,
                item.id,
                input.reminders_enabled,
                &validated.reminder_days,
            )?;
        }
    }
    tx.commit()?;
    transactions::get_view(conn, id, today)
}

pub fn set_done(
    conn: &mut Connection,
    id: i64,
    done: bool,
    effective_date: Option<NaiveDate>,
    today: NaiveDate,
) -> Result<TransactionView> {
    transactions::get(conn, id)?;
    let effective = if done {
        let date = effective_date.unwrap_or(today);
        if !(1900..=2200).contains(&date.year()) {
            return Err(CoreError::validation("Data efetiva inválida."));
        }
        Some(date)
    } else {
        None
    };
    let tx = conn.transaction()?;
    transactions::set_status(
        &tx,
        id,
        if done {
            TransactionStatus::Done
        } else {
            TransactionStatus::Pending
        },
        effective,
    )?;
    tx.commit()?;
    transactions::get_view(conn, id, today)
}

pub fn delete_single(conn: &mut Connection, id: i64) -> Result<()> {
    transactions::get(conn, id)?;
    let tx = conn.transaction()?;
    transactions::soft_delete(&tx, id)?;
    tx.commit()?;
    Ok(())
}

pub fn delete_series(conn: &mut Connection, id: i64) -> Result<()> {
    let existing = transactions::get(conn, id)?;
    let rule_id = existing
        .recurrence_id
        .ok_or_else(|| CoreError::validation("Este compromisso não faz parte de uma recorrência."))?;
    let tx = conn.transaction()?;
    recurrence::set_active(&tx, rule_id, false)?;
    transactions::soft_delete_all_pending_series(&tx, rule_id)?;
    tx.commit()?;
    Ok(())
}

pub fn cancel_recurrence(conn: &mut Connection, id: i64, today: NaiveDate) -> Result<()> {
    let existing = transactions::get(conn, id)?;
    let rule_id = existing
        .recurrence_id
        .ok_or_else(|| CoreError::validation("Este compromisso não faz parte de uma recorrência."))?;
    let tx = conn.transaction()?;
    recurrence::set_active(&tx, rule_id, false)?;
    transactions::soft_delete_pending_series_from(&tx, rule_id, today)?;
    tx.commit()?;
    Ok(())
}

pub fn ensure_recurrences(conn: &mut Connection, today: NaiveDate) -> Result<usize> {
    super::recurrence::ensure_all(conn, today)
}

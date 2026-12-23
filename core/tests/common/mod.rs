#![allow(dead_code)]

use chrono::NaiveDate;
use meu_fluxo_core::models::{
    CommitmentInput, CommitmentType, RecurrenceFrequency, RecurrenceInput,
};
use rusqlite::Connection;

pub fn d(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

pub fn base_input(
    commitment_type: CommitmentType,
    description: &str,
    amount_cents: i64,
    due_date: NaiveDate,
) -> CommitmentInput {
    CommitmentInput {
        commitment_type,
        description: description.to_string(),
        amount_cents,
        category_id: None,
        due_date,
        notes: String::new(),
        recurrence: None,
        reminders_enabled: false,
        reminder_days: Vec::new(),
    }
}

pub fn receivable(description: &str, amount_cents: i64, due_date: NaiveDate) -> CommitmentInput {
    base_input(
        CommitmentType::Receivable,
        description,
        amount_cents,
        due_date,
    )
}

pub fn payable(description: &str, amount_cents: i64, due_date: NaiveDate) -> CommitmentInput {
    base_input(CommitmentType::Payable, description, amount_cents, due_date)
}

pub fn recurring(
    mut input: CommitmentInput,
    frequency: RecurrenceFrequency,
    end_date: Option<NaiveDate>,
) -> CommitmentInput {
    input.recurrence = Some(RecurrenceInput {
        frequency,
        end_date,
    });
    input
}

pub fn with_reminders(mut input: CommitmentInput, days: Vec<u32>) -> CommitmentInput {
    input.reminders_enabled = true;
    input.reminder_days = days;
    input
}

pub fn category_id(conn: &Connection, name: &str) -> i64 {
    conn.query_row(
        "SELECT id FROM categories WHERE name = ?1 LIMIT 1",
        [name],
        |row| row.get(0),
    )
    .unwrap()
}

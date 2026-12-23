use chrono::NaiveDate;
use rusqlite::Connection;

use crate::error::Result;
use crate::models::{
    CommitmentType, DashboardSummary, StatusFilter, TransactionFilter, TransactionStatus,
};
use crate::repositories::transactions;
use crate::utils::month_bounds;

pub fn get(conn: &Connection, month: &str, today: NaiveDate) -> Result<DashboardSummary> {
    let (start, end) = month_bounds(month)?;
    let month_filter = TransactionFilter {
        start_date: Some(start),
        end_date: Some(end),
        limit: Some(100_000),
        ..Default::default()
    };
    let month_items = transactions::list_views(conn, &month_filter, today)?;

    let mut total_receivable_cents = 0_i64;
    let mut total_payable_cents = 0_i64;
    let mut received_cents = 0_i64;
    let mut paid_cents = 0_i64;
    let mut pending_receivable_count = 0_i64;
    let mut pending_payable_count = 0_i64;

    for item in &month_items {
        match item.commitment_type {
            CommitmentType::Receivable => {
                total_receivable_cents += item.amount_cents;
                if item.status == TransactionStatus::Done {
                    received_cents += item.amount_cents;
                } else {
                    pending_receivable_count += 1;
                }
            }
            CommitmentType::Payable => {
                total_payable_cents += item.amount_cents;
                if item.status == TransactionStatus::Done {
                    paid_cents += item.amount_cents;
                } else {
                    pending_payable_count += 1;
                }
            }
        }
    }

    let overdue_filter = TransactionFilter {
        status: Some(StatusFilter::Overdue),
        limit: Some(100_000),
        ..Default::default()
    };
    let overdue_items = transactions::list_views(conn, &overdue_filter, today)?;
    let overdue_count = overdue_items.len() as i64;
    let overdue_total_cents = overdue_items.iter().map(|item| item.amount_cents).sum();

    let upcoming_receivables = transactions::list_views(
        conn,
        &TransactionFilter {
            commitment_type: Some(CommitmentType::Receivable),
            status: Some(StatusFilter::Pending),
            start_date: Some(today),
            limit: Some(5),
            ..Default::default()
        },
        today,
    )?;
    let upcoming_payments = transactions::list_views(
        conn,
        &TransactionFilter {
            commitment_type: Some(CommitmentType::Payable),
            status: Some(StatusFilter::Pending),
            start_date: Some(today),
            limit: Some(5),
            ..Default::default()
        },
        today,
    )?;

    Ok(DashboardSummary {
        month: month.to_string(),
        total_receivable_cents,
        total_payable_cents,
        predicted_result_cents: total_receivable_cents - total_payable_cents,
        received_cents,
        paid_cents,
        pending_receivable_count,
        pending_payable_count,
        overdue_count,
        overdue_total_cents,
        upcoming_receivables,
        upcoming_payments,
    })
}

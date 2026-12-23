use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use rusqlite::Connection;

use crate::error::{CoreError, Result};
use crate::models::{
    CommitmentType, DisplayStatus, MonthlyTotals, ReportCategoryRow, ReportSide, ReportSummary,
    StatusFilter, TransactionFilter, TransactionStatus, TransactionView,
};
use crate::repositories::transactions;
use crate::utils::{
    date_to_iso, format_brl_plain, month_bounds, parse_month, push_csv_row,
};

fn validate_range(start: NaiveDate, end: NaiveDate) -> Result<()> {
    if end < start {
        return Err(CoreError::validation(
            "A data final não pode ser anterior à data inicial.",
        ));
    }
    Ok(())
}

pub fn list_month(
    conn: &Connection,
    month: &str,
    today: NaiveDate,
) -> Result<Vec<TransactionView>> {
    let (start, end) = month_bounds(month)?;
    transactions::list_views(
        conn,
        &TransactionFilter {
            start_date: Some(start),
            end_date: Some(end),
            limit: Some(100_000),
            ..Default::default()
        },
        today,
    )
}

pub fn summary(
    conn: &Connection,
    start: NaiveDate,
    end: NaiveDate,
    today: NaiveDate,
) -> Result<ReportSummary> {
    validate_range(start, end)?;
    let items = transactions::list_views(
        conn,
        &TransactionFilter {
            start_date: Some(start),
            end_date: Some(end),
            limit: Some(100_000),
            ..Default::default()
        },
        today,
    )?;

    let mut receivable = ReportSide::default();
    let mut payable = ReportSide::default();
    let mut categories: HashMap<(String, Option<i64>), ReportCategoryRow> = HashMap::new();

    for item in &items {
        let side = match item.commitment_type {
            CommitmentType::Receivable => &mut receivable,
            CommitmentType::Payable => &mut payable,
        };
        side.total_cents += item.amount_cents;
        side.count += 1;
        match item.status {
            TransactionStatus::Done => {
                side.done_cents += item.amount_cents;
                side.done_count += 1;
            }
            TransactionStatus::Pending => {
                side.pending_cents += item.amount_cents;
                side.pending_count += 1;
                if item.display_status == DisplayStatus::Overdue {
                    side.overdue_cents += item.amount_cents;
                    side.overdue_count += 1;
                }
            }
        }

        let category_name = item
            .category_name
            .clone()
            .unwrap_or_else(|| "Sem categoria".to_string());
        let key = (item.commitment_type.as_str().to_string(), item.category_id);
        let row = categories.entry(key).or_insert_with(|| ReportCategoryRow {
            category_id: item.category_id,
            category_name: category_name.clone(),
            commitment_type: item.commitment_type,
            total_cents: 0,
            done_cents: 0,
            pending_cents: 0,
            count: 0,
        });
        row.total_cents += item.amount_cents;
        row.count += 1;
        if item.status == TransactionStatus::Done {
            row.done_cents += item.amount_cents;
        } else {
            row.pending_cents += item.amount_cents;
        }
    }

    let mut category_rows: Vec<ReportCategoryRow> = categories.into_values().collect();
    category_rows.sort_by(|a, b| {
        a.commitment_type
            .as_str()
            .cmp(b.commitment_type.as_str())
            .then_with(|| b.total_cents.cmp(&a.total_cents))
            .then_with(|| a.category_name.cmp(&b.category_name))
    });

    Ok(ReportSummary {
        start_date: start,
        end_date: end,
        result_cents: receivable.total_cents - payable.total_cents,
        receivable,
        payable,
        categories: category_rows,
        monthly: comparison(conn, start, end)?,
    })
}

pub fn comparison(
    conn: &Connection,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<Vec<MonthlyTotals>> {
    validate_range(start, end)?;
    let mut stmt = conn.prepare(
        "SELECT substr(due_date, 1, 7) AS month, type, SUM(amount_cents)
         FROM transactions
         WHERE deleted_at IS NULL AND due_date >= ?1 AND due_date <= ?2
         GROUP BY month, type
         ORDER BY month",
    )?;
    let rows = stmt.query_map([date_to_iso(start), date_to_iso(end)], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    let mut months: Vec<MonthlyTotals> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for row in rows {
        let (month, type_raw, total) = row?;
        let position = *index.entry(month.clone()).or_insert_with(|| {
            months.push(MonthlyTotals {
                month: month.clone(),
                receivable_cents: 0,
                payable_cents: 0,
                result_cents: 0,
            });
            months.len() - 1
        });
        if type_raw == "receivable" {
            months[position].receivable_cents += total;
        } else {
            months[position].payable_cents += total;
        }
    }
    for month in &mut months {
        month.result_cents = month.receivable_cents - month.payable_cents;
    }
    months.sort_by(|a, b| a.month.cmp(&b.month));
    Ok(months)
}

pub fn export_csv(
    conn: &Connection,
    kind: &str,
    start: NaiveDate,
    end: NaiveDate,
    today: NaiveDate,
) -> Result<String> {
    validate_range(start, end)?;
    let mut output = String::from("\u{feff}");
    match kind {
        "comparison" => {
            push_csv_row(
                &mut output,
                &[
                    "Mês".to_string(),
                    "Recebimentos (R$)".to_string(),
                    "Pagamentos (R$)".to_string(),
                    "Resultado (R$)".to_string(),
                ],
            );
            for row in comparison(conn, start, end)? {
                push_csv_row(
                    &mut output,
                    &[
                        row.month,
                        format_brl_plain(row.receivable_cents),
                        format_brl_plain(row.payable_cents),
                        format_brl_plain(row.result_cents),
                    ],
                );
            }
        }
        "receivables" | "payables" | "done" | "pending" | "overdue" => {
            let commitment_type = match kind {
                "receivables" => Some(CommitmentType::Receivable),
                "payables" => Some(CommitmentType::Payable),
                _ => None,
            };
            let status = match kind {
                "done" => Some(StatusFilter::Done),
                "pending" => Some(StatusFilter::Pending),
                "overdue" => Some(StatusFilter::Overdue),
                _ => None,
            };
            let items = transactions::list_views(
                conn,
                &TransactionFilter {
                    commitment_type,
                    status,
                    start_date: Some(start),
                    end_date: Some(end),
                    limit: Some(100_000),
                    ..Default::default()
                },
                today,
            )?;
            push_csv_row(
                &mut output,
                &[
                    "Tipo".to_string(),
                    "Descrição".to_string(),
                    "Categoria".to_string(),
                    "Valor (R$)".to_string(),
                    "Data prevista".to_string(),
                    "Situação".to_string(),
                    "Data efetiva".to_string(),
                    "Recorrência".to_string(),
                    "Observações".to_string(),
                ],
            );
            for item in items {
                let situation = match item.display_status {
                    DisplayStatus::Pending => "Pendente",
                    DisplayStatus::Done => "Realizado",
                    DisplayStatus::Overdue => "Atrasado",
                };
                let recurrence = item
                    .recurrence_frequency
                    .map(|value| value.label().to_string())
                    .unwrap_or_default();
                push_csv_row(
                    &mut output,
                    &[
                        item.commitment_type.label().to_string(),
                        item.description,
                        item.category_name.unwrap_or_else(|| "Sem categoria".to_string()),
                        format_brl_plain(item.amount_cents),
                        item.due_date.format("%d/%m/%Y").to_string(),
                        situation.to_string(),
                        item.effective_date
                            .map(|date| date.format("%d/%m/%Y").to_string())
                            .unwrap_or_default(),
                        recurrence,
                        item.notes,
                    ],
                );
            }
        }
        other => {
            return Err(CoreError::validation(format!(
                "Tipo de relatório desconhecido: {other}"
            )))
        }
    }
    Ok(output)
}

pub fn comparison_csv(
    conn: &Connection,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<String> {
    export_csv(conn, "comparison", start, end, start)
}

pub fn month_range(start_month: &str, end_month: &str) -> Result<(NaiveDate, NaiveDate)> {
    let (start_year, start_number) = parse_month(start_month)?;
    let (end_year, end_number) = parse_month(end_month)?;
    let start = NaiveDate::from_ymd_opt(start_year, start_number, 1)
        .ok_or_else(|| CoreError::validation("Mês inicial inválido."))?;
    let end = month_bounds(&format!("{end_year:04}-{end_number:02}"))?.1;
    if end < start {
        return Err(CoreError::validation(
            "O período final deve ser igual ou posterior ao inicial.",
        ));
    }
    Ok((start, end))
}

pub fn previous_month(month: &str) -> Result<String> {
    let (year, number) = parse_month(month)?;
    let (year, number) = if number == 1 {
        (year - 1, 12)
    } else {
        (year, number - 1)
    };
    Ok(format!("{year:04}-{number:02}"))
}

pub fn next_month(month: &str) -> Result<String> {
    let (year, number) = parse_month(month)?;
    let (year, number) = if number == 12 {
        (year + 1, 1)
    } else {
        (year, number + 1)
    };
    Ok(format!("{year:04}-{number:02}"))
}

pub fn current_year_month(date: NaiveDate) -> String {
    format!("{:04}-{:02}", date.year(), date.month())
}

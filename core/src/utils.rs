use chrono::{Datelike, Local, NaiveDate, NaiveDateTime};
use std::fmt::Write as _;

use crate::error::{CoreError, Result};

pub const REMINDER_DAY_OPTIONS: [u32; 5] = [0, 1, 3, 5, 7];

pub fn now_iso() -> String {
    let now = Local::now();
    now.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn today_local() -> NaiveDate {
    Local::now().date_naive()
}

pub fn parse_iso_date(value: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| CoreError::validation(format!("Data inválida: {value}")))
}

pub fn parse_iso_datetime(value: &str) -> Result<NaiveDateTime> {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(value) {
        return Ok(dt.naive_local());
    }
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f")
        .map_err(|_| CoreError::validation(format!("Data/hora inválida: {value}")))
}

pub fn date_to_iso(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn format_date_br(date: NaiveDate) -> String {
    date.format("%d/%m/%Y").to_string()
}

pub fn month_bounds(month: &str) -> Result<(NaiveDate, NaiveDate)> {
    let (year, month_number) = parse_month(month)?;
    let start = NaiveDate::from_ymd_opt(year, month_number, 1)
        .ok_or_else(|| CoreError::validation(format!("Mês inválido: {month}")))?;
    let end = end_of_month(start);
    Ok((start, end))
}

pub fn parse_month(month: &str) -> Result<(i32, u32)> {
    let parts: Vec<&str> = month.split('-').collect();
    if parts.len() != 2 {
        return Err(CoreError::validation(format!("Mês inválido: {month}")));
    }
    let year = parts[0]
        .parse::<i32>()
        .map_err(|_| CoreError::validation(format!("Ano inválido: {month}")))?;
    let month_number = parts[1]
        .parse::<u32>()
        .map_err(|_| CoreError::validation(format!("Mês inválido: {month}")))?;
    if !(1..=12).contains(&month_number) || !(1900..=2200).contains(&year) {
        return Err(CoreError::validation(format!("Mês inválido: {month}")));
    }
    Ok((year, month_number))
}

pub fn end_of_month(date: NaiveDate) -> NaiveDate {
    let (year, month) = (date.year(), date.month());
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .expect("data de virada de mês válida");
    next.pred_opt().expect("dia anterior válido")
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let start = NaiveDate::from_ymd_opt(year, month, 1).expect("mês válido");
    end_of_month(start).day()
}

/// Soma meses mantendo o dia-âncora e ajustando para o último dia do mês quando necessário.
/// Exemplo: 31/01 + 1 mês = 28/02 (ou 29/02 em ano bissexto); + 2 meses = 31/03.
pub fn add_months_clamped(date: NaiveDate, months: i32) -> NaiveDate {
    let anchor_day = date.day();
    let total_months = date.year() * 12 + date.month() as i32 - 1 + months;
    let year = total_months.div_euclid(12);
    let month = total_months.rem_euclid(12) as u32 + 1;
    let day = anchor_day.min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, month, day).expect("data mensal válida")
}

/// Soma anos mantendo o dia-âncora. 29/02 vira 28/02 em anos não bissextos.
pub fn add_years_clamped(date: NaiveDate, years: i32) -> NaiveDate {
    let year = date.year() + years;
    let month = date.month();
    let day = date.day().min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, month, day).expect("data anual válida")
}

pub fn format_brl(cents: i64) -> String {
    let negative = cents < 0;
    let absolute = cents.unsigned_abs();
    let reais = absolute / 100;
    let centavos = absolute % 100;
    let mut digits = reais.to_string();
    let mut grouped = String::new();
    while digits.len() > 3 {
        let split = digits.len() - 3;
        let (head, tail) = digits.split_at(split);
        if grouped.is_empty() {
            grouped = format!("{tail}");
        } else {
            grouped = format!("{tail}.{grouped}");
        }
        digits = head.to_string();
    }
    if !grouped.is_empty() {
        grouped = format!("{digits}.{grouped}");
    } else {
        grouped = digits;
    }
    if negative {
        format!("-R$ {grouped},{centavos:02}")
    } else {
        format!("R$ {grouped},{centavos:02}")
    }
}

pub fn format_brl_plain(cents: i64) -> String {
    let negative = cents < 0;
    let absolute = cents.unsigned_abs();
    let value = format!("{},{:02}", absolute / 100, absolute % 100);
    if negative {
        format!("-{value}")
    } else {
        value
    }
}

pub fn validate_reminder_days(days: &[u32]) -> Result<Vec<u32>> {
    let mut normalized = days.to_vec();
    normalized.sort_unstable();
    normalized.dedup();
    if let Some(invalid) = normalized
        .iter()
        .find(|day| !REMINDER_DAY_OPTIONS.contains(day))
    {
        return Err(CoreError::validation(format!(
            "Lembrete inválido: {invalid} dias antes"
        )));
    }
    Ok(normalized)
}

pub fn join_days(days: &[u32]) -> String {
    days.iter()
        .map(|day| day.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

pub fn parse_days(value: &str) -> Vec<u32> {
    let mut days: Vec<u32> = value
        .split(',')
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .collect();
    days.sort_unstable();
    days.dedup();
    days
}

pub fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

pub fn normalize_description(value: &str) -> Result<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CoreError::validation("Informe uma descrição."));
    }
    if trimmed.chars().count() > 160 {
        return Err(CoreError::validation(
            "A descrição deve ter no máximo 160 caracteres.",
        ));
    }
    Ok(trimmed.to_string())
}

pub fn normalize_notes(value: &str) -> Result<String> {
    let trimmed = value.trim();
    if trimmed.chars().count() > 2000 {
        return Err(CoreError::validation(
            "As observações devem ter no máximo 2000 caracteres.",
        ));
    }
    Ok(trimmed.to_string())
}

pub fn reminder_text(days_before: u32) -> String {
    match days_before {
        0 => "vence hoje".to_string(),
        1 => "vence amanhã".to_string(),
        n => format!("vence em {n} dias"),
    }
}

pub fn current_month() -> String {
    let today = today_local();
    format!("{:04}-{:02}", today.year(), today.month())
}

pub fn csv_escape(value: &str) -> String {
    if value.contains(';') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn push_csv_row(buffer: &mut String, fields: &[String]) {
    let mut first = true;
    for field in fields {
        if !first {
            buffer.push(';');
        }
        let _ = write!(buffer, "{}", csv_escape(field));
        first = false;
    }
    buffer.push_str("\r\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn formata_real_brasileiro() {
        assert_eq!(format_brl(123456), "R$ 1.234,56");
        assert_eq!(format_brl(5), "R$ 0,05");
        assert_eq!(format_brl(100000000), "R$ 1.000.000,00");
        assert_eq!(format_brl(-250), "-R$ 2,50");
    }

    #[test]
    fn soma_meses_com_ajuste_de_fim_de_mes() {
        assert_eq!(add_months_clamped(date(2024, 1, 31), 1), date(2024, 2, 29));
        assert_eq!(add_months_clamped(date(2023, 1, 31), 1), date(2023, 2, 28));
        assert_eq!(add_months_clamped(date(2024, 1, 31), 2), date(2024, 3, 31));
        assert_eq!(add_months_clamped(date(2024, 3, 31), 1), date(2024, 4, 30));
    }

    #[test]
    fn soma_anos_com_ano_bissexto() {
        assert_eq!(add_years_clamped(date(2024, 2, 29), 1), date(2025, 2, 28));
        assert_eq!(add_years_clamped(date(2024, 2, 29), 4), date(2028, 2, 29));
    }

    #[test]
    fn limites_do_mes() {
        assert_eq!(month_bounds("2024-02").unwrap(), (date(2024, 2, 1), date(2024, 2, 29)));
        assert_eq!(month_bounds("2023-02").unwrap(), (date(2023, 2, 1), date(2023, 2, 28)));
        assert!(month_bounds("2023-13").is_err());
    }
}

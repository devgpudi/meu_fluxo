mod common;

use common::*;
use meu_fluxo_core::db;
use meu_fluxo_core::models::{
    DisplayStatus, RecurrenceFrequency, StatusFilter, TransactionFilter, TransactionStatus,
};
use meu_fluxo_core::repositories::{recurrence, transactions};
use meu_fluxo_core::services::{commitments, recurrence as recurrence_service};

fn series_views(
    conn: &rusqlite::Connection,
    today: chrono::NaiveDate,
    recurrence_id: i64,
) -> Vec<meu_fluxo_core::models::TransactionView> {
    transactions::list_views(
        conn,
        &TransactionFilter {
            search: None,
            limit: Some(100_000),
            ..Default::default()
        },
        today,
    )
    .unwrap()
    .into_iter()
    .filter(|item| item.recurrence_id == Some(recurrence_id))
    .collect()
}

#[test]
fn recorrencia_mensal_respeita_fim_de_mes_e_ano_bissexto() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2024, 1, 31);
    let input = recurring(
        payable("Aluguel", 150_000, d(2024, 1, 31)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let first = transactions::get(&conn, first_id).unwrap();
    let recurrence_id = first.recurrence_id.unwrap();

    let views = series_views(&conn, today, recurrence_id);
    assert_eq!(views.len(), 25); // jan/2024 a jan/2026
    let dates: Vec<_> = views.iter().map(|item| item.due_date).collect();
    assert_eq!(dates[0], d(2024, 1, 31));
    assert_eq!(dates[1], d(2024, 2, 29));
    assert_eq!(dates[2], d(2024, 3, 31));
    assert_eq!(dates[3], d(2024, 4, 30));
    assert_eq!(dates[4], d(2024, 5, 31));
    assert_eq!(dates[11], d(2024, 12, 31));
    assert_eq!(dates[12], d(2025, 1, 31));
    assert_eq!(dates[13], d(2025, 2, 28));
    assert_eq!(dates.last().copied(), Some(d(2026, 1, 31)));
    assert!(views.iter().all(|item| item.status == TransactionStatus::Pending));

    // Reexecutar a geração não duplica ocorrências.
    let generated = commitments::ensure_recurrences(&mut conn, today).unwrap();
    assert_eq!(generated, 0);
    let again = series_views(&conn, today, recurrence_id);
    assert_eq!(again.len(), 25);
}

#[test]
fn recorrencia_mensal_em_ano_nao_bissexto_e_virada_de_ano() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2023, 1, 31);
    let input = recurring(
        receivable("Aluguel recebido", 90_000, d(2023, 1, 31)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    let dates: Vec<_> = views.iter().map(|item| item.due_date).collect();
    assert_eq!(dates[0], d(2023, 1, 31));
    assert_eq!(dates[1], d(2023, 2, 28));
    assert_eq!(dates[2], d(2023, 3, 31));
    assert_eq!(dates[12], d(2024, 1, 31));
    assert_eq!(dates[13], d(2024, 2, 29));

    // Virada de dezembro para janeiro.
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2024, 12, 31);
    let input = recurring(
        payable("Assinatura", 5_000, d(2024, 12, 31)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    let dates: Vec<_> = views.iter().map(|item| item.due_date).collect();
    assert_eq!(dates[0], d(2024, 12, 31));
    assert_eq!(dates[1], d(2025, 1, 31));
    assert_eq!(dates[2], d(2025, 2, 28));
    assert_eq!(dates[3], d(2025, 3, 31));
}

#[test]
fn recorrencia_mensal_respeita_data_final() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2024, 1, 1);
    let input = recurring(
        payable("Mensalidade", 40_000, d(2024, 1, 15)),
        RecurrenceFrequency::Monthly,
        Some(d(2024, 4, 30)),
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    let dates: Vec<_> = views.iter().map(|item| item.due_date).collect();
    assert_eq!(
        dates,
        vec![d(2024, 1, 15), d(2024, 2, 15), d(2024, 3, 15), d(2024, 4, 15)]
    );
    let rule = recurrence::get(&conn, recurrence_id).unwrap();
    assert_eq!(rule.end_date, Some(d(2024, 4, 30)));
    assert!(rule.active);
}

#[test]
fn recorrencia_anual_trata_29_de_fevereiro() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2024, 1, 1);
    let input = recurring(
        payable("Seguro", 120_000, d(2024, 2, 29)),
        RecurrenceFrequency::Yearly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    let dates: Vec<_> = views.iter().map(|item| item.due_date).collect();
    assert_eq!(views.len(), 10); // 2024 a 2033
    assert_eq!(
        dates,
        vec![
            d(2024, 2, 29),
            d(2025, 2, 28),
            d(2026, 2, 28),
            d(2027, 2, 28),
            d(2028, 2, 29),
            d(2029, 2, 28),
            d(2030, 2, 28),
            d(2031, 2, 28),
            d(2032, 2, 29),
            d(2033, 2, 28),
        ]
    );
    assert_eq!(commitments::ensure_recurrences(&mut conn, today).unwrap(), 0);
    assert_eq!(series_views(&conn, today, recurrence_id).len(), 10);
}

#[test]
fn edita_uma_ocorrencia_sem_alterar_a_serie() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 1, 1);
    let input = recurring(
        payable("Internet", 10_000, d(2026, 1, 15)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);

    let mut edit = payable("Internet com desconto", 9_000, d(2026, 2, 18));
    edit.notes = "Ocorrência isolada".to_string();
    let updated = commitments::update_single(&mut conn, views[1].id, &edit, today).unwrap();
    assert!(updated.is_exception);
    assert_eq!(updated.description, "Internet com desconto");
    assert_eq!(updated.due_date, d(2026, 2, 18));
    assert_eq!(updated.occurrence_date, Some(d(2026, 2, 15)));

    commitments::ensure_recurrences(&mut conn, today).unwrap();
    let after = series_views(&conn, today, recurrence_id);
    assert_eq!(after.len(), views.len());
    assert_eq!(after[0].description, "Internet");
    assert_eq!(after[1].description, "Internet com desconto");
    assert_eq!(after[1].due_date, d(2026, 2, 18));
    assert_eq!(after[2].description, "Internet");
    assert_eq!(after[2].due_date, d(2026, 3, 15));
}

#[test]
fn excluir_uma_ocorrencia_nao_e_recriado_pela_geracao_automatica() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 1, 1);
    let input = recurring(
        payable("Academia", 8_000, d(2026, 1, 10)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    let target = views[1].id;

    commitments::delete_single(&mut conn, target).unwrap();
    assert!(transactions::get(&conn, target).is_err());
    assert_eq!(commitments::ensure_recurrences(&mut conn, today).unwrap(), 0);
    let after = series_views(&conn, today, recurrence_id);
    assert_eq!(after.len(), views.len() - 1);
    assert!(after.iter().all(|item| item.due_date != d(2026, 2, 10)));
}

#[test]
fn edita_toda_a_serie_preservando_realizados() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 1, 1);
    let input = recurring(
        payable("Aluguel", 150_000, d(2026, 1, 10)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    commitments::set_done(&mut conn, views[0].id, true, Some(d(2026, 1, 9)), today).unwrap();
    commitments::set_done(&mut conn, views[1].id, true, Some(d(2026, 2, 9)), today).unwrap();

    let mut edit = payable("Aluguel reajustado", 165_000, d(2026, 1, 10));
    edit.notes = "Reajuste anual".to_string();
    edit.recurrence = Some(meu_fluxo_core::models::RecurrenceInput {
        frequency: RecurrenceFrequency::Monthly,
        end_date: None,
    });
    commitments::update_series(&mut conn, first_id, &edit, today).unwrap();

    let after = series_views(&conn, today, recurrence_id);
    assert_eq!(after[0].description, "Aluguel");
    assert_eq!(after[0].amount_cents, 150_000);
    assert_eq!(after[0].status, TransactionStatus::Done);
    assert_eq!(after[1].description, "Aluguel");
    assert_eq!(after[1].amount_cents, 150_000);
    assert_eq!(after[1].status, TransactionStatus::Done);
    assert!(after[2..].iter().all(|item| item.description == "Aluguel reajustado"));
    assert!(after[2..].iter().all(|item| item.amount_cents == 165_000));
    assert!(after[2..].iter().all(|item| item.notes == "Reajuste anual"));
}

#[test]
fn altera_data_toda_a_serie_mantendo_id_e_sem_duplicar() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 1, 1);
    let input = recurring(
        payable("Aluguel", 150_000, d(2026, 1, 10)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    commitments::set_done(&mut conn, views[0].id, true, Some(d(2026, 1, 9)), today).unwrap();
    let third_id = views[2].id;

    let mut edit = payable("Aluguel novo", 160_000, d(2026, 3, 15));
    edit.recurrence = Some(meu_fluxo_core::models::RecurrenceInput {
        frequency: RecurrenceFrequency::Monthly,
        end_date: None,
    });
    let updated = commitments::update_series(&mut conn, third_id, &edit, today).unwrap();
    assert_eq!(updated.id, third_id);
    assert_eq!(updated.due_date, d(2026, 3, 15));
    assert_eq!(updated.description, "Aluguel novo");

    let after = series_views(&conn, today, recurrence_id);
    let pending: Vec<_> = after
        .iter()
        .filter(|item| item.status == TransactionStatus::Pending)
        .collect();
    assert_eq!(pending[0].due_date, d(2026, 3, 15));
    assert_eq!(pending[1].due_date, d(2026, 4, 15));
    assert!(pending.iter().all(|item| item.id != views[1].id));
    assert!(!after.iter().any(|item| item.due_date == d(2026, 2, 10)));
    assert!(!after.iter().any(|item| item.due_date == d(2026, 4, 10)));
    assert_eq!(after[0].status, TransactionStatus::Done);
    let unique: std::collections::HashSet<_> = after.iter().map(|item| item.due_date).collect();
    assert_eq!(unique.len(), after.len());

    // Alterar a frequência para anual recalcula as ocorrências futuras.
    let mut annual = payable("Aluguel novo", 160_000, d(2026, 3, 15));
    annual.recurrence = Some(meu_fluxo_core::models::RecurrenceInput {
        frequency: RecurrenceFrequency::Yearly,
        end_date: None,
    });
    commitments::update_series(&mut conn, third_id, &annual, today).unwrap();
    let after_annual = series_views(&conn, today, recurrence_id);
    assert!(after_annual.iter().any(|item| item.due_date == d(2027, 3, 15)));
    assert!(after_annual.iter().any(|item| item.due_date == d(2035, 3, 15)));
    assert!(!after_annual.iter().any(|item| item.due_date == d(2026, 4, 15)));
    let unique_after: std::collections::HashSet<_> =
        after_annual.iter().map(|item| item.due_date).collect();
    assert_eq!(unique_after.len(), after_annual.len());
}

#[test]
fn cancela_recorrencia_e_preserva_historico() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 2, 15);
    let input = recurring(
        payable("Streaming", 3_000, d(2026, 1, 10)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    let february = views.iter().find(|item| item.due_date == d(2026, 2, 10)).unwrap();
    commitments::set_done(&mut conn, february.id, true, Some(d(2026, 2, 9)), today).unwrap();
    let march = views.iter().find(|item| item.due_date == d(2026, 3, 10)).unwrap();

    commitments::cancel_recurrence(&mut conn, march.id, today).unwrap();
    assert!(!recurrence::get(&conn, recurrence_id).unwrap().active);
    let after = series_views(&conn, today, recurrence_id);
    assert_eq!(after.len(), 2);
    assert_eq!(after[0].due_date, d(2026, 1, 10));
    assert_eq!(after[0].display_status, DisplayStatus::Overdue);
    assert_eq!(after[1].due_date, d(2026, 2, 10));
    assert_eq!(after[1].status, TransactionStatus::Done);
    assert_eq!(commitments::ensure_recurrences(&mut conn, d(2026, 6, 1)).unwrap(), 0);
    assert_eq!(series_views(&conn, d(2026, 6, 1), recurrence_id).len(), 2);
}

#[test]
fn exclui_serie_inteira_mas_preserva_realizados() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 1, 1);
    let input = recurring(
        payable("Curso", 20_000, d(2026, 1, 5)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let views = series_views(&conn, today, recurrence_id);
    commitments::set_done(&mut conn, views[0].id, true, Some(d(2026, 1, 5)), today).unwrap();

    commitments::delete_series(&mut conn, views[2].id).unwrap();
    let after = series_views(&conn, today, recurrence_id);
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].status, TransactionStatus::Done);
    assert_eq!(commitments::ensure_recurrences(&mut conn, d(2027, 1, 1)).unwrap(), 0);
    let active = transactions::list_views(
        &conn,
        &TransactionFilter {
            status: Some(StatusFilter::Pending),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert!(active.is_empty());
}

#[test]
fn geracao_automatica_cria_ocorrencias_futuras_quando_o_horizonte_avanca() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 1, 1);
    let input = recurring(
        payable("Plano", 2_500, d(2026, 1, 20)),
        RecurrenceFrequency::Monthly,
        None,
    );
    let first_id = commitments::create(&mut conn, &input, today).unwrap();
    let recurrence_id = transactions::get(&conn, first_id).unwrap().recurrence_id.unwrap();
    let initial = series_views(&conn, today, recurrence_id).len();
    assert_eq!(initial, 24); // jan/2026 a dez/2027

    // Ao avançar o horizonte, novas ocorrências são geradas sem duplicidade.
    let generated = recurrence_service::ensure_all(&mut conn, d(2026, 6, 1)).unwrap();
    assert_eq!(generated, 5); // jan a mai/2028
    assert_eq!(series_views(&conn, d(2026, 6, 1), recurrence_id).len(), 29);

    // Depois de cancelar, nenhuma nova ocorrência é gerada.
    commitments::cancel_recurrence(&mut conn, first_id, d(2026, 6, 1)).unwrap();
    let generated_after_cancel = recurrence_service::ensure_all(&mut conn, d(2026, 12, 1)).unwrap();
    assert_eq!(generated_after_cancel, 0);
}

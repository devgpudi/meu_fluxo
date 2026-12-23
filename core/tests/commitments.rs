mod common;

use common::*;
use meu_fluxo_core::db;
use meu_fluxo_core::models::{
    CommitmentType, DisplayStatus, RecurrenceFrequency, StatusFilter, TransactionFilter,
    TransactionStatus,
};
use meu_fluxo_core::repositories::{categories, transactions};
use meu_fluxo_core::services::{commitments, dashboard, recurrence};
use meu_fluxo_core::utils::format_brl;

#[test]
fn cria_edita_e_exclui_compromisso() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 15);
    let category = category_id(&conn, "Salário");
    let mut input = receivable("Salário de junho", 350_000, d(2026, 6, 20));
    input.category_id = Some(category);
    input.notes = "Pagamento mensal".to_string();
    input.reminders_enabled = true;
    input.reminder_days = vec![1, 0, 1];

    let id = commitments::create(&mut conn, &input, today).unwrap();
    let view = transactions::get_view(&conn, id, today).unwrap();
    assert_eq!(view.description, "Salário de junho");
    assert_eq!(view.amount_cents, 350_000);
    assert_eq!(format_brl(view.amount_cents), "R$ 3.500,00");
    assert_eq!(view.commitment_type, CommitmentType::Receivable);
    assert_eq!(view.display_status, DisplayStatus::Pending);
    assert_eq!(view.category_name.as_deref(), Some("Salário"));
    assert_eq!(view.reminder_days, vec![0, 1]);
    assert!(view.reminder_enabled);
    assert!(!view.is_recurring);

    let reminders = transactions::get_reminder_settings(&conn, id).unwrap();
    assert!(reminders.enabled);
    assert_eq!(reminders.days_before, vec![0, 1]);

    let mut edit = payable("Conta de energia", 18_990, d(2026, 6, 22));
    edit.category_id = Some(category_id(&conn, "Energia"));
    edit.notes = "Casa".to_string();
    let updated = commitments::update_single(&mut conn, id, &edit, today).unwrap();
    assert_eq!(updated.commitment_type, CommitmentType::Payable);
    assert_eq!(updated.description, "Conta de energia");
    assert_eq!(updated.amount_cents, 18_990);
    assert_eq!(updated.category_name.as_deref(), Some("Energia"));
    assert_eq!(updated.notes, "Casa");
    assert_eq!(updated.due_date, d(2026, 6, 22));
    assert!(updated.reminder_days.is_empty());

    commitments::delete_single(&mut conn, id).unwrap();
    assert!(transactions::get(&conn, id).is_err());
    let list = transactions::list_views(&conn, &TransactionFilter::default(), today).unwrap();
    assert!(list.is_empty());

    // O registro permanece no banco (exclusão lógica), preservando o histórico.
    let raw = transactions::get_any(&conn, id).unwrap();
    assert!(raw.deleted_at.is_some());
}

#[test]
fn valida_dados_do_compromisso() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 15);

    let mut invalid = receivable("", 100, today);
    assert!(commitments::create(&mut conn, &invalid, today).is_err());

    invalid = receivable("Teste", 0, today);
    assert!(commitments::create(&mut conn, &invalid, today).is_err());

    invalid = with_reminders(receivable("Teste", 100, today), vec![2]);
    assert!(commitments::create(&mut conn, &invalid, today).is_err());

    let mut empty_reminders = receivable("Teste", 100, today);
    empty_reminders.reminders_enabled = true;
    assert!(commitments::create(&mut conn, &empty_reminders, today).is_err());

    let mut wrong_category = receivable("Teste", 100, today);
    wrong_category.category_id = Some(category_id(&conn, "Energia"));
    assert!(commitments::create(&mut conn, &wrong_category, today).is_err());

    let invalid_recurrence = recurring(
        receivable("Teste", 100, d(2026, 6, 15)),
        RecurrenceFrequency::Monthly,
        Some(d(2026, 6, 1)),
    );
    assert!(commitments::create(&mut conn, &invalid_recurrence, today).is_err());

    assert!(commitments::update_single(&mut conn, 999, &receivable("X", 1, today), today).is_err());
}

#[test]
fn marca_como_realizado_e_identifica_atrasos() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 15);
    let id = commitments::create(
        &mut conn,
        &payable("Internet", 12_000, d(2026, 6, 10)),
        today,
    )
    .unwrap();

    let view = transactions::get_view(&conn, id, today).unwrap();
    assert_eq!(view.display_status, DisplayStatus::Overdue);
    assert_eq!(view.status, TransactionStatus::Pending);

    let overdue = transactions::list_views(
        &conn,
        &TransactionFilter {
            status: Some(StatusFilter::Overdue),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert_eq!(overdue.len(), 1);

    let done = commitments::set_done(&mut conn, id, true, Some(d(2026, 6, 12)), today).unwrap();
    assert_eq!(done.status, TransactionStatus::Done);
    assert_eq!(done.display_status, DisplayStatus::Done);
    assert_eq!(done.effective_date, Some(d(2026, 6, 12)));

    // Compromissos realizados não voltam automaticamente para pendentes.
    recurrence::ensure_all(&mut conn, d(2026, 7, 1)).unwrap();
    let persisted = transactions::get_view(&conn, id, d(2026, 7, 1)).unwrap();
    assert_eq!(persisted.status, TransactionStatus::Done);
    assert_eq!(persisted.effective_date, Some(d(2026, 6, 12)));

    // Desfazer é uma ação explícita do usuário.
    let reopened = commitments::set_done(&mut conn, id, false, None, today).unwrap();
    assert_eq!(reopened.status, TransactionStatus::Pending);
    assert_eq!(reopened.effective_date, None);
    assert_eq!(reopened.display_status, DisplayStatus::Overdue);

    let done_again = commitments::set_done(&mut conn, id, true, None, today).unwrap();
    assert_eq!(done_again.effective_date, Some(today));

    let pending = transactions::list_views(
        &conn,
        &TransactionFilter {
            status: Some(StatusFilter::Pending),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert!(pending.is_empty());
    let history = transactions::list_views(
        &conn,
        &TransactionFilter {
            status: Some(StatusFilter::Done),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert_eq!(history.len(), 1);
}

#[test]
fn filtra_por_tipo_categoria_periodo_status_e_descricao() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 15);
    let salary = category_id(&conn, "Salário");
    let energy = category_id(&conn, "Energia");

    let mut a = receivable("Salário", 300_000, d(2026, 6, 5));
    a.category_id = Some(salary);
    let mut b = payable("Energia elétrica", 20_000, d(2026, 6, 20));
    b.category_id = Some(energy);
    let c = payable("Internet fibra", 10_000, d(2026, 7, 2));

    let id_a = commitments::create(&mut conn, &a, today).unwrap();
    let id_b = commitments::create(&mut conn, &b, today).unwrap();
    let id_c = commitments::create(&mut conn, &c, today).unwrap();
    commitments::set_done(&mut conn, id_b, true, Some(d(2026, 6, 20)), today).unwrap();
    commitments::set_done(&mut conn, id_a, true, Some(d(2026, 6, 5)), d(2026, 6, 15)).unwrap();

    let receivables = transactions::list_views(
        &conn,
        &TransactionFilter {
            commitment_type: Some(CommitmentType::Receivable),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert_eq!(receivables.len(), 1);
    assert_eq!(receivables[0].id, id_a);

    let june = transactions::list_views(
        &conn,
        &TransactionFilter {
            start_date: Some(d(2026, 6, 1)),
            end_date: Some(d(2026, 6, 30)),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert_eq!(june.len(), 2);

    let by_category = transactions::list_views(
        &conn,
        &TransactionFilter {
            category_id: Some(energy),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert_eq!(by_category.len(), 1);
    assert_eq!(by_category[0].id, id_b);

    let search = transactions::list_views(
        &conn,
        &TransactionFilter {
            search: Some("fibra".to_string()),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert_eq!(search.len(), 1);
    assert_eq!(search[0].id, id_c);

    let descending = transactions::list_views(
        &conn,
        &TransactionFilter {
            sort_desc: true,
            limit: Some(1),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert_eq!(descending.len(), 1);
    assert_eq!(descending[0].id, id_c);

    let overdue = transactions::list_views(
        &conn,
        &TransactionFilter {
            status: Some(StatusFilter::Overdue),
            ..Default::default()
        },
        today,
    )
    .unwrap();
    assert!(overdue.is_empty());
}

#[test]
fn dashboard_calcula_previsao_e_compromissos_proximos() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 15);

    commitments::create(&mut conn, &receivable("Salário", 500_000, d(2026, 6, 5)), today).unwrap();
    commitments::create(&mut conn, &receivable("Freela", 100_000, d(2026, 6, 20)), today).unwrap();
    commitments::create(&mut conn, &payable("Aluguel", 150_000, d(2026, 6, 10)), today).unwrap();
    let p2 = commitments::create(&mut conn, &payable("Água", 50_000, d(2026, 6, 25)), today).unwrap();
    commitments::set_done(&mut conn, p2, true, Some(d(2026, 6, 14)), today).unwrap();
    let r3 = commitments::create(&mut conn, &receivable("Venda", 20_000, d(2026, 6, 18)), today).unwrap();
    commitments::set_done(&mut conn, r3, true, Some(d(2026, 6, 18)), today).unwrap();
    commitments::create(&mut conn, &receivable("Julho", 999_999, d(2026, 7, 1)), today).unwrap();

    let summary = dashboard::get(&conn, "2026-06", today).unwrap();
    assert_eq!(summary.total_receivable_cents, 620_000);
    assert_eq!(summary.total_payable_cents, 200_000);
    assert_eq!(summary.predicted_result_cents, 420_000);
    assert_eq!(summary.received_cents, 20_000);
    assert_eq!(summary.paid_cents, 50_000);
    assert_eq!(summary.pending_receivable_count, 2);
    assert_eq!(summary.pending_payable_count, 1);
    assert_eq!(summary.overdue_count, 2);
    assert_eq!(summary.overdue_total_cents, 650_000);
    assert_eq!(summary.upcoming_receivables.len(), 2);
    assert_eq!(summary.upcoming_receivables[0].description, "Freela");
    assert_eq!(summary.upcoming_receivables[1].due_date, d(2026, 7, 1));
    assert!(summary.upcoming_payments.is_empty());

    let july = dashboard::get(&conn, "2026-07", today).unwrap();
    assert_eq!(july.total_receivable_cents, 999_999);
    assert_eq!(july.total_payable_cents, 0);
    assert_eq!(july.predicted_result_cents, 999_999);
    assert_eq!(july.overdue_count, 2);

    assert!(dashboard::get(&conn, "2026-13", today).is_err());
}

#[test]
fn categorias_padrao_e_operacoes_de_categoria() {
    let conn = db::open_in_memory().unwrap();
    let all = categories::list(&conn, None).unwrap();
    assert!(all.len() >= 14);
    let receivables = categories::list(&conn, Some(meu_fluxo_core::models::CategoryKind::Receivable)).unwrap();
    assert!(receivables.iter().all(|category| category.name != "Energia"));
    assert!(receivables.iter().any(|category| category.name == "Salário"));

    let created = categories::create(
        &conn,
        &meu_fluxo_core::models::CategoryInput {
            name: "Bônus".to_string(),
            kind: meu_fluxo_core::models::CategoryKind::Receivable,
            color: "#123ABC".to_string(),
        },
    )
    .unwrap();
    assert_eq!(created.color, "#123abc");

    let duplicate = categories::create(
        &conn,
        &meu_fluxo_core::models::CategoryInput {
            name: "Bônus".to_string(),
            kind: meu_fluxo_core::models::CategoryKind::Receivable,
            color: "#123abc".to_string(),
        },
    );
    assert!(duplicate.is_err());

    categories::delete(&conn, created.id).unwrap();
    assert!(categories::get(&conn, created.id).is_err());
}

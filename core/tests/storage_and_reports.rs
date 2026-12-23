mod common;

use std::fs;

use common::*;
use meu_fluxo_core::db;
use meu_fluxo_core::models::{
    CommitmentType, DisplayStatus, RecurrenceFrequency, TransactionFilter, TransactionStatus,
};
use meu_fluxo_core::repositories::{notifications, settings, transactions};
use meu_fluxo_core::services::{backup, commitments, notifications as notification_service, reports};
use tempfile::tempdir;

#[test]
fn persiste_dados_ao_fechar_e_reabrir_o_banco() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("dados").join("meu_fluxo.sqlite");
    let today = d(2026, 6, 15);
    {
        let mut conn = db::open(&path).unwrap();
        assert_eq!(db::schema_version(&conn).unwrap(), db::SCHEMA_VERSION);
        let app_id: i64 = conn
            .pragma_query_value(None, "application_id", |row| row.get(0))
            .unwrap();
        assert_eq!(app_id, db::APPLICATION_ID);

        commitments::create(
            &mut conn,
            &with_reminders(
                receivable("Salário", 400_000, d(2026, 6, 20)),
                vec![0, 1],
            ),
            today,
        )
        .unwrap();
        let mut annual = payable("IPVA", 120_000, d(2026, 6, 30));
        annual.recurrence = Some(meu_fluxo_core::models::RecurrenceInput {
            frequency: RecurrenceFrequency::Yearly,
            end_date: None,
        });
        commitments::create(&mut conn, &annual, today).unwrap();
        let mut app = settings::load(&conn).unwrap();
        app.theme = "dark".to_string();
        app.backup_keep = 10;
        app.notification_sound = false;
        app.reminder_acknowledgement = false;
        settings::save(&conn, &app).unwrap();
    }

    {
        let conn = db::open(&path).unwrap();
        let list = transactions::list_views(&conn, &TransactionFilter::default(), today).unwrap();
        assert_eq!(list.len(), 11); // salário + 10 ocorrências anuais (2026 a 2035)
        assert!(list.iter().any(|item| item.description == "Salário"));
        let ipva: Vec<_> = list.iter().filter(|item| item.description == "IPVA").collect();
        assert_eq!(ipva.len(), 10);
        assert!(ipva.iter().all(|item| item.recurrence_frequency == Some(RecurrenceFrequency::Yearly)));

        let app = settings::load(&conn).unwrap();
        assert_eq!(app.theme, "dark");
        assert_eq!(app.backup_keep, 10);
        assert!(!app.notification_sound);
        assert!(!app.reminder_acknowledgement);
    }
}

#[test]
fn lembretes_locais_nao_sao_duplicados_e_respeitam_configuracao() {
    let mut conn = db::open_in_memory().unwrap();
    let due = d(2026, 6, 13);
    let today = d(2026, 6, 10);
    let payable_id = commitments::create(
        &mut conn,
        &with_reminders(payable("Aluguel", 150_000, due), vec![0, 1, 3, 5, 7]),
        today,
    )
    .unwrap();

    let first = notification_service::take_due(&conn, today).unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].days_before, 3);
    assert_eq!(first[0].transaction_id, payable_id);
    assert_eq!(first[0].scheduled_date, today);
    assert!(first[0].title.contains("Pagamento"));
    assert!(first[0].body.contains("vence em 3 dias"));
    assert!(first[0].body.contains("R$ 1.500,00"));
    assert!(first[0].body.contains("13/06/2026"));

    assert!(notification_service::take_due(&conn, today).unwrap().is_empty());
    assert!(notification_service::take_due(&conn, d(2026, 6, 11)).unwrap().is_empty());

    let second = notification_service::take_due(&conn, d(2026, 6, 12)).unwrap();
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].days_before, 1);
    assert!(second[0].body.contains("vence amanhã"));

    let third = notification_service::take_due(&conn, due).unwrap();
    assert_eq!(third.len(), 1);
    assert_eq!(third[0].days_before, 0);
    assert!(third[0].body.contains("vence hoje"));

    assert_eq!(notifications::history_count(&conn, payable_id).unwrap(), 3);
    assert!(notification_service::take_due(&conn, d(2026, 6, 20)).unwrap().is_empty());

    // Compromisso realizado não gera lembrete.
    let done_id = commitments::create(
        &mut conn,
        &with_reminders(payable("Internet", 9_900, d(2026, 6, 20)), vec![1]),
        d(2026, 6, 19),
    )
    .unwrap();
    commitments::set_done(&mut conn, done_id, true, Some(d(2026, 6, 18)), d(2026, 6, 19)).unwrap();
    assert!(notification_service::take_due(&conn, d(2026, 6, 19)).unwrap().is_empty());

    // Lembretes globais desativados.
    let mut app = settings::load(&conn).unwrap();
    app.reminders_enabled = false;
    settings::save(&conn, &app).unwrap();
    let target_id = commitments::create(
        &mut conn,
        &with_reminders(receivable("Bônus", 50_000, d(2026, 6, 25)), vec![1]),
        d(2026, 6, 24),
    )
    .unwrap();
    assert!(notification_service::take_due(&conn, d(2026, 6, 24)).unwrap().is_empty());
    app.reminders_enabled = true;
    settings::save(&conn, &app).unwrap();
    let enabled = notification_service::take_due(&conn, d(2026, 6, 24)).unwrap();
    assert_eq!(enabled.len(), 1);
    assert_eq!(enabled[0].transaction_id, target_id);
    assert!(enabled[0].title.contains("Recebimento"));
}

#[test]
fn lembretes_exigem_ciencia_e_respeitam_adiamento() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 10);
    let due_id = commitments::create(
        &mut conn,
        &with_reminders(payable("Aluguel", 150_000, d(2026, 6, 13)), vec![3]),
        today,
    )
    .unwrap();

    let due = notification_service::take_due(&conn, today).unwrap();
    assert_eq!(due.len(), 1);

    let pending = notification_service::pending_acknowledgements(&conn, 1_000).unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].transaction_id, due_id);
    assert_eq!(pending[0].description, "Aluguel");
    assert_eq!(pending[0].amount_cents, 150_000);
    assert_eq!(pending[0].due_date, d(2026, 6, 13));
    assert_eq!(pending[0].days_before, 3);
    let reminder_id = pending[0].id;

    notification_service::snooze(&conn, reminder_id, 2_000).unwrap();
    assert!(notification_service::pending_acknowledgements(&conn, 1_500)
        .unwrap()
        .is_empty());
    assert_eq!(
        notification_service::pending_acknowledgements(&conn, 2_000)
            .unwrap()
            .len(),
        1
    );

    notification_service::snooze_due(&conn, 2_000, 3_000).unwrap();
    assert!(notification_service::pending_acknowledgements(&conn, 2_500)
        .unwrap()
        .is_empty());
    assert_eq!(
        notification_service::pending_acknowledgements(&conn, 3_000)
            .unwrap()
            .len(),
        1
    );

    notification_service::acknowledge(&conn, reminder_id).unwrap();
    assert!(notification_service::pending_acknowledgements(&conn, 3_000)
        .unwrap()
        .is_empty());

    // Com a confirmação desativada, o lembrete é registrado como já ciente.
    let mut app = settings::load(&conn).unwrap();
    app.reminder_acknowledgement = false;
    settings::save(&conn, &app).unwrap();
    commitments::create(
        &mut conn,
        &with_reminders(receivable("Bônus", 50_000, d(2026, 6, 15)), vec![5]),
        today,
    )
    .unwrap();
    let fired = notification_service::take_due(&conn, today).unwrap();
    assert_eq!(fired.len(), 1);
    assert!(notification_service::pending_acknowledgements(&conn, 100)
        .unwrap()
        .is_empty());
}

#[test]
fn relatorios_calculam_totais_comparativo_e_exportam_csv() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 15);

    let mut salary = receivable("Salário; bônus", 500_000, d(2026, 6, 5));
    salary.category_id = Some(category_id(&conn, "Salário"));
    let salary_id = commitments::create(&mut conn, &salary, today).unwrap();
    commitments::set_done(&mut conn, salary_id, true, Some(d(2026, 6, 5)), today).unwrap();

    let mut freelance = receivable("Freela \"site\"", 100_000, d(2026, 6, 20));
    freelance.category_id = Some(category_id(&conn, "Serviços prestados"));
    commitments::create(&mut conn, &freelance, today).unwrap();

    let mut energy = payable("Energia", 20_000, d(2026, 6, 10));
    energy.category_id = Some(category_id(&conn, "Energia"));
    commitments::create(&mut conn, &energy, today).unwrap();

    let water_id = commitments::create(&mut conn, &payable("Água", 5_000, d(2026, 6, 25)), today).unwrap();
    commitments::set_done(&mut conn, water_id, true, Some(d(2026, 6, 14)), today).unwrap();

    let internet_id = commitments::create(&mut conn, &payable("Internet", 10_000, d(2026, 7, 5)), today).unwrap();
    let _ = internet_id;

    let summary = reports::summary(&conn, d(2026, 6, 1), d(2026, 6, 30), today).unwrap();
    assert_eq!(summary.receivable.total_cents, 600_000);
    assert_eq!(summary.receivable.done_cents, 500_000);
    assert_eq!(summary.receivable.pending_cents, 100_000);
    assert_eq!(summary.receivable.overdue_cents, 0);
    assert_eq!(summary.receivable.count, 2);
    assert_eq!(summary.payable.total_cents, 25_000);
    assert_eq!(summary.payable.done_cents, 5_000);
    assert_eq!(summary.payable.pending_cents, 20_000);
    assert_eq!(summary.payable.overdue_cents, 20_000);
    assert_eq!(summary.payable.overdue_count, 1);
    assert_eq!(summary.result_cents, 575_000);
    let energy_row = summary
        .categories
        .iter()
        .find(|row| row.category_name == "Energia")
        .unwrap();
    assert_eq!(energy_row.total_cents, 20_000);
    assert_eq!(energy_row.commitment_type, CommitmentType::Payable);
    assert_eq!(energy_row.pending_cents, 20_000);

    let comparison = reports::comparison(&conn, d(2026, 6, 1), d(2026, 7, 31)).unwrap();
    assert_eq!(comparison.len(), 2);
    assert_eq!(comparison[0].month, "2026-06");
    assert_eq!(comparison[0].receivable_cents, 600_000);
    assert_eq!(comparison[0].payable_cents, 25_000);
    assert_eq!(comparison[0].result_cents, 575_000);
    assert_eq!(comparison[1].month, "2026-07");
    assert_eq!(comparison[1].result_cents, -10_000);

    let csv = reports::export_csv(
        &conn,
        "receivables",
        d(2026, 6, 1),
        d(2026, 6, 30),
        today,
    )
    .unwrap();
    assert!(csv.starts_with('\u{feff}'));
    assert!(csv.contains("Tipo;Descrição;Categoria;Valor (R$)"));
    assert!(csv.contains("\"Salário; bônus\""));
    assert!(csv.contains("5000,00"));
    assert!(csv.contains("05/06/2026"));
    assert!(csv.contains("Realizado"));
    assert!(csv.contains("\"Freela \"\"site\"\"\""));
    assert!(csv.contains("Pendente"));
    assert!(!csv.contains("Energia"));

    let payables = reports::export_csv(&conn, "payables", d(2026, 6, 1), d(2026, 6, 30), today).unwrap();
    assert!(payables.contains("Energia"));
    assert!(payables.contains("Atrasado"));
    assert!(payables.contains("Água"));
    assert!(!payables.contains("Internet"));

    let pending = reports::export_csv(&conn, "pending", d(2026, 6, 1), d(2026, 6, 30), today).unwrap();
    assert!(pending.contains("Energia"));
    assert!(pending.contains("Freela"));
    assert!(!pending.contains("Salário"));

    let done = reports::export_csv(&conn, "done", d(2026, 6, 1), d(2026, 6, 30), today).unwrap();
    assert!(done.contains("Salário"));
    assert!(done.contains("Água"));
    assert!(!done.contains("Freela"));

    let overdue = reports::export_csv(&conn, "overdue", d(2026, 6, 1), d(2026, 6, 30), today).unwrap();
    assert!(overdue.contains("Energia"));
    assert!(!overdue.contains("Freela"));

    let comparison_csv = reports::export_csv(
        &conn,
        "comparison",
        d(2026, 6, 1),
        d(2026, 7, 31),
        today,
    )
    .unwrap();
    assert!(comparison_csv.contains("Mês;Recebimentos (R$);Pagamentos (R$);Resultado (R$)"));
    assert!(comparison_csv.contains("2026-06;6000,00;250,00;5750,00"));
    assert!(comparison_csv.contains("2026-07;0,00;100,00;-100,00"));

    assert!(reports::export_csv(&conn, "invalido", d(2026, 6, 1), d(2026, 6, 30), today).is_err());
    assert!(reports::summary(&conn, d(2026, 6, 30), d(2026, 6, 1), today).is_err());
}

#[test]
fn backup_e_restauracao_validam_integridade() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("meu_fluxo.sqlite");
    let backup_dir = dir.path().join("backups");
    let safety_dir = dir.path().join("seguranca");
    let today = d(2026, 6, 15);

    let mut conn = db::open(&db_path).unwrap();
    commitments::create(&mut conn, &receivable("Salário", 300_000, d(2026, 6, 20)), today).unwrap();
    commitments::create(&mut conn, &payable("Aluguel", 120_000, d(2026, 6, 10)), today).unwrap();

    let result = backup::create(&conn, &backup_dir, "manual").unwrap();
    assert!(std::path::Path::new(&result.path).is_file());
    assert!(std::path::Path::new(&result.manifest_path).is_file());
    assert_eq!(result.checksum.len(), 64);

    let validation = backup::validate(std::path::Path::new(&result.path)).unwrap();
    assert_eq!(validation.schema_version, db::SCHEMA_VERSION);
    assert_eq!(validation.checksum, result.checksum);

    let listed = backup::list(&backup_dir).unwrap();
    assert_eq!(listed.len(), 1);
    assert!(!listed[0].automatic);
    assert_eq!(listed[0].checksum, result.checksum);

    // Altera o banco atual e restaura o backup.
    commitments::create(&mut conn, &payable("Internet", 10_000, d(2026, 6, 25)), today).unwrap();
    commitments::delete_single(&mut conn, 1).unwrap();
    assert_eq!(
        transactions::list_views(&conn, &TransactionFilter::default(), today)
            .unwrap()
            .len(),
        2
    );

    let restore = backup::restore(
        &mut conn,
        std::path::Path::new(&result.path),
        &safety_dir,
    )
    .unwrap();
    assert!(std::path::Path::new(&restore.safety_backup_path).is_file());
    backup::validate(std::path::Path::new(&restore.safety_backup_path)).unwrap();

    let restored = transactions::list_views(&conn, &TransactionFilter::default(), today).unwrap();
    assert_eq!(restored.len(), 2);
    assert!(restored.iter().any(|item| item.description == "Salário"));
    assert!(restored.iter().any(|item| item.description == "Aluguel"));
    assert!(!restored.iter().any(|item| item.description == "Internet"));

    // Backups continuam funcionando após a restauração.
    let after_restore = backup::create(&conn, &backup_dir, "manual").unwrap();
    backup::validate(std::path::Path::new(&after_restore.path)).unwrap();

    // Manifesto adulterado é rejeitado.
    let manifest_path = std::path::PathBuf::from(&result.manifest_path);
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    manifest["sha256"] = serde_json::Value::String("0".repeat(64));
    fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
    assert!(backup::validate(std::path::Path::new(&result.path)).is_err());

    // Arquivo que não é SQLite é rejeitado.
    let invalid_path = dir.path().join("invalido.sqlite");
    fs::write(&invalid_path, b"isto nao e um banco de dados").unwrap();
    assert!(backup::validate(&invalid_path).is_err());

    // SQLite válido, porém sem as tabelas do aplicativo, é rejeitado.
    let foreign_path = dir.path().join("estranho.sqlite");
    {
        let foreign = rusqlite::Connection::open(&foreign_path).unwrap();
        foreign.execute_batch("CREATE TABLE foo (id INTEGER);").unwrap();
    }
    assert!(backup::validate(&foreign_path).is_err());
}

#[test]
fn backup_automatico_respeita_retencao_e_uma_execucao_por_dia() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("meu_fluxo.sqlite");
    let backup_dir = dir.path().join("backups_auto");
    let mut conn = db::open(&db_path).unwrap();
    let today = d(2026, 6, 15);
    commitments::create(&mut conn, &receivable("Salário", 300_000, today), today).unwrap();

    let mut app = settings::load(&conn).unwrap();
    app.auto_backup_enabled = true;
    app.backup_folder = backup_dir.to_string_lossy().to_string();
    app.backup_keep = 1;
    app.last_auto_backup = String::new();
    settings::save(&conn, &app).unwrap();

    let first = backup::maybe_auto_backup(&conn, &app, today).unwrap();
    assert!(first.is_some());
    let first_path = first.unwrap().path;
    let app_after_first = settings::load(&conn).unwrap();
    assert_eq!(app_after_first.last_auto_backup, "2026-06-15");
    assert!(backup::maybe_auto_backup(&conn, &app_after_first, today).unwrap().is_none());

    // Em outro dia, novo backup automático; retenção remove o mais antigo.
    std::thread::sleep(std::time::Duration::from_millis(5));
    let next_day = d(2026, 6, 16);
    let second = backup::maybe_auto_backup(&conn, &app_after_first, next_day).unwrap();
    assert!(second.is_some());
    let backups = backup::list(&backup_dir).unwrap();
    let autos: Vec<_> = backups.iter().filter(|item| item.automatic).collect();
    assert_eq!(autos.len(), 1);
    assert_ne!(autos[0].path, first_path);
    assert!(!std::path::Path::new(&first_path).exists());
    backup::validate(std::path::Path::new(&autos[0].path)).unwrap();

    let saved = settings::load(&conn).unwrap();
    assert_eq!(saved.last_auto_backup, "2026-06-16");
}

#[test]
fn status_atrasado_e_calculado_pela_data_atual() {
    let mut conn = db::open_in_memory().unwrap();
    let today = d(2026, 6, 15);
    let id = commitments::create(&mut conn, &payable("Conta", 1_000, d(2026, 6, 15)), today).unwrap();
    assert_eq!(
        transactions::get_view(&conn, id, today).unwrap().display_status,
        DisplayStatus::Pending
    );
    assert_eq!(
        transactions::get_view(&conn, id, d(2026, 6, 16)).unwrap().display_status,
        DisplayStatus::Overdue
    );
    let raw = transactions::get(&conn, id).unwrap();
    assert_eq!(raw.status, TransactionStatus::Pending);
}

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension};

use crate::error::{CoreError, Result};

pub const APPLICATION_ID: i64 = 0x4D464C58; // "MFLX"
pub const SCHEMA_VERSION: i64 = 2;

pub const REQUIRED_TABLES: [&str; 6] = [
    "transactions",
    "categories",
    "recurrence_rules",
    "notification_settings",
    "notification_history",
    "application_settings",
];

pub fn open(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(path)?;
    prepare_connection(&conn)?;
    run_migrations(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    prepare_connection(&conn)?;
    run_migrations(&conn)?;
    Ok(conn)
}

pub fn prepare_connection(conn: &Connection) -> Result<()> {
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    let journal_mode: String = conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    if journal_mode.to_lowercase() != "memory" {
        let _ = conn.pragma_update(None, "journal_mode", "WAL");
    }
    let app_id: i64 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
    if app_id == 0 {
        conn.pragma_update(None, "application_id", APPLICATION_ID)?;
    }
    Ok(())
}

pub fn run_migrations(conn: &Connection) -> Result<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current > SCHEMA_VERSION {
        return Err(CoreError::Other(format!(
            "O banco de dados foi criado por uma versão mais nova do Meu Fluxo (schema {current})."
        )));
    }
    if current < 1 {
        conn.execute_batch(MIGRATION_V1)?;
        conn.pragma_update(None, "user_version", 1)?;
    }
    if current < 2 {
        conn.execute_batch(MIGRATION_V2)?;
        conn.pragma_update(None, "user_version", 2)?;
    }
    Ok(())
}

pub fn schema_version(conn: &Connection) -> Result<i64> {
    Ok(conn.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

pub fn has_required_tables(conn: &Connection) -> Result<bool> {
    for table in REQUIRED_TABLES {
        let found: Option<String> = conn
            .query_row(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )
            .optional()?;
        if found.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

const MIGRATION_V1: &str = r#"
CREATE TABLE IF NOT EXISTS categories (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('receivable', 'payable', 'both')),
    color       TEXT NOT NULL DEFAULT '#64748b',
    created_at  TEXT NOT NULL,
    UNIQUE (name, kind)
);

CREATE TABLE IF NOT EXISTS recurrence_rules (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    type              TEXT NOT NULL CHECK (type IN ('receivable', 'payable')),
    description       TEXT NOT NULL,
    amount_cents      INTEGER NOT NULL CHECK (amount_cents > 0),
    category_id       INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    notes             TEXT NOT NULL DEFAULT '',
    frequency         TEXT NOT NULL CHECK (frequency IN ('monthly', 'yearly')),
    start_date        TEXT NOT NULL,
    end_date          TEXT,
    reminders_enabled INTEGER NOT NULL DEFAULT 0 CHECK (reminders_enabled IN (0, 1)),
    reminder_days     TEXT NOT NULL DEFAULT '',
    active            INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS transactions (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    type            TEXT NOT NULL CHECK (type IN ('receivable', 'payable')),
    description     TEXT NOT NULL,
    amount_cents    INTEGER NOT NULL CHECK (amount_cents > 0),
    category_id     INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    due_date        TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'done')),
    effective_date  TEXT,
    notes           TEXT NOT NULL DEFAULT '',
    recurrence_id   INTEGER REFERENCES recurrence_rules(id) ON DELETE SET NULL,
    occurrence_date TEXT,
    is_exception    INTEGER NOT NULL DEFAULT 0 CHECK (is_exception IN (0, 1)),
    deleted_at      TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_transactions_recurrence_occurrence
    ON transactions(recurrence_id, occurrence_date)
    WHERE recurrence_id IS NOT NULL AND occurrence_date IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_transactions_due_date ON transactions(due_date);
CREATE INDEX IF NOT EXISTS idx_transactions_type ON transactions(type);
CREATE INDEX IF NOT EXISTS idx_transactions_status ON transactions(status);
CREATE INDEX IF NOT EXISTS idx_transactions_category ON transactions(category_id);
CREATE INDEX IF NOT EXISTS idx_transactions_deleted ON transactions(deleted_at);
CREATE INDEX IF NOT EXISTS idx_recurrence_rules_active ON recurrence_rules(active);

CREATE TABLE IF NOT EXISTS notification_settings (
    transaction_id INTEGER PRIMARY KEY REFERENCES transactions(id) ON DELETE CASCADE,
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    days_before    TEXT NOT NULL DEFAULT '0',
    updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS notification_history (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    days_before    INTEGER NOT NULL,
    scheduled_date TEXT NOT NULL,
    sent_at        TEXT NOT NULL,
    UNIQUE (transaction_id, days_before, scheduled_date)
);

CREATE INDEX IF NOT EXISTS idx_notification_history_transaction
    ON notification_history(transaction_id);

CREATE TABLE IF NOT EXISTS application_settings (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO categories (name, kind, color, created_at) VALUES
    ('Salário', 'receivable', '#0f766e', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Serviços prestados', 'receivable', '#2563eb', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Aluguéis recebidos', 'receivable', '#7c3aed', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Comissões', 'receivable', '#db2777', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Vendas', 'receivable', '#ca8a04', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Outros recebimentos', 'receivable', '#64748b', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Água', 'payable', '#0284c7', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Energia', 'payable', '#d97706', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Internet', 'payable', '#4f46e5', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Aluguel', 'payable', '#9333ea', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Condomínio', 'payable', '#0d9488', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Mensalidades', 'payable', '#be123c', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Financiamentos', 'payable', '#b45309', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('Outros pagamentos', 'payable', '#64748b', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));

INSERT OR IGNORE INTO application_settings (key, value, updated_at) VALUES
    ('theme', 'light', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('reminders_enabled', 'true', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('notification_sound', 'true', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('reminder_acknowledgement', 'true', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('run_in_background', 'true', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('auto_backup_enabled', 'false', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('backup_folder', '', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('backup_keep', '20', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('last_auto_backup', '', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));
"#;

const MIGRATION_V2: &str = r#"
ALTER TABLE notification_history ADD COLUMN acknowledged_at TEXT;
ALTER TABLE notification_history ADD COLUMN snoozed_until INTEGER;

-- Lembretes já disparados antes desta versão são tratados como cientes.
UPDATE notification_history SET acknowledged_at = sent_at WHERE acknowledged_at IS NULL;
"#;

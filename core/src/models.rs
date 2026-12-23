use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommitmentType {
    Receivable,
    Payable,
}

impl CommitmentType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Receivable => "receivable",
            Self::Payable => "payable",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Receivable => "Recebimento",
            Self::Payable => "Pagamento",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "receivable" => Ok(Self::Receivable),
            "payable" => Ok(Self::Payable),
            other => Err(CoreError::validation(format!(
                "Tipo de compromisso inválido: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CategoryKind {
    Receivable,
    Payable,
    Both,
}

impl CategoryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Receivable => "receivable",
            Self::Payable => "payable",
            Self::Both => "both",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Receivable => "Recebimentos",
            Self::Payable => "Pagamentos",
            Self::Both => "Ambos",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "receivable" => Ok(Self::Receivable),
            "payable" => Ok(Self::Payable),
            "both" => Ok(Self::Both),
            other => Err(CoreError::validation(format!(
                "Tipo de categoria inválido: {other}"
            ))),
        }
    }

    pub fn accepts(self, commitment: CommitmentType) -> bool {
        match self {
            Self::Both => true,
            Self::Receivable => commitment == CommitmentType::Receivable,
            Self::Payable => commitment == CommitmentType::Payable,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionStatus {
    Pending,
    Done,
}

impl TransactionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Done => "done",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "pending" => Ok(Self::Pending),
            "done" => Ok(Self::Done),
            other => Err(CoreError::validation(format!(
                "Status de compromisso inválido: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DisplayStatus {
    Pending,
    Done,
    Overdue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecurrenceFrequency {
    Monthly,
    Yearly,
}

impl RecurrenceFrequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Monthly => "Mensal",
            Self::Yearly => "Anual",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "monthly" => Ok(Self::Monthly),
            "yearly" => Ok(Self::Yearly),
            other => Err(CoreError::validation(format!(
                "Frequência de recorrência inválida: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusFilter {
    All,
    Pending,
    Done,
    Overdue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: CategoryKind,
    pub color: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct Transaction {
    pub id: i64,
    pub commitment_type: CommitmentType,
    pub description: String,
    pub amount_cents: i64,
    pub category_id: Option<i64>,
    pub due_date: NaiveDate,
    pub status: TransactionStatus,
    pub effective_date: Option<NaiveDate>,
    pub notes: String,
    pub recurrence_id: Option<i64>,
    pub occurrence_date: Option<NaiveDate>,
    pub is_exception: bool,
    pub deleted_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionView {
    pub id: i64,
    #[serde(rename = "type")]
    pub commitment_type: CommitmentType,
    pub description: String,
    pub amount_cents: i64,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub category_color: Option<String>,
    pub due_date: NaiveDate,
    pub status: TransactionStatus,
    pub display_status: DisplayStatus,
    pub effective_date: Option<NaiveDate>,
    pub notes: String,
    pub recurrence_id: Option<i64>,
    pub occurrence_date: Option<NaiveDate>,
    pub is_exception: bool,
    pub is_recurring: bool,
    pub recurrence_frequency: Option<RecurrenceFrequency>,
    pub recurrence_end_date: Option<NaiveDate>,
    pub reminder_enabled: bool,
    pub reminder_days: Vec<u32>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurrenceInput {
    pub frequency: RecurrenceFrequency,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitmentInput {
    #[serde(rename = "type")]
    pub commitment_type: CommitmentType,
    pub description: String,
    pub amount_cents: i64,
    pub category_id: Option<i64>,
    pub due_date: NaiveDate,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub recurrence: Option<RecurrenceInput>,
    #[serde(default)]
    pub reminders_enabled: bool,
    #[serde(default)]
    pub reminder_days: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurrenceRule {
    pub id: i64,
    #[serde(rename = "type")]
    pub commitment_type: CommitmentType,
    pub description: String,
    pub amount_cents: i64,
    pub category_id: Option<i64>,
    pub notes: String,
    pub frequency: RecurrenceFrequency,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub reminders_enabled: bool,
    pub reminder_days: Vec<u32>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionFilter {
    #[serde(rename = "type")]
    pub commitment_type: Option<CommitmentType>,
    pub category_id: Option<i64>,
    pub status: Option<StatusFilter>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub search: Option<String>,
    pub limit: Option<u32>,
    #[serde(default)]
    pub sort_desc: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub month: String,
    pub total_receivable_cents: i64,
    pub total_payable_cents: i64,
    pub predicted_result_cents: i64,
    pub received_cents: i64,
    pub paid_cents: i64,
    pub pending_receivable_count: i64,
    pub pending_payable_count: i64,
    pub overdue_count: i64,
    pub overdue_total_cents: i64,
    pub upcoming_receivables: Vec<TransactionView>,
    pub upcoming_payments: Vec<TransactionView>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportSide {
    pub total_cents: i64,
    pub done_cents: i64,
    pub pending_cents: i64,
    pub overdue_cents: i64,
    pub count: i64,
    pub done_count: i64,
    pub pending_count: i64,
    pub overdue_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCategoryRow {
    pub category_id: Option<i64>,
    pub category_name: String,
    #[serde(rename = "type")]
    pub commitment_type: CommitmentType,
    pub total_cents: i64,
    pub done_cents: i64,
    pub pending_cents: i64,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportSummary {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub receivable: ReportSide,
    pub payable: ReportSide,
    pub result_cents: i64,
    pub categories: Vec<ReportCategoryRow>,
    pub monthly: Vec<MonthlyTotals>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyTotals {
    pub month: String,
    pub receivable_cents: i64,
    pub payable_cents: i64,
    pub result_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub reminders_enabled: bool,
    #[serde(default = "default_true")]
    pub notification_sound: bool,
    #[serde(default = "default_true")]
    pub reminder_acknowledgement: bool,
    pub run_in_background: bool,
    pub auto_backup_enabled: bool,
    pub backup_folder: String,
    pub backup_keep: u32,
    pub last_auto_backup: String,
}

fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            reminders_enabled: true,
            notification_sound: true,
            reminder_acknowledgement: true,
            run_in_background: true,
            auto_backup_enabled: false,
            backup_folder: String::new(),
            backup_keep: 20,
            last_auto_backup: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderNotification {
    pub transaction_id: i64,
    pub days_before: u32,
    pub scheduled_date: NaiveDate,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingReminder {
    pub id: i64,
    pub transaction_id: i64,
    #[serde(rename = "type")]
    pub commitment_type: CommitmentType,
    pub description: String,
    pub amount_cents: i64,
    pub due_date: NaiveDate,
    pub days_before: u32,
    pub scheduled_date: NaiveDate,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub path: String,
    pub file_name: String,
    pub created_at: String,
    pub size_bytes: u64,
    pub checksum: String,
    pub automatic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub path: String,
    pub manifest_path: String,
    pub created_at: String,
    pub size_bytes: u64,
    pub checksum: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub restored_from: String,
    pub safety_backup_path: String,
    pub restored_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupValidation {
    pub path: String,
    pub created_at: String,
    pub size_bytes: u64,
    pub checksum: String,
    pub schema_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryInput {
    pub name: String,
    pub kind: CategoryKind,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderSettings {
    pub enabled: bool,
    pub days_before: Vec<u32>,
}

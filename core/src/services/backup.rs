use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{Local, NaiveDate};
use rusqlite::backup::Backup;
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::db;
use crate::error::{CoreError, Result};
use crate::models::{AppSettings, BackupInfo, BackupResult, BackupValidation, RestoreResult};
use crate::repositories::settings;
use crate::utils::{date_to_iso, now_iso};

const APP_NAME: &str = "Meu Fluxo";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupManifest {
    app: String,
    version: String,
    created_at: String,
    schema_version: i64,
    application_id: i64,
    size_bytes: u64,
    sha256: String,
    automatic: bool,
}

pub fn create(conn: &Connection, dest_dir: &Path, label: &str) -> Result<BackupResult> {
    if dest_dir.as_os_str().is_empty() {
        return Err(CoreError::validation("Selecione uma pasta para o backup."));
    }
    fs::create_dir_all(dest_dir)?;
    let safe_label: String = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let label = if safe_label.trim_matches('_').is_empty() {
        "manual".to_string()
    } else {
        safe_label
    };
    let now = Local::now();
    let base = format!("meu_fluxo_{}_{}", label, now.format("%Y%m%d_%H%M%S_%3f"));
    let mut path = dest_dir.join(format!("{base}.sqlite"));
    let mut suffix = 1;
    while path.exists() {
        path = dest_dir.join(format!("{base}_{suffix}.sqlite"));
        suffix += 1;
    }

    conn.execute("VACUUM INTO ?1", params![path.to_string_lossy().to_string()])?;

    let size_bytes = fs::metadata(&path)?.len();
    let checksum = sha256_file(&path)?;
    let created_at = now_iso();
    let manifest = BackupManifest {
        app: APP_NAME.to_string(),
        version: APP_VERSION.to_string(),
        created_at: created_at.clone(),
        schema_version: db::schema_version(conn)?,
        application_id: db::APPLICATION_ID,
        size_bytes,
        sha256: checksum.clone(),
        automatic: label == "auto",
    };
    let manifest_path = path.with_extension("json");
    fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest)?)?;

    Ok(BackupResult {
        path: path.to_string_lossy().to_string(),
        manifest_path: manifest_path.to_string_lossy().to_string(),
        created_at,
        size_bytes,
        checksum,
    })
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn validate(path: &Path) -> Result<BackupValidation> {
    if !path.is_file() {
        return Err(CoreError::validation("Arquivo de backup não encontrado."));
    }
    let metadata = fs::metadata(path)?;
    if metadata.len() == 0 {
        return Err(CoreError::validation("O arquivo de backup está vazio."));
    }

    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if integrity.to_lowercase() != "ok" {
        return Err(CoreError::validation(format!(
            "O backup está corrompido: {integrity}"
        )));
    }
    if !db::has_required_tables(&conn)? {
        return Err(CoreError::validation(
            "O arquivo selecionado não é um backup válido do Meu Fluxo.",
        ));
    }
    let schema_version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if schema_version > db::SCHEMA_VERSION {
        return Err(CoreError::validation(
            "Este backup foi criado por uma versão mais recente do Meu Fluxo.",
        ));
    }
    if schema_version < 1 {
        return Err(CoreError::validation(
            "O backup não possui uma versão de esquema reconhecida.",
        ));
    }
    let application_id: i64 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
    if application_id != 0 && application_id != db::APPLICATION_ID {
        return Err(CoreError::validation(
            "O arquivo selecionado não pertence ao Meu Fluxo.",
        ));
    }
    drop(conn);

    let checksum = sha256_file(path)?;
    let manifest_path = path.with_extension("json");
    if manifest_path.is_file() {
        let manifest: BackupManifest = serde_json::from_slice(&fs::read(&manifest_path)?)
            .map_err(|_| {
                CoreError::validation("O manifesto do backup está inválido ou corrompido.")
            })?;
        if manifest.sha256 != checksum || manifest.size_bytes != metadata.len() {
            return Err(CoreError::validation(
                "A soma de verificação do backup não confere com o manifesto.",
            ));
        }
    }

    let created_at = fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .map(|time| chrono::DateTime::<Local>::from(time).to_rfc3339())
        .unwrap_or_else(now_iso);

    Ok(BackupValidation {
        path: path.to_string_lossy().to_string(),
        created_at,
        size_bytes: metadata.len(),
        checksum,
        schema_version,
    })
}

pub fn restore(conn: &mut Connection, backup_path: &Path, safety_dir: &Path) -> Result<RestoreResult> {
    validate(backup_path)?;
    let safety = create(conn, safety_dir, "pre_restore")?;

    let source = Connection::open_with_flags(backup_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    {
        let backup = Backup::new(&source, &mut *conn)?;
        backup.run_to_completion(100, Duration::from_millis(5), None)?;
    }
    drop(source);

    db::prepare_connection(conn)?;
    db::run_migrations(conn)?;
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if integrity.to_lowercase() != "ok" {
        return Err(CoreError::Other(format!(
            "A restauração falhou na verificação de integridade: {integrity}"
        )));
    }

    Ok(RestoreResult {
        restored_from: backup_path.to_string_lossy().to_string(),
        safety_backup_path: safety.path,
        restored_at: now_iso(),
    })
}

pub fn list(dest_dir: &Path) -> Result<Vec<BackupInfo>> {
    if !dest_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut backups = Vec::new();
    for entry in fs::read_dir(dest_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|value| value.to_str()) != Some("sqlite") {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_string();
        let metadata = entry.metadata()?;
        let manifest_path = path.with_extension("json");
        let manifest = fs::read(&manifest_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<BackupManifest>(&bytes).ok());
        let created_at = manifest
            .as_ref()
            .map(|value| value.created_at.clone())
            .or_else(|| {
                metadata
                    .modified()
                    .ok()
                    .map(|time| chrono::DateTime::<Local>::from(time).to_rfc3339())
            })
            .unwrap_or_else(now_iso);
        let checksum = manifest
            .as_ref()
            .map(|value| value.sha256.clone())
            .unwrap_or_default();
        backups.push(BackupInfo {
            path: path.to_string_lossy().to_string(),
            file_name: file_name.clone(),
            created_at,
            size_bytes: metadata.len(),
            checksum,
            automatic: file_name.contains("_auto_"),
        });
    }
    backups.sort_by(|a, b| b.file_name.cmp(&a.file_name));
    Ok(backups)
}

pub fn prune_auto(dest_dir: &Path, keep: u32) -> Result<usize> {
    let keep = keep.max(1) as usize;
    let backups: Vec<BackupInfo> = list(dest_dir)?
        .into_iter()
        .filter(|backup| backup.automatic)
        .collect();
    let mut removed = 0;
    for backup in backups.into_iter().skip(keep) {
        let path = PathBuf::from(&backup.path);
        if path.is_file() {
            fs::remove_file(&path)?;
            removed += 1;
        }
        let manifest_path = path.with_extension("json");
        if manifest_path.is_file() {
            fs::remove_file(manifest_path)?;
        }
    }
    Ok(removed)
}

pub fn maybe_auto_backup(
    conn: &Connection,
    settings_value: &AppSettings,
    today: NaiveDate,
) -> Result<Option<BackupResult>> {
    if !settings_value.auto_backup_enabled {
        return Ok(None);
    }
    let folder = settings_value.backup_folder.trim();
    if folder.is_empty() {
        return Ok(None);
    }
    if settings_value.last_auto_backup == date_to_iso(today) {
        return Ok(None);
    }
    let result = create(conn, Path::new(folder), "auto")?;
    settings::set(conn, "last_auto_backup", &date_to_iso(today))?;
    prune_auto(Path::new(folder), settings_value.backup_keep)?;
    Ok(Some(result))
}

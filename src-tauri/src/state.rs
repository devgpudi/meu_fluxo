use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::error::{ApiError, ApiResult};

pub struct AppState {
    pub db: Mutex<Connection>,
    pub db_path: PathBuf,
    pub data_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub quitting: AtomicBool,
}

impl AppState {
    pub fn new(
        conn: Connection,
        db_path: PathBuf,
        data_dir: PathBuf,
        backups_dir: PathBuf,
    ) -> Self {
        Self {
            db: Mutex::new(conn),
            db_path,
            data_dir,
            backups_dir,
            quitting: AtomicBool::new(false),
        }
    }
}

pub fn lock_db(state: &AppState) -> ApiResult<MutexGuard<'_, Connection>> {
    state
        .db
        .lock()
        .map_err(|_| ApiError::new("O banco de dados está indisponível no momento."))
}

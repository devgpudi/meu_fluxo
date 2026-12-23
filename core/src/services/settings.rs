use rusqlite::Connection;

use crate::error::Result;
use crate::models::AppSettings;
use crate::repositories::settings as repository;

pub fn load(conn: &Connection) -> Result<AppSettings> {
    repository::load(conn)
}

pub fn save(conn: &Connection, settings: &AppSettings) -> Result<AppSettings> {
    repository::save(conn, settings)
}

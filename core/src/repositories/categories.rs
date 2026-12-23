use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::{CoreError, Result};
use crate::models::{Category, CategoryInput, CategoryKind};
use crate::utils::now_iso;

fn map_category(row: &Row<'_>) -> rusqlite::Result<Category> {
    let kind_raw: String = row.get("kind")?;
    let kind = CategoryKind::parse(&kind_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(error))
    })?;
    Ok(Category {
        id: row.get("id")?,
        name: row.get("name")?,
        kind,
        color: row.get("color")?,
        created_at: row.get("created_at")?,
    })
}

pub fn list(conn: &Connection, kind: Option<CategoryKind>) -> Result<Vec<Category>> {
    let mut categories = Vec::new();
    match kind {
        Some(kind) => {
            let mut stmt = conn.prepare(
                "SELECT id, name, kind, color, created_at FROM categories
                 WHERE kind = ?1 OR kind = 'both'
                 ORDER BY name COLLATE NOCASE",
            )?;
            let rows = stmt.query_map([kind.as_str()], map_category)?;
            for row in rows {
                categories.push(row?);
            }
        }
        None => {
            let mut stmt = conn.prepare(
                "SELECT id, name, kind, color, created_at FROM categories
                 ORDER BY kind, name COLLATE NOCASE",
            )?;
            let rows = stmt.query_map([], map_category)?;
            for row in rows {
                categories.push(row?);
            }
        }
    }
    Ok(categories)
}

pub fn get(conn: &Connection, id: i64) -> Result<Category> {
    conn.query_row(
        "SELECT id, name, kind, color, created_at FROM categories WHERE id = ?1",
        [id],
        map_category,
    )
    .optional()?
    .ok_or_else(|| CoreError::not_found("Categoria não encontrada."))
}

pub fn create(conn: &Connection, input: &CategoryInput) -> Result<Category> {
    let name = validate_name(&input.name)?;
    let color = validate_color(&input.color)?;
    let created_at = now_iso();
    let result = conn.execute(
        "INSERT INTO categories (name, kind, color, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![name, input.kind.as_str(), color, created_at],
    );
    match result {
        Ok(_) => {}
        Err(rusqlite::Error::SqliteFailure(error, _))
            if error.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            return Err(CoreError::validation(
                "Já existe uma categoria com esse nome e tipo.",
            ));
        }
        Err(error) => return Err(error.into()),
    }
    get(conn, conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: &CategoryInput) -> Result<Category> {
    get(conn, id)?;
    let name = validate_name(&input.name)?;
    let color = validate_color(&input.color)?;
    let result = conn.execute(
        "UPDATE categories SET name = ?1, kind = ?2, color = ?3 WHERE id = ?4",
        params![name, input.kind.as_str(), color, id],
    );
    match result {
        Ok(_) => {}
        Err(rusqlite::Error::SqliteFailure(error, _))
            if error.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            return Err(CoreError::validation(
                "Já existe uma categoria com esse nome e tipo.",
            ));
        }
        Err(error) => return Err(error.into()),
    }
    get(conn, id)
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    get(conn, id)?;
    conn.execute("DELETE FROM categories WHERE id = ?1", [id])?;
    Ok(())
}

fn validate_name(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CoreError::validation("Informe o nome da categoria."));
    }
    if trimmed.chars().count() > 60 {
        return Err(CoreError::validation(
            "O nome da categoria deve ter no máximo 60 caracteres.",
        ));
    }
    Ok(trimmed.to_string())
}

fn validate_color(color: &str) -> Result<String> {
    let trimmed = color.trim();
    let valid = trimmed.len() == 7
        && trimmed.starts_with('#')
        && trimmed[1..].chars().all(|c| c.is_ascii_hexdigit());
    if valid {
        Ok(trimmed.to_lowercase())
    } else {
        Err(CoreError::validation("Cor da categoria inválida."))
    }
}

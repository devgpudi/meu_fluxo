use tauri::State;

use meu_fluxo_core::models::{Category, CategoryInput, CategoryKind};
use meu_fluxo_core::repositories::categories;

use crate::error::ApiResult;
use crate::state::{lock_db, AppState};

#[tauri::command]
pub fn list_categories(
    state: State<'_, AppState>,
    kind: Option<CategoryKind>,
) -> ApiResult<Vec<Category>> {
    let conn = lock_db(&state)?;
    Ok(categories::list(&conn, kind)?)
}

#[tauri::command]
pub fn create_category(state: State<'_, AppState>, input: CategoryInput) -> ApiResult<Category> {
    let conn = lock_db(&state)?;
    Ok(categories::create(&conn, &input)?)
}

#[tauri::command]
pub fn update_category(
    state: State<'_, AppState>,
    category_id: i64,
    input: CategoryInput,
) -> ApiResult<Category> {
    let conn = lock_db(&state)?;
    Ok(categories::update(&conn, category_id, &input)?)
}

#[tauri::command]
pub fn delete_category(state: State<'_, AppState>, category_id: i64) -> ApiResult<()> {
    let conn = lock_db(&state)?;
    categories::delete(&conn, category_id)?;
    Ok(())
}

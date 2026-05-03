use crate::db::queries;
use crate::db::DbConn;
use crate::models::User;
use tauri::State;

#[tauri::command]
pub fn get_user(db: State<'_, DbConn>) -> Result<User, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::get_user(&conn)
}

#[tauri::command]
pub fn update_user(db: State<'_, DbConn>, name: String, avatar: Option<String>) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::update_user(&conn, &name, avatar.as_deref())
}

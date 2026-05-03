use crate::db::DbConn;
use crate::models::User;
use crate::repository::user_repo;
use tauri::State;

#[tauri::command]
pub fn get_user(db: State<'_, DbConn>) -> Result<User, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    user_repo::get_user(&conn)
}

#[tauri::command]
pub fn update_user(db: State<'_, DbConn>, name: String, avatar: Option<String>) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    user_repo::update_user(&conn, &name, avatar.as_deref())
}

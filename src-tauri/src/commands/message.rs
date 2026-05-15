use crate::db::DbConn;
use crate::models::Message;
use crate::repository::message_repo;
use tauri::State;

#[tauri::command]
pub fn get_messages(db: State<'_, DbConn>, session_id: String) -> Result<Vec<Message>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    message_repo::get_messages(&conn, &session_id)
}

#[tauri::command]
pub fn send_message(db: State<'_, DbConn>, session_id: String, role: String, content: String) -> Result<Message, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    message_repo::create_message(&conn, &session_id, &role, &content)
}

#[tauri::command]
pub fn delete_messages_from(db: State<'_, DbConn>, session_id: String, message_id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    message_repo::delete_messages_from(&conn, &session_id, &message_id)
}

use crate::db::queries;
use crate::db::DbConn;
use crate::models::Message;
use tauri::State;

#[tauri::command]
pub fn get_messages(db: State<'_, DbConn>, session_id: String) -> Result<Vec<Message>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::get_messages(&conn, &session_id)
}

#[tauri::command]
pub fn send_message(db: State<'_, DbConn>, session_id: String, role: String, content: String) -> Result<Message, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::create_message(&conn, &session_id, &role, &content)
}

use crate::db::DbConn;
use crate::models::Session;
use crate::repository::session_repo;
use tauri::State;

#[tauri::command]
pub fn get_sessions(db: State<'_, DbConn>) -> Result<Vec<Session>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    session_repo::get_sessions(&conn)
}

#[tauri::command]
pub fn get_session(db: State<'_, DbConn>, id: String) -> Result<Session, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    session_repo::get_session(&conn, &id)
}

#[tauri::command]
pub fn create_session(db: State<'_, DbConn>, agent_id: Option<String>, title: String) -> Result<Session, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    session_repo::create_session(&conn, agent_id.as_deref(), &title)
}

#[tauri::command]
pub fn update_session(db: State<'_, DbConn>, id: String, title: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    session_repo::update_session(&conn, &id, &title)
}

#[tauri::command]
pub fn update_session_model(db: State<'_, DbConn>, id: String, model_provider: String, model_name: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    session_repo::update_session_model(&conn, &id, &model_provider, &model_name)
}

#[tauri::command]
pub fn delete_session(db: State<'_, DbConn>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    session_repo::delete_session(&conn, &id)
}

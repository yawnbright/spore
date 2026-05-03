use crate::services::llm_client;
use tauri::AppHandle;

#[tauri::command]
pub async fn stream_chat(app: AppHandle, session_id: String, content: String) -> Result<(), String> {
    llm_client::stream_chat(app, session_id, content).await
}

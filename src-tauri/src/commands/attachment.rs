use crate::db::DbConn;
use crate::models::Attachment;
use crate::repository::message_repo;
use tauri::{Manager, State};
use tokio::fs;

#[tauri::command]
pub async fn save_attachment(
    app: tauri::AppHandle,
    db: State<'_, DbConn>,
    message_id: String,
    name: String,
    data: Vec<u8>,
    mime_type: String,
) -> Result<Attachment, String> {
    let attachments_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取数据目录失败: {}", e))?
        .join("attachments");

    let id = uuid::Uuid::new_v4().to_string();
    let att_dir = attachments_dir.join(&id);
    fs::create_dir_all(&att_dir)
        .await
        .map_err(|e| format!("创建附件目录失败: {}", e))?;

    let file_path = att_dir.join(&name);
    fs::write(&file_path, &data)
        .await
        .map_err(|e| format!("写入附件文件失败: {}", e))?;

    let size = data.len() as i64;

    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    message_repo::create_attachment(
        &conn,
        &message_id,
        &name,
        &file_path.to_string_lossy(),
        &mime_type,
        size,
    )
}

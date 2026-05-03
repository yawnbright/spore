use crate::db::queries;
use crate::db::DbConn;
use crate::models::Agent;
use crate::services::agent_loader;
use tauri::{Manager, State};
use std::fs;

#[tauri::command]
pub fn get_agents(db: State<'_, DbConn>) -> Result<Vec<Agent>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::get_agents(&conn)
}

#[tauri::command]
pub fn get_agent(db: State<'_, DbConn>, id: String) -> Result<Agent, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::get_agent(&conn, &id)
}

#[tauri::command]
pub fn import_agent(app: tauri::AppHandle, db: State<'_, DbConn>, dir_path: String) -> Result<Agent, String> {
    let agents_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取数据目录失败: {}", e))?
        .join("agents");

    // Ensure the agents directory exists
    fs::create_dir_all(&agents_dir)
        .map_err(|e| format!("创建 agents 目录失败: {}", e))?;

    let workspace_base = agents_dir.to_string_lossy().to_string();
    let agent = agent_loader::import_agent(&dir_path, &workspace_base)?;

    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::upsert_agent(&conn, &agent)?;

    Ok(agent)
}

#[tauri::command]
pub fn update_agent(
    db: State<'_, DbConn>,
    id: String,
    nickname: Option<String>,
    avatar: Option<String>,
    model_provider: Option<String>,
    model_name: Option<String>,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    queries::update_agent(
        &conn,
        &id,
        nickname.as_deref(),
        avatar.as_deref(),
        model_provider.as_deref(),
        model_name.as_deref(),
    )
}

#[tauri::command]
pub fn remove_agent(_app: tauri::AppHandle, db: State<'_, DbConn>, id: String) -> Result<(), String> {
    // Get agent info before deleting (to know the workspace path)
    let agent = {
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        queries::get_agent(&conn, &id)?
    };

    // Delete from database (cascades sessions + messages)
    {
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        queries::remove_agent(&conn, &id)?;
    }

    // Delete workspace directory
    let workspace = std::path::Path::new(&agent.agent_dir);
    if workspace.exists() {
        fs::remove_dir_all(workspace)
            .map_err(|e| format!("删除工作区失败: {}", e))?;
    }

    Ok(())
}

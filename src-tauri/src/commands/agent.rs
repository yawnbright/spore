use crate::db::DbConn;
use crate::models::{Agent, AgentManifest};
use crate::repository::agent_repo;
use crate::services::{agent_loader, remote_importer};
use chrono::Utc;
use std::path::Path;
use tauri::{Manager, State};
use tokio::fs;

#[tauri::command]
pub fn get_agents(db: State<'_, DbConn>) -> Result<Vec<Agent>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    agent_repo::get_agents(&conn)
}

#[tauri::command]
pub fn get_agent(db: State<'_, DbConn>, id: String) -> Result<Agent, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    agent_repo::get_agent(&conn, &id)
}

#[tauri::command]
pub async fn import_agent(
    app: tauri::AppHandle,
    db: State<'_, DbConn>,
    dir_path: String,
) -> Result<Agent, String> {
    let agents_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取数据目录失败: {}", e))?
        .join("agents");

    fs::create_dir_all(&agents_dir)
        .await
        .map_err(|e| format!("创建 agents 目录失败: {}", e))?;

    let workspace_base = agents_dir.to_string_lossy().to_string();
    let agent = agent_loader::import_agent(&dir_path, &workspace_base).await?;

    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    agent_repo::upsert_agent(&conn, &agent)?;

    Ok(agent)
}

#[tauri::command]
pub async fn import_agent_from_remote(
    app: tauri::AppHandle,
    db: State<'_, DbConn>,
    url: String,
) -> Result<Agent, String> {
    let agents_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取数据目录失败: {}", e))?
        .join("agents");

    fs::create_dir_all(&agents_dir)
        .await
        .map_err(|e| format!("创建 agents 目录失败: {}", e))?;

    let workspace_base = agents_dir.to_string_lossy().to_string();
    let agent = remote_importer::import_from_remote(&url, &workspace_base).await?;

    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    agent_repo::upsert_agent(&conn, &agent)?;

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
    agent_repo::update_agent(
        &conn,
        &id,
        nickname.as_deref(),
        avatar.as_deref(),
        model_provider.as_deref(),
        model_name.as_deref(),
    )
}

#[tauri::command]
pub async fn create_agent(app: tauri::AppHandle, db: State<'_, DbConn>) -> Result<Agent, String> {
    let agents_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("获取数据目录失败: {}", e))?
        .join("agents");

    fs::create_dir_all(&agents_dir)
        .await
        .map_err(|e| format!("创建 agents 目录失败: {}", e))?;

    let now = Utc::now();
    let agent_id = format!("agent-{}", now.timestamp());
    let agent_dir = agents_dir.join(&agent_id);

    fs::create_dir_all(&agent_dir)
        .await
        .map_err(|e| format!("创建 agent 目录失败: {}", e))?;

    let manifest = AgentManifest {
        name: "New Agent".to_string(),
        description: Some("A new agent".to_string()),
        version: Some("0.1.0".to_string()),
        author: None,
        prompt: None,
        pages: None,
        assets: None,
    };

    let manifest_content = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("序列化 manifest 失败: {}", e))?;

    let manifest_path = agent_dir.join("manifest.json");
    fs::write(&manifest_path, manifest_content)
        .await
        .map_err(|e| format!("写入 manifest 失败: {}", e))?;

    let prompt_path = agent_dir.join("prompt.md");
    let default_prompt = format!("# {}\n\n在这里编写 Agent 的提示词...", manifest.name);
    fs::write(&prompt_path, default_prompt)
        .await
        .map_err(|e| format!("写入 prompt 失败: {}", e))?;

    let now_str = now.to_rfc3339();
    let agent = Agent {
        id: agent_id,
        name: manifest.name,
        nickname: None,
        description: manifest.description,
        avatar: None,
        manifest_path: manifest_path.to_string_lossy().to_string(),
        agent_dir: agent_dir.to_string_lossy().to_string(),
        model_provider: None,
        model_name: None,
        created_at: now_str.clone(),
        updated_at: now_str,
    };

    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    agent_repo::upsert_agent(&conn, &agent)?;

    Ok(agent)
}

#[tauri::command]
pub async fn remove_agent(
    _app: tauri::AppHandle,
    db: State<'_, DbConn>,
    id: String,
) -> Result<(), String> {
    let agent = {
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        agent_repo::get_agent(&conn, &id)?
    };

    {
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        agent_repo::remove_agent(&conn, &id)?;
    }

    let workspace = Path::new(&agent.agent_dir);
    if workspace.exists() {
        fs::remove_dir_all(workspace)
            .await
            .map_err(|e| format!("删除工作区失败: {}", e))?;
    }

    Ok(())
}

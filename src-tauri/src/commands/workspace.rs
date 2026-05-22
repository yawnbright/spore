use crate::db::DbConn;
use crate::models::AgentManifest;
use crate::repository::agent_repo;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::State;
use tokio::fs;

#[derive(Serialize, Clone)]
pub struct FileEntry {
    pub name: String,
    pub relative_path: String,
    pub is_directory: bool,
    pub children: Option<Vec<FileEntry>>,
}

/// Resolve and validate a relative path for an existing file/dir within a workspace.
/// Uses canonicalize to prevent symlink-based traversal.
fn resolve_existing_path(agent_dir: &str, relative_path: &str) -> Result<PathBuf, String> {
    if relative_path.contains("..") {
        return Err("路径不合法: 包含 '..'".to_string());
    }

    let base = Path::new(agent_dir);
    let resolved = if relative_path.is_empty() {
        base.to_path_buf()
    } else {
        base.join(relative_path)
    };

    let canonical = resolved
        .canonicalize()
        .map_err(|e| format!("路径解析失败: {}", e))?;

    let canonical_base = base
        .canonicalize()
        .map_err(|e| format!("工作区路径解析失败: {}", e))?;

    if !canonical.starts_with(&canonical_base) {
        return Err("路径越权: 不能访问工作区以外的文件".to_string());
    }

    Ok(canonical)
}

/// Validate a relative path for creating new files/directories.
/// The path itself may not exist yet, so we validate the parent directory instead.
fn validate_new_path(agent_dir: &str, relative_path: &str) -> Result<PathBuf, String> {
    if relative_path.contains("..") || relative_path.is_empty() {
        return Err("路径不合法".to_string());
    }

    let base = Path::new(agent_dir);
    let resolved = base.join(relative_path);

    // Validate parent is within workspace
    let parent = resolved
        .parent()
        .ok_or("无法获取父目录".to_string())?;

    let canonical_parent = parent
        .canonicalize()
        .map_err(|e| format!("父目录不存在或无法访问: {}", e))?;

    let canonical_base = base
        .canonicalize()
        .map_err(|e| format!("工作区路径解析失败: {}", e))?;

    if !canonical_parent.starts_with(&canonical_base) {
        return Err("路径越权: 不能在工作区以外创建文件".to_string());
    }

    Ok(resolved)
}

fn get_agent_dir(db: &DbConn, agent_id: &str) -> Result<String, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    let agent = agent_repo::get_agent(&conn, agent_id)?;
    Ok(agent.agent_dir)
}

async fn build_file_tree(dir: &Path, base: &Path) -> Result<Vec<FileEntry>, String> {
    let mut entries: Vec<FileEntry> = Vec::new();

    let mut read_dir = fs::read_dir(dir)
        .await
        .map_err(|e| format!("读取目录失败: {}", e))?;

    while let Some(entry) = read_dir.next_entry().await.map_err(|e| format!("读取条目失败: {}", e))? {
        let name = entry.file_name().to_string_lossy().to_string();

        // Skip hidden files/dirs
        if name.starts_with('.') {
            continue;
        }

        let path = entry.path();
        let relative_path = path
            .strip_prefix(base)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| name.clone());

        let metadata = entry
            .metadata()
            .await
            .map_err(|e| format!("读取元数据失败: {}", e))?;

        if metadata.is_dir() {
            let children = Box::pin(build_file_tree(&path, base)).await?;
            entries.push(FileEntry {
                name,
                relative_path,
                is_directory: true,
                children: Some(children),
            });
        } else {
            entries.push(FileEntry {
                name,
                relative_path,
                is_directory: false,
                children: None,
            });
        }
    }

    // Sort: directories first, then files, both alphabetically
    entries.sort_by(|a, b| {
        match (a.is_directory, b.is_directory) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    Ok(entries)
}

#[tauri::command]
pub async fn list_workspace_files(
    db: State<'_, DbConn>,
    agent_id: String,
) -> Result<Vec<FileEntry>, String> {
    let agent_dir = get_agent_dir(&db, &agent_id)?;
    let base = Path::new(&agent_dir);

    if !base.exists() {
        return Ok(Vec::new());
    }

    build_file_tree(base, base).await
}

#[tauri::command]
pub async fn read_workspace_file(
    db: State<'_, DbConn>,
    agent_id: String,
    relative_path: String,
) -> Result<String, String> {
    let agent_dir = get_agent_dir(&db, &agent_id)?;
    let file_path = resolve_existing_path(&agent_dir, &relative_path)?;

    if !file_path.exists() {
        return Err("文件不存在".to_string());
    }

    if file_path.is_dir() {
        return Err("不能读取目录".to_string());
    }

    fs::read_to_string(&file_path)
        .await
        .map_err(|e| format!("读取文件失败: {}", e))
}

#[tauri::command]
pub async fn write_workspace_file(
    db: State<'_, DbConn>,
    agent_id: String,
    relative_path: String,
    content: String,
) -> Result<(), String> {
    let agent_dir = get_agent_dir(&db, &agent_id)?;
    // Use validate_new_path since the file may be newly created
    let file_path = validate_new_path(&agent_dir, &relative_path)?;

    // Ensure parent directory exists
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("创建目录失败: {}", e))?;
    }

    fs::write(&file_path, &content)
        .await
        .map_err(|e| format!("写入文件失败: {}", e))?;

    // If the file is manifest.json, update agent info
    if relative_path == "manifest.json" {
        update_agent_from_manifest(&db, &agent_id, &agent_dir, &content)?;
    }

    Ok(())
}

/// Update agent info from manifest.json content
fn update_agent_from_manifest(
    db: &DbConn,
    agent_id: &str,
    _agent_dir: &str,
    content: &str,
) -> Result<(), String> {
    let manifest: AgentManifest = serde_json::from_str(content)
        .map_err(|e| format!("解析 manifest 失败: {}", e))?;

    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    
    // Update agent name and description
    agent_repo::update_agent_info(
        &conn,
        agent_id,
        &manifest.name,
        manifest.description.as_deref(),
    )?;

    Ok(())
}

#[tauri::command]
pub async fn create_workspace_item(
    db: State<'_, DbConn>,
    agent_id: String,
    relative_path: String,
    is_directory: bool,
) -> Result<(), String> {
    let agent_dir = get_agent_dir(&db, &agent_id)?;
    let item_path = validate_new_path(&agent_dir, &relative_path)?;

    if item_path.exists() {
        return Err("同名文件或目录已存在".to_string());
    }

    if is_directory {
        fs::create_dir_all(&item_path)
            .await
            .map_err(|e| format!("创建目录失败: {}", e))?;
    } else {
        // Ensure parent directory exists
        if let Some(parent) = item_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("创建目录失败: {}", e))?;
        }
        fs::write(&item_path, "")
            .await
            .map_err(|e| format!("创建文件失败: {}", e))?;
    }

    Ok(())
}

#[tauri::command]
pub async fn delete_workspace_item(
    db: State<'_, DbConn>,
    agent_id: String,
    relative_path: String,
) -> Result<(), String> {
    let agent_dir = get_agent_dir(&db, &agent_id)?;
    let item_path = resolve_existing_path(&agent_dir, &relative_path)?;

    if !item_path.exists() {
        return Err("文件或目录不存在".to_string());
    }

    // Prevent deleting the workspace root
    let canonical_base = Path::new(&agent_dir)
        .canonicalize()
        .map_err(|e| format!("工作区路径解析失败: {}", e))?;
    if item_path == canonical_base {
        return Err("不能删除工作区根目录".to_string());
    }

    if item_path.is_dir() {
        fs::remove_dir_all(&item_path)
            .await
            .map_err(|e| format!("删除目录失败: {}", e))?;
    } else {
        fs::remove_file(&item_path)
            .await
            .map_err(|e| format!("删除文件失败: {}", e))?;
    }

    Ok(())
}

#[tauri::command]
pub async fn rename_workspace_item(
    db: State<'_, DbConn>,
    agent_id: String,
    old_path: String,
    new_path: String,
) -> Result<(), String> {
    let agent_dir = get_agent_dir(&db, &agent_id)?;
    let old_item = resolve_existing_path(&agent_dir, &old_path)?;
    let new_item = validate_new_path(&agent_dir, &new_path)?;

    if !old_item.exists() {
        return Err("原文件或目录不存在".to_string());
    }

    if new_item.exists() {
        return Err("目标路径已存在同名文件或目录".to_string());
    }

    fs::rename(&old_item, &new_item)
        .await
        .map_err(|e| format!("重命名失败: {}", e))
}

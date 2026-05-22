use crate::models::{Agent, AgentManifest};
use chrono::Utc;
use std::path::Path;
use tokio::fs;

/// Load a single agent from the given directory (must contain manifest.json),
/// copy it into the workspace, and return the Agent struct.
pub async fn import_agent(source_dir: &str, workspace_base: &str) -> Result<Agent, String> {
    let source = Path::new(source_dir);
    let manifest_path = source.join("manifest.json");

    if !manifest_path.exists() {
        return Err("所选目录中没有找到 manifest.json".to_string());
    }

    let manifest_content = fs::read_to_string(&manifest_path)
        .await
        .map_err(|e| format!("读取 manifest 失败: {}", e))?;
    let manifest: AgentManifest =
        serde_json::from_str(&manifest_content).map_err(|e| format!("解析 manifest 失败: {}", e))?;

    // Deterministic ID from directory name
    let agent_id = source
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let workspace_dir = Path::new(workspace_base).join(&agent_id);

    // Copy agent directory to workspace (skip if already exists, just update)
    if workspace_dir.exists() {
        fs::remove_dir_all(&workspace_dir)
            .await
            .map_err(|e| format!("清理旧工作区失败: {}", e))?;
    }
    copy_dir_recursive(source, &workspace_dir).await
        .map_err(|e| format!("拷贝 Agent 到工作区失败: {}", e))?;

    let now = Utc::now().to_rfc3339();
    let workspace_manifest = workspace_dir.join("manifest.json");

    Ok(Agent {
        id: agent_id,
        name: manifest.name,
        nickname: None,
        description: manifest.description,
        avatar: None,
        manifest_path: workspace_manifest.to_string_lossy().to_string(),
        agent_dir: workspace_dir.to_string_lossy().to_string(),
        model_provider: None,
        model_name: None,
        created_at: now.clone(),
        updated_at: now,
    })
}

pub async fn read_agent_prompt(agent_dir: &str, prompt_file: Option<&str>) -> Result<Option<String>, String> {
    let prompt_path = match prompt_file {
        Some(f) => Path::new(agent_dir).join(f),
        None => Path::new(agent_dir).join("prompt.md"),
    };

    if !prompt_path.exists() {
        return Ok(None);
    }

    let content = fs::read_to_string(&prompt_path)
        .await
        .map_err(|e| format!("读取 prompt 失败: {}", e))?;

    Ok(Some(content))
}

async fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).await.map_err(|e| format!("创建目录失败: {}", e))?;

    let mut entries = fs::read_dir(src).await.map_err(|e| format!("读取目录失败: {}", e))?;

    while let Some(entry) = entries.next_entry().await.map_err(|e| format!("读取条目失败: {}", e))? {
        let path = entry.path();
        let dest_path = dst.join(entry.file_name());

        if path.is_dir() {
            Box::pin(copy_dir_recursive(&path, &dest_path)).await?;
        } else {
            fs::copy(&path, &dest_path)
                .await
                .map_err(|e| format!("拷贝文件失败 {}: {}", path.display(), e))?;
        }
    }

    Ok(())
}

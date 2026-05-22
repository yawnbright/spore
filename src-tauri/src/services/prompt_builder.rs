use tauri::Manager;
use tauri::path::BaseDirectory;
use tokio::fs;

/// Read the bundled system prompt from resources.
async fn load_system_prompt(app: &tauri::AppHandle) -> Result<String, String> {
    let resource_path = app
        .path()
        .resolve("resources/system_prompt.md", BaseDirectory::Resource)
        .map_err(|e| format!("Failed to resolve system prompt path: {}", e))?;

    fs::read_to_string(&resource_path)
        .await
        .map_err(|e| format!("Failed to read system prompt: {}", e))
}

/// Build the complete system prompt for a chat session.
///
/// Combines:
/// 1. The bundled system prompt (common to all agents)
/// 2. The agent-specific prompt (from prompt.md)
///
/// Designed to be extensible — future additions (tool descriptions, etc.)
/// can be inserted between the base prompt and the agent prompt.
pub async fn build_system_prompt(
    app: &tauri::AppHandle,
    agent_dir: Option<&str>,
    manifest_prompt: Option<&str>,
) -> Result<Option<String>, String> {
    let base_prompt = load_system_prompt(app).await?;

    let agent_prompt = match agent_dir {
        Some(dir) => crate::services::agent_loader::read_agent_prompt(dir, manifest_prompt).await?,
        None => None,
    };

    let full_prompt = match agent_prompt {
        Some(agent) => format!("{}\n\n---\n\n{}", base_prompt, agent),
        None => base_prompt,
    };

    Ok(Some(full_prompt))
}

use futures::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri::Emitter;

use crate::db::queries;
use crate::db::DbConn;
use tauri::Manager;

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct StreamResponse {
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
struct StreamChoice {
    delta: Option<StreamDelta>,
}

#[derive(Debug, Deserialize)]
struct StreamDelta {
    content: Option<String>,
}

#[derive(Clone, serde::Serialize)]
struct ChatStreamPayload {
    session_id: String,
    delta: String,
}

#[derive(Clone, serde::Serialize)]
struct ChatStreamEndPayload {
    session_id: String,
    message_id: String,
    content: String,
}

pub async fn stream_chat(
    app: AppHandle,
    session_id: String,
    user_content: String,
) -> Result<(), String> {
    let (base_url, api_key, model_name, system_prompt, history) = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;

        let session = queries::get_session(&conn, &session_id)?;

        let provider_name = session.model_provider.ok_or("No model provider configured")?;
        let model_name = session.model_name.ok_or("No model name configured")?;

        let provider = queries::get_provider_by_name(&conn, &provider_name)?;
        let api_key = provider.api_key.ok_or("No API key configured for this provider")?;
        let base_url = provider.base_url;

        // Get system prompt from agent
        let system_prompt = if let Some(ref agent_id) = session.agent_id {
            let agent = queries::get_agent(&conn, agent_id)?;
            let manifest_content = std::fs::read_to_string(&agent.manifest_path)
                .map_err(|e| format!("Failed to read manifest: {}", e))?;
            let manifest: crate::models::agent::AgentManifest =
                serde_json::from_str(&manifest_content)
                    .map_err(|e| format!("Failed to parse manifest: {}", e))?;

            match crate::services::agent_loader::read_agent_prompt(
                &agent.agent_dir,
                manifest.prompt.as_deref(),
            ) {
                Ok(Some(prompt)) => Some(prompt),
                _ => None,
            }
        } else {
            None
        };

        // Get message history
        let messages = queries::get_messages(&conn, &session_id)?;

        (base_url, api_key, model_name, system_prompt, messages)
    };

    // Build messages array
    let mut chat_messages = Vec::new();

    if let Some(ref sys_prompt) = system_prompt {
        chat_messages.push(ChatMessage {
            role: "system".to_string(),
            content: sys_prompt.clone(),
        });
    }

    for msg in &history {
        chat_messages.push(ChatMessage {
            role: msg.role.clone(),
            content: msg.content.clone(),
        });
    }

    chat_messages.push(ChatMessage {
        role: "user".to_string(),
        content: user_content,
    });

    // Call LLM API with streaming
    let client = Client::new();
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

    let request = ChatRequest {
        model: model_name,
        messages: chat_messages,
        stream: true,
    };

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Failed to call LLM API: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("LLM API error ({}): {}", status, body));
    }

    let mut stream = response.bytes_stream();
    let mut full_content = String::new();
    let mut buffer = String::new();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("Stream error: {}", e))?;
        buffer.push_str(&String::from_utf8_lossy(&chunk));

        // Process complete lines
        while let Some(line_end) = buffer.find('\n') {
            let line = buffer[..line_end].trim().to_string();
            buffer = buffer[line_end + 1..].to_string();

            if line.is_empty() {
                continue;
            }

            if line == "data: [DONE]" {
                continue;
            }

            if let Some(data) = line.strip_prefix("data: ") {
                match serde_json::from_str::<StreamResponse>(data) {
                    Ok(resp) => {
                        if let Some(choice) = resp.choices.first() {
                            if let Some(ref delta) = choice.delta {
                                if let Some(ref content) = delta.content {
                                    full_content.push_str(content);
                                    let _ = app.emit(
                                        "chat-stream",
                                        ChatStreamPayload {
                                            session_id: session_id.clone(),
                                            delta: content.clone(),
                                        },
                                    );
                                }
                            }
                        }
                    }
                    Err(_) => continue,
                }
            }
        }
    }

    // Save assistant message
    let message_id = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        let msg = queries::create_message(&conn, &session_id, "assistant", &full_content)?;
        msg.id
    };

    let _ = app.emit(
        "chat-stream-end",
        ChatStreamEndPayload {
            session_id,
            message_id,
            content: full_content,
        },
    );

    Ok(())
}

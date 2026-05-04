use base64::Engine;
use futures::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri::Emitter;

use crate::db::DbConn;
use crate::repository::{message_repo, model_repo, session_repo, agent_repo};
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
    content: ChatContent,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
enum ChatContent {
    Text(String),
    Parts(Vec<ContentPart>),
}

#[derive(Debug, Serialize)]
struct ContentPart {
    #[serde(rename = "type")]
    part_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    image_url: Option<ImageUrl>,
}

#[derive(Debug, Serialize)]
struct ImageUrl {
    url: String,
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

fn build_message_content(
    text: &str,
    attachments: &[crate::models::Attachment],
) -> ChatContent {
    let image_parts: Vec<ContentPart> = attachments
        .iter()
        .filter(|a| a.mime_type.starts_with("image/"))
        .filter_map(|a| {
            let file_bytes = std::fs::read(&a.file_path).ok()?;
            let encoded = base64::engine::general_purpose::STANDARD.encode(&file_bytes);
            let data_uri = format!("data:{};base64,{}", a.mime_type, encoded);
            Some(ContentPart {
                part_type: "image_url".to_string(),
                text: None,
                image_url: Some(ImageUrl { url: data_uri }),
            })
        })
        .collect();

    if image_parts.is_empty() {
        ChatContent::Text(text.to_string())
    } else {
        let mut parts = image_parts;
        parts.push(ContentPart {
            part_type: "text".to_string(),
            text: Some(text.to_string()),
            image_url: None,
        });
        ChatContent::Parts(parts)
    }
}

pub async fn stream_chat(
    app: AppHandle,
    session_id: String,
    user_content: String,
    attachment_ids: Vec<String>,
) -> Result<(), String> {
    let (base_url, api_key, model_name, system_prompt, history) = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;

        let session = session_repo::get_session(&conn, &session_id)?;

        let provider_name = session.model_provider.ok_or("No model provider configured")?;
        let model_name = session.model_name.ok_or("No model name configured")?;

        let provider = model_repo::get_provider_by_name(&conn, &provider_name)?;
        let api_key = provider.api_key.ok_or("No API key configured for this provider")?;
        let base_url = provider.base_url;

        // Build system prompt (base + agent-specific)
        let system_prompt = if let Some(agent_id) = &session.agent_id {
            let agent = agent_repo::get_agent(&conn, agent_id)?;
            let manifest_content = std::fs::read_to_string(&agent.manifest_path)
                .map_err(|e| format!("Failed to read manifest: {}", e))?;
            let manifest: crate::models::agent::AgentManifest =
                serde_json::from_str(&manifest_content)
                    .map_err(|e| format!("Failed to parse manifest: {}", e))?;

            crate::services::prompt_builder::build_system_prompt(
                &app,
                Some(&agent.agent_dir),
                manifest.prompt.as_deref(),
            )?
        } else {
            crate::services::prompt_builder::build_system_prompt(&app, None, None)?
        };

        // Get message history
        let messages = message_repo::get_messages(&conn, &session_id)?;

        (base_url, api_key, model_name, system_prompt, messages)
    };

    // Build messages array
    let mut chat_messages = Vec::new();

    if let Some(sys_prompt) = &system_prompt {
        chat_messages.push(ChatMessage {
            role: "system".to_string(),
            content: ChatContent::Text(sys_prompt.to_string()),
        });
    }

    for msg in &history {
        let content = build_message_content(&msg.content, &msg.attachments);
        chat_messages.push(ChatMessage {
            role: msg.role.clone(),
            content,
        });
    }

    // Build the new user message with attachments
    let new_user_attachments = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        let mut attachments = Vec::new();
        for aid in &attachment_ids {
            if let Ok(att) = message_repo::get_attachment(&conn, aid) {
                attachments.push(att);
            }
        }
        attachments
    };

    chat_messages.push(ChatMessage {
        role: "user".to_string(),
        content: build_message_content(&user_content, &new_user_attachments),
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

        while let Some(line_end) = buffer.find('\n') {
            let line = buffer[..line_end].trim().to_string();
            buffer = buffer[line_end + 1..].to_string();

            if line.is_empty() || line == "data: [DONE]" {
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
        let msg = message_repo::create_message(&conn, &session_id, "assistant", &full_content)?;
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

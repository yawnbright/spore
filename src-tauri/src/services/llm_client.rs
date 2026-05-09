use base64::Engine;
use futures::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri::Emitter;

use crate::db::DbConn;
use crate::repository::{agent_repo, message_repo, model_repo, session_repo};
use tauri::Manager;

use super::tools::registry::build_default_registry;

// ── Request types ──

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Serialize, Clone)]
struct ChatMessage {
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<ChatContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_content: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(untagged)]
enum ChatContent {
    Text(String),
    Parts(Vec<ContentPart>),
}

#[derive(Debug, Serialize, Clone)]
struct ContentPart {
    #[serde(rename = "type")]
    part_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    image_url: Option<ImageUrl>,
}

#[derive(Debug, Serialize, Clone)]
struct ImageUrl {
    url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ToolCall {
    id: String,
    #[serde(rename = "type")]
    call_type: String,
    function: ToolCallFunction,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ToolCallFunction {
    name: String,
    arguments: String,
}

// ── Response types ──

#[derive(Debug, Deserialize)]
struct StreamResponse {
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
struct StreamChoice {
    delta: Option<StreamDelta>,
    #[serde(rename = "finish_reason")]
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StreamDelta {
    content: Option<String>,
    #[serde(default)]
    reasoning_content: Option<String>,
    #[serde(default)]
    tool_calls: Vec<StreamToolCallDelta>,
}

#[derive(Debug, Deserialize)]
struct StreamToolCallDelta {
    index: usize,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    function: Option<StreamToolCallFunction>,
}

#[derive(Debug, Deserialize)]
struct StreamToolCallFunction {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    arguments: Option<String>,
}

// ── Events ──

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

#[derive(Clone, serde::Serialize)]
struct ToolStartPayload {
    session_id: String,
    tool_name: String,
    arguments: String,
}

#[derive(Clone, serde::Serialize)]
struct ToolResultPayload {
    session_id: String,
    tool_name: String,
    result: String,
    is_error: bool,
}

// ── Helpers ──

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

/// Stream a single LLM request and collect the response.
/// Returns (text_content, tool_calls, finish_reason, reasoning_content).
async fn stream_llm_request(
    app: &AppHandle,
    session_id: &str,
    client: &Client,
    url: &str,
    api_key: &str,
    request: &ChatRequest,
) -> Result<(String, Vec<ToolCall>, Option<String>, Option<String>), String> {
    let response = client
        .post(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(request)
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
    let mut full_reasoning = String::new();
    let mut tool_calls: Vec<ToolCall> = Vec::new();
    let mut finish_reason: Option<String> = None;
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
                if let Ok(resp) = serde_json::from_str::<StreamResponse>(data) {
                    if let Some(choice) = resp.choices.first() {
                        if let Some(reason) = &choice.finish_reason {
                            finish_reason = Some(reason.clone());
                        }

                        if let Some(ref delta) = choice.delta {
                            // Reasoning content (thinking models like Kimi)
                            if let Some(ref reasoning) = delta.reasoning_content {
                                full_reasoning.push_str(reasoning);
                            }

                            // Text content
                            if let Some(ref content) = delta.content {
                                full_content.push_str(content);
                                let _ = app.emit(
                                    "chat-stream",
                                    ChatStreamPayload {
                                        session_id: session_id.to_string(),
                                        delta: content.clone(),
                                    },
                                );
                            }

                            // Tool call deltas
                            for tc_delta in &delta.tool_calls {
                                // Ensure vector is large enough
                                while tool_calls.len() <= tc_delta.index {
                                    tool_calls.push(ToolCall {
                                        id: String::new(),
                                        call_type: "function".to_string(),
                                        function: ToolCallFunction {
                                            name: String::new(),
                                            arguments: String::new(),
                                        },
                                    });
                                }

                                if let Some(ref id) = tc_delta.id {
                                    tool_calls[tc_delta.index].id = id.clone();
                                }
                                if let Some(ref func) = tc_delta.function {
                                    if let Some(ref name) = func.name {
                                        tool_calls[tc_delta.index].function.name = name.clone();
                                    }
                                    if let Some(ref args) = func.arguments {
                                        tool_calls[tc_delta.index]
                                            .function
                                            .arguments
                                            .push_str(args);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let reasoning = if full_reasoning.is_empty() {
        None
    } else {
        Some(full_reasoning)
    };
    Ok((full_content, tool_calls, finish_reason, reasoning))
}

// ── Main entry point ──

const MAX_TOOL_ROUNDS: u32 = 10;

pub async fn stream_chat(
    app: AppHandle,
    session_id: String,
    user_content: String,
    attachment_ids: Vec<String>,
) -> Result<(), String> {
    let (base_url, api_key, model_name, system_prompt, history, agent_dir) = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;

        let session = session_repo::get_session(&conn, &session_id)?;

        let provider_name = session.model_provider.ok_or("No model provider configured")?;
        let model_name = session.model_name.ok_or("No model name configured")?;

        let provider = model_repo::get_provider_by_name(&conn, &provider_name)?;
        let api_key = provider
            .api_key
            .ok_or("No API key configured for this provider")?;
        let base_url = provider.base_url;

        // Build system prompt (base + agent-specific)
        let (system_prompt, agent_dir) = if let Some(agent_id) = &session.agent_id {
            let agent = agent_repo::get_agent(&conn, agent_id)?;
            let manifest_content = std::fs::read_to_string(&agent.manifest_path)
                .map_err(|e| format!("Failed to read manifest: {}", e))?;
            let manifest: crate::models::agent::AgentManifest =
                serde_json::from_str(&manifest_content)
                    .map_err(|e| format!("Failed to parse manifest: {}", e))?;

            let prompt = crate::services::prompt_builder::build_system_prompt(
                &app,
                Some(&agent.agent_dir),
                manifest.prompt.as_deref(),
            )?;
            (prompt, Some(agent.agent_dir))
        } else {
            (
                crate::services::prompt_builder::build_system_prompt(&app, None, None)?,
                None,
            )
        };

        // Get message history
        let messages = message_repo::get_messages(&conn, &session_id)?;

        (
            base_url,
            api_key,
            model_name,
            system_prompt,
            messages,
            agent_dir,
        )
    };

    // Build messages array
    let mut chat_messages: Vec<ChatMessage> = Vec::new();

    if let Some(sys_prompt) = &system_prompt {
        chat_messages.push(ChatMessage {
            role: "system".to_string(),
            content: Some(ChatContent::Text(sys_prompt.to_string())),
            tool_calls: None,
            tool_call_id: None,
            name: None,
            reasoning_content: None,
        });
    }

    for msg in &history {
        let content = build_message_content(&msg.content, &msg.attachments);
        chat_messages.push(ChatMessage {
            role: msg.role.clone(),
            content: Some(content),
            tool_calls: None,
            tool_call_id: None,
            name: None,
            reasoning_content: None,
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
        content: Some(build_message_content(&user_content, &new_user_attachments)),
        tool_calls: None,
        tool_call_id: None,
        name: None,
        reasoning_content: None,
    });

    // Setup tools
    let registry = build_default_registry();
    let tool_definitions = registry.definitions();

    // Call LLM API with tool loop
    let client = Client::new();
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

    let mut final_content = String::new();
    let mut rounds = 0;

    loop {
        println!(
            "[LLM] round={}, model={}, messages={}, tools={}",
            rounds + 1,
            model_name,
            chat_messages.len(),
            tool_definitions.len(),
        );

        let request = ChatRequest {
            model: model_name.clone(),
            messages: chat_messages.clone(),
            stream: true,
            tools: Some(tool_definitions.clone()),
        };

        let (text_content, tool_calls, finish_reason, reasoning_content) = stream_llm_request(
            &app,
            &session_id,
            &client,
            &url,
            &api_key,
            &request,
        )
        .await?;

        println!(
            "[LLM] response: text_len={}, tool_calls={}, finish_reason={:?}, has_reasoning={}",
            text_content.len(),
            tool_calls.len(),
            finish_reason,
            reasoning_content.is_some(),
        );

        final_content = text_content.clone();

        // If no tool calls or max rounds reached, break
        if tool_calls.is_empty() || finish_reason.as_deref() != Some("tool_calls") {
            println!("[LLM] loop结束: 无工具调用或finish_reason不匹配");
            break;
        }

        rounds += 1;
        if rounds > MAX_TOOL_ROUNDS {
            // Append warning to content
            final_content.push_str("\n\n[已达到工具调用次数上限]");
            break;
        }

        // Append assistant message with tool_calls
        chat_messages.push(ChatMessage {
            role: "assistant".to_string(),
            content: if final_content.is_empty() {
                None
            } else {
                Some(ChatContent::Text(final_content.clone()))
            },
            tool_calls: Some(tool_calls.clone()),
            tool_call_id: None,
            name: None,
            reasoning_content: reasoning_content.clone(),
        });

        // Execute each tool call and append results
        let agent_dir_str = agent_dir.as_deref().unwrap_or("");
        println!("[LLM] 开始执行 {} 个工具调用...", tool_calls.len());
        for tc in &tool_calls {
            println!("[Tool] 执行: {}({})", tc.function.name, tc.function.arguments);
            let args: serde_json::Value = serde_json::from_str(&tc.function.arguments)
                .unwrap_or(serde_json::Value::Object(Default::default()));

            // Emit tool-start event
            let _ = app.emit(
                "tool-start",
                ToolStartPayload {
                    session_id: session_id.clone(),
                    tool_name: tc.function.name.clone(),
                    arguments: tc.function.arguments.clone(),
                },
            );

            let result = registry.execute(&tc.function.name, agent_dir_str, &args);

            // Emit tool-result event
            let _ = app.emit(
                "tool-result",
                ToolResultPayload {
                    session_id: session_id.clone(),
                    tool_name: tc.function.name.clone(),
                    result: result.content.clone(),
                    is_error: result.is_error,
                },
            );

            // Append tool result message
            chat_messages.push(ChatMessage {
                role: "tool".to_string(),
                content: Some(ChatContent::Text(result.content)),
                tool_calls: None,
                tool_call_id: Some(tc.id.clone()),
                name: Some(tc.function.name.clone()),
                reasoning_content: None,
            });
        }
    }

    // Save assistant message
    let message_id = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        let msg =
            message_repo::create_message(&conn, &session_id, "assistant", &final_content)?;
        msg.id
    };

    let _ = app.emit(
        "chat-stream-end",
        ChatStreamEndPayload {
            session_id,
            message_id,
            content: final_content,
        },
    );

    Ok(())
}

use base64::Engine;
use chrono::Local;
use futures::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri::Emitter;

use crate::db::DbConn;
use crate::models::MessagePart;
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
struct ChatStreamPartPayload {
    session_id: String,
    part_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    delta: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_arguments: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_is_error: Option<bool>,
}

#[derive(Clone, serde::Serialize)]
struct ChatStreamEndPayload {
    session_id: String,
    message_id: String,
}

// ── Helpers ──

async fn build_message_content(text: &str, attachments: &[crate::models::Attachment]) -> ChatContent {
    if attachments.is_empty() {
        return ChatContent::Text(text.to_string());
    }

    // Read image files asynchronously
    let mut image_parts: Vec<ContentPart> = Vec::new();
    for a in attachments {
        if a.mime_type.starts_with("image/") {
            let file_path = std::path::Path::new(&a.file_path);
            let mime_type = a.mime_type.clone();
            
            if let Ok(file_bytes) = tokio::fs::read(file_path).await {
                let encoded = base64::engine::general_purpose::STANDARD.encode(&file_bytes);
                let data_uri = format!("data:{};base64,{}", mime_type, encoded);
                image_parts.push(ContentPart {
                    part_type: "image_url".to_string(),
                    text: None,
                    image_url: Some(ImageUrl { url: data_uri }),
                });
            }
        }
    }

    // Build attachment info text
    let attachment_info: Vec<String> = attachments
        .iter()
        .map(|a| {
            format!(
                "- {} (类型: {}, 大小: {} 字节, 路径: {})",
                a.name, a.mime_type, a.size, a.file_path
            )
        })
        .collect();

    let full_text = if attachment_info.is_empty() {
        text.to_string()
    } else {
        format!("{}\n\n[附件信息]\n{}", text, attachment_info.join("\n"))
    };

    if image_parts.is_empty() {
        ChatContent::Text(full_text)
    } else {
        let mut parts = image_parts;
        parts.push(ContentPart {
            part_type: "text".to_string(),
            text: Some(full_text),
            image_url: None,
        });
        ChatContent::Parts(parts)
    }
}

/// Build ChatMessage from MessagePart history for LLM context
async fn build_chat_message_from_parts(
    role: &str,
    parts: &[MessagePart],
    attachments: &[crate::models::Attachment],
) -> ChatMessage {
    // Extract text content
    let text_content: String = parts
        .iter()
        .filter(|p| p.part_type == "text")
        .map(|p| p.content.as_str())
        .collect::<Vec<_>>()
        .join("");

    // Extract reasoning content
    let reasoning_content: Option<String> = {
        let reasoning: String = parts
            .iter()
            .filter(|p| p.part_type == "reasoning")
            .map(|p| p.content.as_str())
            .collect::<Vec<_>>()
            .join("");
        if reasoning.is_empty() {
            None
        } else {
            Some(reasoning)
        }
    };

    // Extract tool calls
    let tool_calls: Option<Vec<ToolCall>> = {
        let calls: Vec<ToolCall> = parts
            .iter()
            .filter(|p| p.part_type == "tool_call")
            .filter_map(|p| {
                Some(ToolCall {
                    id: p.tool_call_id.clone()?,
                    call_type: "function".to_string(),
                    function: ToolCallFunction {
                        name: p.tool_name.clone().unwrap_or_default(),
                        arguments: p.tool_arguments.clone().unwrap_or_default(),
                    },
                })
            })
            .collect();
        if calls.is_empty() {
            None
        } else {
            Some(calls)
        }
    };

    let content = if text_content.is_empty() && !attachments.is_empty() {
        build_message_content("", attachments).await
    } else if text_content.is_empty() {
        return ChatMessage {
            role: role.to_string(),
            content: None,
            tool_calls,
            tool_call_id: None,
            name: None,
            reasoning_content,
        };
    } else {
        build_message_content(&text_content, attachments).await
    };

    ChatMessage {
        role: role.to_string(),
        content: Some(content),
        tool_calls,
        tool_call_id: None,
        name: None,
        reasoning_content,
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
                                let _ = app.emit(
                                    "chat-stream-part",
                                    ChatStreamPartPayload {
                                        session_id: session_id.to_string(),
                                        part_type: "reasoning".to_string(),
                                        delta: Some(reasoning.clone()),
                                        tool_call_id: None,
                                        tool_name: None,
                                        tool_arguments: None,
                                        tool_result: None,
                                        tool_is_error: None,
                                    },
                                );
                            }

                            // Text content
                            if let Some(ref content) = delta.content {
                                full_content.push_str(content);
                                let _ = app.emit(
                                    "chat-stream-part",
                                    ChatStreamPartPayload {
                                        session_id: session_id.to_string(),
                                        part_type: "text".to_string(),
                                        delta: Some(content.clone()),
                                        tool_call_id: None,
                                        tool_name: None,
                                        tool_arguments: None,
                                        tool_result: None,
                                        tool_is_error: None,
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
    // Step 1: Get session and provider info from database
    let (base_url, api_key, model_name, agent_info, history) = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;

        let session = session_repo::get_session(&conn, &session_id)?;

        let provider_name = session
            .model_provider
            .ok_or("No model provider configured")?;
        let model_name = session.model_name.ok_or("No model name configured")?;

        let provider = model_repo::get_provider_by_name(&conn, &provider_name)?;
        let api_key = provider
            .api_key
            .ok_or("No API key configured for this provider")?;
        let base_url = provider.base_url;

        // Get agent info if available (manifest_path, agent_dir, manifest.prompt)
        let agent_info = if let Some(agent_id) = &session.agent_id {
            let agent = agent_repo::get_agent(&conn, agent_id)?;
            Some((agent.manifest_path, agent.agent_dir))
        } else {
            None
        };

        // Get message history
        let messages = message_repo::get_messages(&conn, &session_id)?;

        (base_url, api_key, model_name, agent_info, messages)
    };

    // Step 2: Build system prompt (file I/O outside of mutex)
    let (system_prompt, agent_dir) = if let Some((manifest_path, agent_dir)) = &agent_info {
        let manifest_content = tokio::fs::read_to_string(
            std::path::Path::new(manifest_path),
        )
        .await
        .map_err(|e| format!("Failed to read manifest: {}", e))?;
        let manifest: crate::models::agent::AgentManifest =
            serde_json::from_str(&manifest_content)
                .map_err(|e| format!("Failed to parse manifest: {}", e))?;

        let prompt = crate::services::prompt_builder::build_system_prompt(
            &app,
            Some(agent_dir),
            manifest.prompt.as_deref(),
        )
        .await?;
        (prompt, Some(agent_dir.clone()))
    } else {
        (crate::services::prompt_builder::build_system_prompt(&app, None, None).await?, None)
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

    // Build history messages with parts support
    for msg in &history {
        if msg.parts.is_empty() {
            // Empty message, skip
            continue;
        }

        // Build from parts
        chat_messages.push(build_chat_message_from_parts(
            &msg.role,
            &msg.parts,
            &msg.attachments,
        ).await);

        // Add tool result messages
        for part in &msg.parts {
            if part.part_type == "tool_result" {
                chat_messages.push(ChatMessage {
                    role: "tool".to_string(),
                    content: Some(ChatContent::Text(part.content.clone())),
                    tool_calls: None,
                    tool_call_id: part.tool_call_id.clone(),
                    name: part.tool_name.clone(),
                    reasoning_content: None,
                });
            }
        }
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
        content: Some(build_message_content(&user_content, &new_user_attachments).await),
        tool_calls: None,
        tool_call_id: None,
        name: None,
        reasoning_content: None,
    });

    // Add trailing context message with current time
    let now = Local::now();
    let time_str = now.format("%Y-%m-%d %H:%M:%S").to_string();
    chat_messages.push(ChatMessage {
        role: "system".to_string(),
        content: Some(ChatContent::Text(format!(
            "# 当前上下文\n\n当前时间: {}",
            time_str
        ))),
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

    let mut rounds = 0;
    let mut all_parts: Vec<MessagePart> = Vec::new();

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

        let (text_content, tool_calls, finish_reason, reasoning_content) =
            stream_llm_request(&app, &session_id, &client, &url, &api_key, &request).await?;

        println!(
            "[LLM] response: text_len={}, tool_calls={}, finish_reason={:?}, has_reasoning={}",
            text_content.len(),
            tool_calls.len(),
            finish_reason,
            reasoning_content.is_some(),
        );

        // Collect reasoning part
        if let Some(ref reasoning) = reasoning_content {
            all_parts.push(MessagePart {
                id: String::new(),
                message_id: String::new(),
                part_type: "reasoning".to_string(),
                content: reasoning.clone(),
                tool_call_id: None,
                tool_name: None,
                tool_arguments: None,
                tool_is_error: None,
                order: all_parts.len() as i32,
                created_at: String::new(),
            });
        }

        // Collect text part
        if !text_content.is_empty() {
            all_parts.push(MessagePart {
                id: String::new(),
                message_id: String::new(),
                part_type: "text".to_string(),
                content: text_content.clone(),
                tool_call_id: None,
                tool_name: None,
                tool_arguments: None,
                tool_is_error: None,
                order: all_parts.len() as i32,
                created_at: String::new(),
            });
        }

        // If no tool calls or max rounds reached, break
        if tool_calls.is_empty() || finish_reason.as_deref() != Some("tool_calls") {
            println!("[LLM] loop结束: 无工具调用或finish_reason不匹配");
            break;
        }

        rounds += 1;
        if rounds > MAX_TOOL_ROUNDS {
            // Add warning text part
            all_parts.push(MessagePart {
                id: String::new(),
                message_id: String::new(),
                part_type: "text".to_string(),
                content: "\n\n[已达到工具调用次数上限]".to_string(),
                tool_call_id: None,
                tool_name: None,
                tool_arguments: None,
                tool_is_error: None,
                order: all_parts.len() as i32,
                created_at: String::new(),
            });
            break;
        }

        // Append assistant message with tool_calls
        chat_messages.push(ChatMessage {
            role: "assistant".to_string(),
            content: if text_content.is_empty() {
                None
            } else {
                Some(ChatContent::Text(text_content.clone()))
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
            println!(
                "[Tool] 执行: {}({})",
                tc.function.name, tc.function.arguments
            );

            // Collect tool_call part
            all_parts.push(MessagePart {
                id: String::new(),
                message_id: String::new(),
                part_type: "tool_call".to_string(),
                content: String::new(),
                tool_call_id: Some(tc.id.clone()),
                tool_name: Some(tc.function.name.clone()),
                tool_arguments: Some(tc.function.arguments.clone()),
                tool_is_error: None,
                order: all_parts.len() as i32,
                created_at: String::new(),
            });

            // Emit tool-call event
            let _ = app.emit(
                "chat-stream-part",
                ChatStreamPartPayload {
                    session_id: session_id.clone(),
                    part_type: "tool_call".to_string(),
                    delta: None,
                    tool_call_id: Some(tc.id.clone()),
                    tool_name: Some(tc.function.name.clone()),
                    tool_arguments: Some(tc.function.arguments.clone()),
                    tool_result: None,
                    tool_is_error: None,
                },
            );

            let args: serde_json::Value = serde_json::from_str(&tc.function.arguments)
                .unwrap_or(serde_json::Value::Object(Default::default()));

            let result = registry.execute(&tc.function.name, agent_dir_str, &args);

            // Collect tool_result part
            all_parts.push(MessagePart {
                id: String::new(),
                message_id: String::new(),
                part_type: "tool_result".to_string(),
                content: result.content.clone(),
                tool_call_id: Some(tc.id.clone()),
                tool_name: Some(tc.function.name.clone()),
                tool_arguments: None,
                tool_is_error: Some(result.is_error),
                order: all_parts.len() as i32,
                created_at: String::new(),
            });

            // Emit tool-result event
            let _ = app.emit(
                "chat-stream-part",
                ChatStreamPartPayload {
                    session_id: session_id.clone(),
                    part_type: "tool_result".to_string(),
                    delta: None,
                    tool_call_id: Some(tc.id.clone()),
                    tool_name: Some(tc.function.name.clone()),
                    tool_arguments: None,
                    tool_result: Some(result.content.clone()),
                    tool_is_error: Some(result.is_error),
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

    // Save assistant message with parts
    let message_id = {
        let db = app.state::<DbConn>();
        let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
        let msg = message_repo::create_message(&conn, &session_id, "assistant")?;

        // Save all parts
        for (i, part) in all_parts.iter().enumerate() {
            let _ = message_repo::create_message_part(
                &conn,
                &msg.id,
                &part.part_type,
                &part.content,
                part.tool_call_id.as_deref(),
                part.tool_name.as_deref(),
                part.tool_arguments.as_deref(),
                part.tool_is_error,
                i as i32,
            );
        }

        // Update session preview
        let _ = message_repo::update_session_preview_from_parts(&conn, &session_id, &msg.id);

        msg.id
    };

    let _ = app.emit(
        "chat-stream-end",
        ChatStreamEndPayload {
            session_id,
            message_id,
        },
    );

    Ok(())
}

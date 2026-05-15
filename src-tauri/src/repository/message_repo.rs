use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::models::{Attachment, Message, MessagePart};

fn now_str() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub fn get_messages(conn: &Connection, session_id: &str) -> Result<Vec<Message>, String> {
    let mut stmt = conn
        .prepare("SELECT id, session_id, role, created_at FROM messages WHERE session_id = ?1 ORDER BY created_at ASC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let mut messages = Vec::new();
    let rows = stmt
        .query_map(params![session_id], |row| {
            Ok(Message {
                id: row.get(0)?,
                session_id: row.get(1)?,
                role: row.get(2)?,
                parts: Vec::new(),
                attachments: Vec::new(),
                created_at: row.get(3)?,
            })
        })
        .map_err(|e| format!("Failed to query messages: {}", e))?;

    for row in rows {
        let mut msg = row.map_err(|e| format!("Failed to read message: {}", e))?;
        msg.attachments = get_attachments_by_message(conn, &msg.id).unwrap_or_default();
        msg.parts = get_message_parts(conn, &msg.id).unwrap_or_default();
        messages.push(msg);
    }

    Ok(messages)
}

pub fn create_message(conn: &Connection, session_id: &str, role: &str) -> Result<Message, String> {
    let id = Uuid::new_v4().to_string();
    let now = now_str();

    conn.execute(
        "INSERT INTO messages (id, session_id, role, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, session_id, role, now],
    )
    .map_err(|e| format!("Failed to create message: {}", e))?;

    Ok(Message {
        id,
        session_id: session_id.to_string(),
        role: role.to_string(),
        parts: Vec::new(),
        attachments: Vec::new(),
        created_at: now,
    })
}

pub fn update_session_preview_from_parts(conn: &Connection, session_id: &str, message_id: &str) -> Result<(), String> {
    // Get first text part for preview
    let preview: Option<String> = conn.query_row(
        "SELECT content FROM message_parts WHERE message_id = ?1 AND type = 'text' ORDER BY \"order\" ASC LIMIT 1",
        params![message_id],
        |row| row.get(0),
    ).ok();

    if let Some(text) = preview {
        let preview_text = if text.chars().count() > 50 {
            text.chars().take(50).collect::<String>() + "..."
        } else {
            text
        };
        let _ = crate::repository::session_repo::update_session_preview(conn, session_id, &preview_text);
    }

    Ok(())
}

// ─── Attachments ───

pub fn create_attachment(
    conn: &Connection,
    message_id: &str,
    name: &str,
    file_path: &str,
    mime_type: &str,
    size: i64,
) -> Result<Attachment, String> {
    let id = Uuid::new_v4().to_string();
    let now = now_str();

    conn.execute(
        "INSERT INTO attachments (id, message_id, name, file_path, mime_type, size, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, message_id, name, file_path, mime_type, size, now],
    )
    .map_err(|e| format!("Failed to create attachment: {}", e))?;

    Ok(Attachment {
        id,
        message_id: message_id.to_string(),
        name: name.to_string(),
        file_path: file_path.to_string(),
        mime_type: mime_type.to_string(),
        size,
        created_at: now,
    })
}

pub fn get_attachments_by_message(conn: &Connection, message_id: &str) -> Result<Vec<Attachment>, String> {
    let mut stmt = conn
        .prepare("SELECT id, message_id, name, file_path, mime_type, size, created_at FROM attachments WHERE message_id = ?1")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt
        .query_map(params![message_id], |row| {
            Ok(Attachment {
                id: row.get(0)?,
                message_id: row.get(1)?,
                name: row.get(2)?,
                file_path: row.get(3)?,
                mime_type: row.get(4)?,
                size: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| format!("Failed to query attachments: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect attachments: {}", e))
}

pub fn get_attachment(conn: &Connection, id: &str) -> Result<Attachment, String> {
    conn.query_row(
        "SELECT id, message_id, name, file_path, mime_type, size, created_at FROM attachments WHERE id = ?1",
        params![id],
        |row| {
            Ok(Attachment {
                id: row.get(0)?,
                message_id: row.get(1)?,
                name: row.get(2)?,
                file_path: row.get(3)?,
                mime_type: row.get(4)?,
                size: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    )
    .map_err(|e| format!("Failed to get attachment: {}", e))
}

// ─── Message Parts ───

pub fn create_message_part(
    conn: &Connection,
    message_id: &str,
    part_type: &str,
    content: &str,
    tool_call_id: Option<&str>,
    tool_name: Option<&str>,
    tool_arguments: Option<&str>,
    tool_is_error: Option<bool>,
    order: i32,
) -> Result<MessagePart, String> {
    let id = Uuid::new_v4().to_string();
    let now = now_str();

    conn.execute(
        "INSERT INTO message_parts (id, message_id, type, content, tool_call_id, tool_name, tool_arguments, tool_is_error, \"order\", created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![id, message_id, part_type, content, tool_call_id, tool_name, tool_arguments, tool_is_error, order, now],
    )
    .map_err(|e| format!("Failed to create message part: {}", e))?;

    Ok(MessagePart {
        id,
        message_id: message_id.to_string(),
        part_type: part_type.to_string(),
        content: content.to_string(),
        tool_call_id: tool_call_id.map(|s| s.to_string()),
        tool_name: tool_name.map(|s| s.to_string()),
        tool_arguments: tool_arguments.map(|s| s.to_string()),
        tool_is_error,
        order,
        created_at: now,
    })
}

pub fn get_message_parts(conn: &Connection, message_id: &str) -> Result<Vec<MessagePart>, String> {
    let mut stmt = conn
        .prepare("SELECT id, message_id, type, content, tool_call_id, tool_name, tool_arguments, tool_is_error, \"order\", created_at FROM message_parts WHERE message_id = ?1 ORDER BY \"order\" ASC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt
        .query_map(params![message_id], |row| {
            Ok(MessagePart {
                id: row.get(0)?,
                message_id: row.get(1)?,
                part_type: row.get(2)?,
                content: row.get(3)?,
                tool_call_id: row.get(4)?,
                tool_name: row.get(5)?,
                tool_arguments: row.get(6)?,
                tool_is_error: row.get(7)?,
                order: row.get(8)?,
                created_at: row.get(9)?,
            })
        })
        .map_err(|e| format!("Failed to query message parts: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect message parts: {}", e))
}

// ─── Delete Messages ───

pub fn delete_messages_from(conn: &Connection, session_id: &str, message_id: &str) -> Result<(), String> {
    // First get the created_at time of the target message
    let created_at: String = conn.query_row(
        "SELECT created_at FROM messages WHERE id = ?1 AND session_id = ?2",
        params![message_id, session_id],
        |row| row.get(0),
    )
    .map_err(|e| format!("Failed to get message: {}", e))?;

    // Delete all messages from this time onwards (including the target message)
    conn.execute(
        "DELETE FROM messages WHERE session_id = ?1 AND created_at >= ?2",
        params![session_id, created_at],
    )
    .map_err(|e| format!("Failed to delete messages: {}", e))?;

    // Update session preview with the last remaining message
    let last_message_id: Option<String> = conn.query_row(
        "SELECT id FROM messages WHERE session_id = ?1 ORDER BY created_at DESC LIMIT 1",
        params![session_id],
        |row| row.get(0),
    ).ok();

    if let Some(msg_id) = last_message_id {
        let _ = update_session_preview_from_parts(conn, session_id, &msg_id);
    } else {
        // No messages left, clear preview
        let _ = crate::repository::session_repo::update_session_preview(conn, session_id, "");
    }

    Ok(())
}

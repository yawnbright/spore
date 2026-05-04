use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::models::{Attachment, Message};

fn now_str() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub fn get_messages(conn: &Connection, session_id: &str) -> Result<Vec<Message>, String> {
    let mut stmt = conn
        .prepare("SELECT id, session_id, role, content, created_at FROM messages WHERE session_id = ?1 ORDER BY created_at ASC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let mut messages = Vec::new();
    let rows = stmt
        .query_map(params![session_id], |row| {
            Ok(Message {
                id: row.get(0)?,
                session_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                attachments: Vec::new(),
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| format!("Failed to query messages: {}", e))?;

    for row in rows {
        let mut msg = row.map_err(|e| format!("Failed to read message: {}", e))?;
        msg.attachments = get_attachments_by_message(conn, &msg.id).unwrap_or_default();
        messages.push(msg);
    }

    Ok(messages)
}

pub fn create_message(conn: &Connection, session_id: &str, role: &str, content: &str) -> Result<Message, String> {
    let id = Uuid::new_v4().to_string();
    let now = now_str();

    conn.execute(
        "INSERT INTO messages (id, session_id, role, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, session_id, role, content, now],
    )
    .map_err(|e| format!("Failed to create message: {}", e))?;

    // Update session preview
    let preview = if content.chars().count() > 50 {
        content.chars().take(50).collect::<String>() + "..."
    } else {
        content.to_string()
    };
    let _ = crate::repository::session_repo::update_session_preview(conn, session_id, &preview);

    Ok(Message {
        id,
        session_id: session_id.to_string(),
        role: role.to_string(),
        content: content.to_string(),
        attachments: Vec::new(),
        created_at: now,
    })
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

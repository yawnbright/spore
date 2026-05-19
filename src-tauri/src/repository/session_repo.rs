use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::models::Session;

fn now_str() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub fn get_sessions(conn: &Connection) -> Result<Vec<Session>, String> {
    let mut stmt = conn
        .prepare("SELECT id, title, agent_id, model_provider, model_name, last_message_preview, created_at, updated_at FROM sessions ORDER BY updated_at DESC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Session {
                id: row.get(0)?,
                title: row.get(1)?,
                agent_id: row.get(2)?,
                model_provider: row.get(3)?,
                model_name: row.get(4)?,
                last_message_preview: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })
        .map_err(|e| format!("Failed to query sessions: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect sessions: {}", e))
}

pub fn get_session(conn: &Connection, id: &str) -> Result<Session, String> {
    conn.query_row(
        "SELECT id, title, agent_id, model_provider, model_name, last_message_preview, created_at, updated_at FROM sessions WHERE id = ?1",
        params![id],
        |row| {
            Ok(Session {
                id: row.get(0)?,
                title: row.get(1)?,
                agent_id: row.get(2)?,
                model_provider: row.get(3)?,
                model_name: row.get(4)?,
                last_message_preview: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    )
    .map_err(|e| format!("Failed to get session: {}", e))
}

pub fn create_session(conn: &Connection, agent_id: Option<&str>, title: &str) -> Result<Session, String> {
    let id = Uuid::new_v4().to_string();
    let now = now_str();

    let (model_provider, model_name) = if let Some(aid) = agent_id {
        conn.query_row(
            "SELECT model_provider, model_name FROM agents WHERE id = ?1",
            params![aid],
            |row| Ok((row.get::<_, Option<String>>(0)?, row.get::<_, Option<String>>(1)?)),
        )
        .unwrap_or((None, None))
    } else {
        (None, None)
    };

    conn.execute(
        "INSERT INTO sessions (id, title, agent_id, model_provider, model_name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, title, agent_id, model_provider, model_name, now, now],
    )
    .map_err(|e| format!("Failed to create session: {}", e))?;

    Ok(Session {
        id,
        title: title.to_string(),
        agent_id: agent_id.map(|s| s.to_string()),
        model_provider,
        model_name,
        last_message_preview: None,
        created_at: now.clone(),
        updated_at: now,
    })
}

pub fn update_session(conn: &Connection, id: &str, title: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE sessions SET title = ?1, updated_at = ?2 WHERE id = ?3",
        params![title, now_str(), id],
    )
    .map_err(|e| format!("Failed to update session: {}", e))?;
    Ok(())
}

pub fn update_session_preview(conn: &Connection, id: &str, preview: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE sessions SET last_message_preview = ?1, updated_at = ?2 WHERE id = ?3",
        params![preview, now_str(), id],
    )
    .map_err(|e| format!("Failed to update session preview: {}", e))?;
    Ok(())
}

pub fn update_session_model(conn: &Connection, id: &str, model_provider: &str, model_name: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE sessions SET model_provider = ?1, model_name = ?2, updated_at = ?3 WHERE id = ?4",
        params![model_provider, model_name, now_str(), id],
    )
    .map_err(|e| format!("Failed to update session model: {}", e))?;
    Ok(())
}

pub fn delete_session(conn: &Connection, id: &str) -> Result<(), String> {
    // Collect attachment file paths before deleting
    let attachment_paths: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT file_path FROM attachments WHERE message_id IN (SELECT id FROM messages WHERE session_id = ?1)")
            .map_err(|e| format!("Failed to prepare: {}", e))?;
        let rows = stmt
            .query_map(params![id], |row| row.get(0))
            .map_err(|e| format!("Failed to query attachments: {}", e))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to collect attachment paths: {}", e))?
    };

    // Delete attachment files from disk
    for path in &attachment_paths {
        let dir = std::path::Path::new(path).parent();
        if let Some(dir) = dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    // Delete attachments records
    conn.execute("DELETE FROM attachments WHERE message_id IN (SELECT id FROM messages WHERE session_id = ?1)", params![id])
        .map_err(|e| format!("Failed to delete attachments: {}", e))?;

    // Delete messages
    conn.execute("DELETE FROM messages WHERE session_id = ?1", params![id])
        .map_err(|e| format!("Failed to delete messages: {}", e))?;

    // Delete session
    conn.execute("DELETE FROM sessions WHERE id = ?1", params![id])
        .map_err(|e| format!("Failed to delete session: {}", e))?;

    Ok(())
}

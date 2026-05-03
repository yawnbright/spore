use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::models::*;

pub fn now_str() -> String {
    chrono::Utc::now().to_rfc3339()
}

// ─── User ───

pub fn get_user(conn: &Connection) -> Result<User, String> {
    conn.query_row(
        "SELECT id, name, avatar FROM user_info WHERE id = 'default'",
        [],
        |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar: row.get(2)?,
            })
        },
    )
    .map_err(|e| format!("Failed to get user: {}", e))
}

pub fn update_user(conn: &Connection, name: &str, avatar: Option<&str>) -> Result<(), String> {
    conn.execute(
        "UPDATE user_info SET name = ?1, avatar = ?2 WHERE id = 'default'",
        params![name, avatar],
    )
    .map_err(|e| format!("Failed to update user: {}", e))?;
    Ok(())
}

// ─── Session ───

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

    // Get agent's model config if agent_id is provided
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

pub fn delete_session(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM messages WHERE session_id = ?1", params![id])
        .map_err(|e| format!("Failed to delete messages: {}", e))?;
    conn.execute("DELETE FROM sessions WHERE id = ?1", params![id])
        .map_err(|e| format!("Failed to delete session: {}", e))?;
    Ok(())
}

// ─── Message ───

pub fn get_messages(conn: &Connection, session_id: &str) -> Result<Vec<Message>, String> {
    let mut stmt = conn
        .prepare("SELECT id, session_id, role, content, created_at FROM messages WHERE session_id = ?1 ORDER BY created_at ASC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt
        .query_map(params![session_id], |row| {
            Ok(Message {
                id: row.get(0)?,
                session_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| format!("Failed to query messages: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect messages: {}", e))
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
    let preview = if content.len() > 50 {
        format!("{}...", &content[..50])
    } else {
        content.to_string()
    };
    let _ = update_session_preview(conn, session_id, &preview);

    Ok(Message {
        id,
        session_id: session_id.to_string(),
        role: role.to_string(),
        content: content.to_string(),
        created_at: now,
    })
}

// ─── Agent ───

pub fn get_agents(conn: &Connection) -> Result<Vec<Agent>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, nickname, description, avatar, manifest_path, agent_dir, model_provider, model_name, created_at, updated_at FROM agents ORDER BY created_at DESC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Agent {
                id: row.get(0)?,
                name: row.get(1)?,
                nickname: row.get(2)?,
                description: row.get(3)?,
                avatar: row.get(4)?,
                manifest_path: row.get(5)?,
                agent_dir: row.get(6)?,
                model_provider: row.get(7)?,
                model_name: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .map_err(|e| format!("Failed to query agents: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect agents: {}", e))
}

pub fn get_agent(conn: &Connection, id: &str) -> Result<Agent, String> {
    conn.query_row(
        "SELECT id, name, nickname, description, avatar, manifest_path, agent_dir, model_provider, model_name, created_at, updated_at FROM agents WHERE id = ?1",
        params![id],
        |row| {
            Ok(Agent {
                id: row.get(0)?,
                name: row.get(1)?,
                nickname: row.get(2)?,
                description: row.get(3)?,
                avatar: row.get(4)?,
                manifest_path: row.get(5)?,
                agent_dir: row.get(6)?,
                model_provider: row.get(7)?,
                model_name: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        },
    )
    .map_err(|e| format!("Failed to get agent: {}", e))
}

pub fn upsert_agent(conn: &Connection, agent: &Agent) -> Result<(), String> {
    conn.execute(
        "INSERT INTO agents (id, name, nickname, description, avatar, manifest_path, agent_dir, model_provider, model_name, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            description = excluded.description,
            manifest_path = excluded.manifest_path,
            agent_dir = excluded.agent_dir,
            updated_at = excluded.updated_at",
        params![
            agent.id,
            agent.name,
            agent.nickname,
            agent.description,
            agent.avatar,
            agent.manifest_path,
            agent.agent_dir,
            agent.model_provider,
            agent.model_name,
            agent.created_at,
            agent.updated_at,
        ],
    )
    .map_err(|e| format!("Failed to upsert agent: {}", e))?;
    Ok(())
}

pub fn update_agent(
    conn: &Connection,
    id: &str,
    nickname: Option<&str>,
    avatar: Option<&str>,
    model_provider: Option<&str>,
    model_name: Option<&str>,
) -> Result<(), String> {
    conn.execute(
        "UPDATE agents SET nickname = ?1, avatar = ?2, model_provider = ?3, model_name = ?4, updated_at = ?5 WHERE id = ?6",
        params![nickname, avatar, model_provider, model_name, now_str(), id],
    )
    .map_err(|e| format!("Failed to update agent: {}", e))?;
    Ok(())
}

pub fn remove_agent(conn: &Connection, id: &str) -> Result<(), String> {
    // Delete messages of associated sessions
    conn.execute(
        "DELETE FROM messages WHERE session_id IN (SELECT id FROM sessions WHERE agent_id = ?1)",
        params![id],
    )
    .map_err(|e| format!("Failed to delete agent messages: {}", e))?;
    // Delete associated sessions
    conn.execute("DELETE FROM sessions WHERE agent_id = ?1", params![id])
        .map_err(|e| format!("Failed to delete agent sessions: {}", e))?;
    // Delete the agent
    conn.execute("DELETE FROM agents WHERE id = ?1", params![id])
        .map_err(|e| format!("Failed to remove agent: {}", e))?;
    Ok(())
}

// ─── Model Providers ───

pub fn get_model_providers(conn: &Connection) -> Result<Vec<ModelProvider>, String> {
    let mut stmt = conn
        .prepare("SELECT id, provider_name, base_url, api_type, api_key, is_preset, created_at FROM model_providers ORDER BY is_preset DESC, provider_name ASC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(ModelProvider {
                id: row.get(0)?,
                provider_name: row.get(1)?,
                base_url: row.get(2)?,
                api_type: row.get(3)?,
                api_key: row.get(4)?,
                is_preset: row.get::<_, i32>(5)? != 0,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| format!("Failed to query providers: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect providers: {}", e))
}

pub fn get_provider_by_name(conn: &Connection, name: &str) -> Result<ModelProvider, String> {
    conn.query_row(
        "SELECT id, provider_name, base_url, api_type, api_key, is_preset, created_at FROM model_providers WHERE provider_name = ?1",
        params![name],
        |row| {
            Ok(ModelProvider {
                id: row.get(0)?,
                provider_name: row.get(1)?,
                base_url: row.get(2)?,
                api_type: row.get(3)?,
                api_key: row.get(4)?,
                is_preset: row.get::<_, i32>(5)? != 0,
                created_at: row.get(6)?,
            })
        },
    )
    .map_err(|e| format!("Failed to get provider: {}", e))
}

pub fn add_custom_provider(
    conn: &Connection,
    provider_name: &str,
    base_url: &str,
    api_type: &str,
    api_key: Option<&str>,
) -> Result<ModelProvider, String> {
    let id = Uuid::new_v4().to_string();
    let now = now_str();

    conn.execute(
        "INSERT INTO model_providers (id, provider_name, base_url, api_type, api_key, is_preset, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
        params![id, provider_name, base_url, api_type, api_key, now],
    )
    .map_err(|e| format!("Failed to add provider: {}", e))?;

    Ok(ModelProvider {
        id,
        provider_name: provider_name.to_string(),
        base_url: base_url.to_string(),
        api_type: api_type.to_string(),
        api_key: api_key.map(|s| s.to_string()),
        is_preset: false,
        created_at: now,
    })
}

pub fn update_provider_api_key(conn: &Connection, provider_id: &str, api_key: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE model_providers SET api_key = ?1 WHERE id = ?2",
        params![api_key, provider_id],
    )
    .map_err(|e| format!("Failed to update api key: {}", e))?;
    Ok(())
}

pub fn delete_provider(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM preset_models WHERE provider_id = ?1", params![id])
        .map_err(|e| format!("Failed to delete preset models: {}", e))?;
    conn.execute("DELETE FROM model_providers WHERE id = ?1 AND is_preset = 0", params![id])
        .map_err(|e| format!("Failed to delete provider: {}", e))?;
    Ok(())
}

pub fn upsert_preset_provider(
    conn: &Connection,
    provider_name: &str,
    base_url: &str,
    api_type: &str,
) -> Result<String, String> {
    // Check if already exists
    let existing = conn.query_row(
        "SELECT id FROM model_providers WHERE provider_name = ?1 AND is_preset = 1",
        params![provider_name],
        |row| row.get::<_, String>(0),
    );

    match existing {
        Ok(id) => Ok(id),
        Err(_) => {
            let id = Uuid::new_v4().to_string();
            let now = now_str();
            conn.execute(
                "INSERT INTO model_providers (id, provider_name, base_url, api_type, is_preset, created_at) VALUES (?1, ?2, ?3, ?4, 1, ?5)",
                params![id, provider_name, base_url, api_type, now],
            )
            .map_err(|e| format!("Failed to insert preset provider: {}", e))?;
            Ok(id)
        }
    }
}

pub fn upsert_preset_model(
    conn: &Connection,
    provider_id: &str,
    model_name: &str,
    capabilities: Option<&str>,
) -> Result<(), String> {
    let id = format!("{}:{}", provider_id, model_name);
    conn.execute(
        "INSERT OR REPLACE INTO preset_models (id, provider_id, model_name, capabilities) VALUES (?1, ?2, ?3, ?4)",
        params![id, provider_id, model_name, capabilities],
    )
    .map_err(|e| format!("Failed to upsert preset model: {}", e))?;
    Ok(())
}

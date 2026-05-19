use rusqlite::{params, Connection};

use crate::models::Agent;

fn now_str() -> String {
    chrono::Utc::now().to_rfc3339()
}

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

pub fn update_agent_info(
    conn: &Connection,
    id: &str,
    name: &str,
    description: Option<&str>,
) -> Result<(), String> {
    conn.execute(
        "UPDATE agents SET name = ?1, description = ?2, updated_at = ?3 WHERE id = ?4",
        params![name, description, now_str(), id],
    )
    .map_err(|e| format!("Failed to update agent info: {}", e))?;
    Ok(())
}

pub fn remove_agent(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute(
        "DELETE FROM messages WHERE session_id IN (SELECT id FROM sessions WHERE agent_id = ?1)",
        params![id],
    )
    .map_err(|e| format!("Failed to delete agent messages: {}", e))?;
    conn.execute("DELETE FROM sessions WHERE agent_id = ?1", params![id])
        .map_err(|e| format!("Failed to delete agent sessions: {}", e))?;
    conn.execute("DELETE FROM agents WHERE id = ?1", params![id])
        .map_err(|e| format!("Failed to remove agent: {}", e))?;
    Ok(())
}

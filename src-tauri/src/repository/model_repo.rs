use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::models::{ModelProvider, PresetModel};

fn now_str() -> String {
    chrono::Utc::now().to_rfc3339()
}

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

pub fn get_models_by_provider(conn: &Connection, provider_name: &str) -> Result<Vec<PresetModel>, String> {
    let mut stmt = conn
        .prepare("SELECT pm.id, pm.provider_id, pm.model_name, pm.capabilities FROM preset_models pm JOIN model_providers mp ON pm.provider_id = mp.id WHERE mp.provider_name = ?1 ORDER BY pm.model_name ASC")
        .map_err(|e| format!("Failed to prepare: {}", e))?;

    let rows = stmt
        .query_map(params![provider_name], |row| {
            Ok(PresetModel {
                id: row.get(0)?,
                provider_id: row.get(1)?,
                model_name: row.get(2)?,
                capabilities: row.get(3)?,
            })
        })
        .map_err(|e| format!("Failed to query models: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect models: {}", e))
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

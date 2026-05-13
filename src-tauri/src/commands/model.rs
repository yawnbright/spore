use crate::db::DbConn;
use crate::models::{ModelProvider, PresetModel, PresetProviderConfig};
use crate::repository::model_repo;
use tauri::State;

#[tauri::command]
pub fn get_model_providers(db: State<'_, DbConn>) -> Result<Vec<ModelProvider>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    model_repo::get_model_providers(&conn)
}

#[tauri::command]
pub fn get_models_by_provider(db: State<'_, DbConn>, provider_name: String) -> Result<Vec<PresetModel>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    model_repo::get_models_by_provider(&conn, &provider_name)
}

#[tauri::command]
pub fn add_custom_provider(
    db: State<'_, DbConn>,
    provider_name: String,
    base_url: String,
    api_type: String,
    api_key: Option<String>,
) -> Result<ModelProvider, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    model_repo::add_custom_provider(&conn, &provider_name, &base_url, &api_type, api_key.as_deref())
}

#[tauri::command]
pub fn update_provider_api_key(
    db: State<'_, DbConn>,
    provider_id: String,
    api_key: String,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    model_repo::update_provider_api_key(&conn, &provider_id, &api_key)
}

#[tauri::command]
pub fn delete_provider(db: State<'_, DbConn>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;
    model_repo::delete_provider(&conn, &id)
}

#[tauri::command]
pub fn load_preset_models(db: State<'_, DbConn>, json_content: String) -> Result<(), String> {
    let presets: Vec<PresetProviderConfig> =
        serde_json::from_str(&json_content).map_err(|e| format!("Failed to parse preset models: {}", e))?;

    let conn = db.0.lock().map_err(|e| format!("Lock error: {}", e))?;

    for preset in &presets {
        let provider_id = model_repo::upsert_preset_provider(
            &conn,
            &preset.provider_name,
            &preset.base_url,
            &preset.api_type,
        )?;

        for model in &preset.supported_models {
            let capabilities = model
                .capabilities
                .as_ref()
                .map(|c| serde_json::to_string(c).unwrap_or_default());
            model_repo::upsert_preset_model(&conn, &provider_id, &model.name, capabilities.as_deref())?;
        }
    }

    Ok(())
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProvider {
    pub id: String,
    pub provider_name: String,
    pub base_url: String,
    pub api_type: String,
    pub api_key: Option<String>,
    pub is_preset: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetProviderConfig {
    pub provider_name: String,
    pub base_url: String,
    pub api_type: String,
    pub supported_models: Vec<PresetModelConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetModelConfig {
    pub name: String,
    pub capabilities: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetModel {
    pub id: String,
    pub provider_id: String,
    pub model_name: String,
    pub capabilities: Option<String>,
}

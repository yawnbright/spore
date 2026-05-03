use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub nickname: Option<String>,
    pub description: Option<String>,
    pub avatar: Option<String>,
    pub manifest_path: String,
    pub agent_dir: String,
    pub model_provider: Option<String>,
    pub model_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentManifest {
    pub name: String,
    pub description: Option<String>,
    pub version: Option<String>,
    pub author: Option<String>,
    pub prompt: Option<String>,
    pub pages: Option<String>,
    pub assets: Option<String>,
}

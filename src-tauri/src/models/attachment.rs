use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub message_id: String,
    pub name: String,
    pub file_path: String,
    pub mime_type: String,
    pub size: i64,
    pub created_at: String,
}

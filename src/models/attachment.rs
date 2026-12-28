use serde::{Deserialize, Serialize};

/// Ảnh/file đính kèm được upload lên Catbox.moe và lưu URL công khai.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub owner_id: String,
    pub url: String,
    pub file_name: String,
    pub mime_type: String,
    pub size: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

use serde::{Deserialize, Serialize};

/// Loại attachment: file tải lên Catbox hay URL đối ngoại.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AttachmentType {
    #[default]
    File,
    Url,
}

/// Metadata Open Graph thu được từ URL attachment (chỉ có ý nghĩa với loại Url).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OgCache {
    pub title: Option<String>,
    pub description: Option<String>,
    pub image: Option<String>,
    pub site_name: Option<String>,
}

/// Ảnh/file đính kèm. Hỗ trợ cả file upload Catbox lẫn URL đối ngoại
/// (với cache Open Graph lưu vào database).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub owner_id: String,
    pub url: String,
    pub file_name: String,
    pub mime_type: String,
    pub size: u64,
    #[serde(default)]
    pub attachment_type: AttachmentType,
    /// Cache Open Graph của URL (chỉ điền cho loại Url).
    #[serde(default)]
    pub og_cache: Option<OgCache>,
    pub created_at: i64,
    pub updated_at: i64,
}

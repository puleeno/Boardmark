//! Upload ảnh lên Catbox.moe và tải thumbnail về để hiển thị.
//!
//! Userhash được bake vào binary lúc build từ `.env` (`BOARDMARK_CATBOX_USERHASH`,
//! xem build.rs). Không có userhash thì upload vẫn hoạt động ở chế độ ẩn danh,
//! nhưng file không quản lý được trên tài khoản Catbox.

use crate::models::attachment::{Attachment, AttachmentType, OgCache};
use chrono::Utc;
use regex::Regex;
use uuid::Uuid;

const CATBOX_API: &str = "https://catbox.moe/user/api.php";
const MAX_FILE_BYTES: usize = 50 * 1024 * 1024; // 50 MB
// Catbox's nginx drops requests without a User-Agent, so every request must set one.
const USER_AGENT: &str = concat!("Boardmark/", env!("CARGO_PKG_VERSION"));

const OG_TITLE: &str = r#"<meta[^>]+property\s*=\s*["']og:title["'][^>]+content\s*=\s*["']([^"']*)["']"#;
const OG_DESCRIPTION: &str =
    r#"<meta[^>]+property\s*=\s*["']og:description["'][^>]+content\s*=\s*["']([^"']*)["']"#;
const OG_IMAGE: &str = r#"<meta[^>]+property\s*=\s*["']og:image(["':]*)["'][^>]+content\s*=\s*["']([^"']*)["']"#;
const OG_SITE_NAME: &str =
    r#"<meta[^>]+property\s*=\s*["']og:site_name["'][^>]+content\s*=\s*["']([^"']*)["']"#;
const HTML_TITLE: &str = r#"(?i)<title[^>]*>([^<]+)</title>"#;

/// Lấy tên miền dùng làm tên file gợi ý cho URL attachment.
fn domain_of(url: &str) -> String {
    let host = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or(url);
    let host = host.split(':').next().unwrap_or(host);
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

/// Trích xuất nội dung thuộc tính `content` từ thẻ meta đã match.
fn meta_content(caps: &regex::Captures) -> Option<String> {
    // OG_IMAGE có 2 capture group (vì property có thể chứa dấu hai chấm),
    // các trường khác chỉ 1 group là URL.
    let idx = if caps.len() >= 3 { 2 } else { 1 };
    caps.get(idx)
        .map(|m| m.as_str().trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Tải HTML của URL và trích xuất metadata Open Graph (title/description/image/site_name).
pub async fn fetch_og_metadata(url: String) -> Result<OgCache, String> {
    let response = http_client()
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Fetch OG failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }

    let html = response
        .text()
        .await
        .map_err(|e| format!("Read HTML failed: {}", e))?;

    let mut cache = OgCache::default();

    if let Ok(re) = Regex::new(OG_TITLE) {
        if let Some(caps) = re.captures(&html) {
            cache.title = meta_content(&caps);
        }
    }
    if cache.title.is_none() {
        if let Ok(re) = Regex::new(HTML_TITLE) {
            if let Some(caps) = re.captures(&html) {
                cache.title = caps.get(1).map(|m| m.as_str().trim().to_string());
            }
        }
    }
    if let Ok(re) = Regex::new(OG_DESCRIPTION) {
        if let Some(caps) = re.captures(&html) {
            cache.description = meta_content(&caps);
        }
    }
    if let Ok(re) = Regex::new(OG_IMAGE) {
        if let Some(caps) = re.captures(&html) {
            cache.image = meta_content(&caps);
        }
    }
    if let Ok(re) = Regex::new(OG_SITE_NAME) {
        if let Some(caps) = re.captures(&html) {
            cache.site_name = meta_content(&caps);
        }
    }

    Ok(cache)
}

/// Tạo Attachment kiểu URL từ chuỗi thô, chưa có OG cache (sau này sẽ điền qua fetch_og_metadata).
pub fn make_url_attachment(owner_id: String, url: String) -> Attachment {
    let now = Utc::now().timestamp();
    let file_name = domain_of(&url);
    Attachment {
        id: Uuid::new_v4().to_string(),
        owner_id,
        url,
        file_name,
        mime_type: "text/html".to_string(),
        size: 0,
        attachment_type: AttachmentType::Url,
        og_cache: None,
        created_at: now,
        updated_at: now,
    }
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

/// File đã chọn từ dialog, đã đọc bytes sẵn sàng upload.
#[derive(Debug, Clone)]
pub struct PickedFile {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub mime_type: String,
    pub size: u64,
}

fn catbox_userhash() -> Option<&'static str> {
    option_env!("BOARDMARK_CATBOX_USERHASH")
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn mime_for(file_name: &str) -> String {
    let ext = file_name
        .rsplit('.')
        .next()
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "tif" | "tiff" => "image/tiff",
        "avif" => "image/avif",
        _ => "application/octet-stream",
    }
    .to_string()
}

/// Mở dialog chọn nhiều ảnh, đọc bytes và trả về danh sách file hợp lệ.
pub async fn pick_image_files() -> Vec<PickedFile> {
    let files = rfd::AsyncFileDialog::new()
        .add_filter(
            "Images",
            &["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg", "avif"],
        )
        .pick_files()
        .await
        .unwrap_or_default();

    let mut picked = Vec::new();
    for handle in files {
        let file_name = handle.file_name();
        let bytes = handle.read().await;
        if bytes.is_empty() || bytes.len() > MAX_FILE_BYTES {
            continue;
        }
        picked.push(PickedFile {
            mime_type: mime_for(&file_name),
            size: bytes.len() as u64,
            file_name,
            bytes,
        });
    }
    picked
}

/// Upload một file lên Catbox.moe, trả về `Attachment` đã có URL công khai.
pub async fn upload_to_catbox(
    owner_id: String,
    file: PickedFile,
) -> Result<Attachment, String> {
    let part = reqwest::multipart::Part::bytes(file.bytes)
        .file_name(file.file_name.clone())
        .mime_str(&file.mime_type)
        .map_err(|e| format!("Invalid mime type: {}", e))?;

    let mut form = reqwest::multipart::Form::new()
        .text("reqtype", "fileupload")
        .part("fileToUpload", part);
    if let Some(hash) = catbox_userhash() {
        form = form.text("userhash", hash);
    }

    let response = http_client()
        .post(CATBOX_API)
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("Upload request failed: {}", e))?;

    // Catbox đôi khi trả 500 kèm URL trong body khi upload thành công,
    // nên check body trước rồi mới xét status.
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("Read response failed: {}", e))?
        .trim()
        .to_string();

    if body.starts_with("http://") || body.starts_with("https://") {
        let now = Utc::now().timestamp();
        return Ok(Attachment {
            id: Uuid::new_v4().to_string(),
            owner_id,
            url: body,
            file_name: file.file_name,
            mime_type: file.mime_type,
            size: file.size,
            attachment_type: AttachmentType::File,
            og_cache: None,
            created_at: now,
            updated_at: now,
        });
    }

    Err(format!(
        "Catbox returned {}: {}",
        status,
        if body.is_empty() { "empty response" } else { &body }
    ))
}

/// Kiểm tra magic bytes để tránh đưa HTML/error page vào image widget.
fn looks_like_image(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) // PNG
        || bytes.starts_with(&[0xFF, 0xD8, 0xFF]) // JPEG
        || bytes.starts_with(b"GIF8") // GIF
        || (bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
        || bytes.starts_with(b"BM") // BMP
        || bytes.starts_with(b"\x00\x00\x01\x00") // ICO
        || bytes.starts_with(b"II*\x00") || bytes.starts_with(b"MM\x00*") // TIFF
        || (bytes.len() >= 12 && &bytes[4..8] == b"ftyp") // AVIF/HEIC
        || bytes.starts_with(b"<") // SVG/XML
}

/// Tải bytes ảnh từ URL để hiển thị thumbnail trong app.
pub async fn download_image(url: String) -> Result<Vec<u8>, String> {
    let response = http_client()
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Read image failed: {}", e))?
        .to_vec();

    if bytes.is_empty() || bytes.len() > MAX_FILE_BYTES {
        return Err("Image too large or empty".to_string());
    }
    if !looks_like_image(&bytes) {
        return Err("Downloaded content is not an image".to_string());
    }

    Ok(bytes)
}

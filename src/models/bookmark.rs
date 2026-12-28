use chrono::{DateTime, Local, TimeZone};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BookmarkContentType {
    Link,
    Article,
    Video,
    Image,
    Document,
}

impl BookmarkContentType {
    pub fn all() -> &'static [BookmarkContentType] {
        &[
            BookmarkContentType::Link,
            BookmarkContentType::Article,
            BookmarkContentType::Video,
            BookmarkContentType::Image,
            BookmarkContentType::Document,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            BookmarkContentType::Link => "Công cụ / Web",
            BookmarkContentType::Article => "Bài viết",
            BookmarkContentType::Video => "Video",
            BookmarkContentType::Image => "Hình ảnh",
            BookmarkContentType::Document => "Tài liệu",
        }
    }

    pub fn color_hex(&self) -> &'static str {
        match self {
            BookmarkContentType::Link => "#1D63D8",
            BookmarkContentType::Article => "#0F766E",
            BookmarkContentType::Video => "#BE123C",
            BookmarkContentType::Image => "#4338CA",
            BookmarkContentType::Document => "#B45309",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkViewMode {
    List,
    Grid,
    Headlines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkSortMode {
    Newest,
    Oldest,
    Title,
    Domain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkCollection {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub color: String,
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub owner_id: String,
    pub url: String,
    pub domain: String,
    pub title: String,
    pub excerpt: String,
    pub collection_id: String, // "" = Inbox
    pub content_type: BookmarkContentType,
    pub tags: Vec<String>,
    pub cover_color: String,
    pub favorite: bool,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

pub const COLLECTION_COLORS: &[&str] = &[
    "#1D63D8", "#0F766E", "#15803D", "#B45309",
    "#BE123C", "#4338CA", "#475569", "#0369A1",
];

pub fn sanitize_http_url(raw: &str) -> Option<String> {
    let trimmed = raw.replace(['\r', '\n', '\t'], "").trim().to_string();
    if trimmed.is_empty() {
        return None;
    }
    let has_scheme = trimmed.to_lowercase().starts_with("http://")
        || trimmed.to_lowercase().starts_with("https://");
    let candidate = if has_scheme {
        trimmed
    } else {
        format!("https://{}", trimmed)
    };
    // Basic validation
    let after_scheme = candidate
        .strip_prefix("https://")
        .or_else(|| candidate.strip_prefix("http://"))?;
    let host = after_scheme.split('/').next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    if host != "localhost" && !host.contains('.') {
        return None;
    }
    Some(candidate.chars().take(2000).collect())
}

pub fn extract_domain(url: &str) -> String {
    let after_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let host = after_scheme.split('/').next().unwrap_or("");
    let host_no_port = host.split(':').next().unwrap_or(host);
    host_no_port
        .strip_prefix("www.")
        .unwrap_or(host_no_port)
        .chars()
        .take(200)
        .collect()
}

pub fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut seen = Vec::new();
    for t in tags {
        let cleaned = t
            .trim()
            .trim_start_matches('#')
            .to_lowercase()
            .chars()
            .take(40)
            .collect::<String>();
        if !cleaned.is_empty() && !seen.contains(&cleaned) {
            seen.push(cleaned);
            if seen.len() >= 8 {
                break;
            }
        }
    }
    seen
}

pub fn format_bookmark_date_vi(ts: i64) -> String {
    if ts <= 0 {
        return "Vừa xong".to_string();
    }
    if let Some(dt) = Local.timestamp_opt(ts, 0).single() {
        use chrono::Datelike;
        let dt: DateTime<Local> = dt;
        format!("{} thg {}", dt.day(), dt.month())
    } else {
        "Vừa xong".to_string()
    }
}

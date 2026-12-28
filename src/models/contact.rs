use serde::{Deserialize, Serialize};

use super::attachment::Attachment;

/// Một liên hệ trong danh bạ, lưu tất cả phương thức liên lạc.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub nickname: String,
    pub company: String,
    pub address: String,
    pub phone: String,
    pub facebook: String,
    pub telegram: String,
    pub zalo: String,
    pub whatsapp: String,
    pub instagram: String,
    pub twitter: String,
    pub color: String,
    #[serde(default = "default_contact_group")]
    pub group: String,
    #[serde(default)]
    pub favorite: bool,
    /// Ảnh/file đính kèm (upload Catbox).
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

fn default_contact_group() -> String {
    "other".to_string()
}

/// Nhóm danh bạ: (key lưu trong data, label i18n key).
pub const CONTACT_GROUPS: &[(&str, &str)] = &[
    ("family", "Family"),
    ("customer", "Customer"),
    ("partner", "Partner"),
    ("friend", "Friend"),
    ("other", "Other"),
];

pub const CONTACT_COLORS: &[&str] = &[
    "#1D63D8", "#0F766E", "#4338CA", "#B45309",
    "#15803D", "#BE123C", "#0369A1", "#475569",
];

/// Các phương thức liên lạc hiển thị trên card danh bạ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactChannel {
    Phone,
    Facebook,
    Telegram,
    Zalo,
    Whatsapp,
    Instagram,
    Twitter,
}

impl ContactChannel {
    pub const ALL: &[ContactChannel] = &[
        ContactChannel::Phone,
        ContactChannel::Facebook,
        ContactChannel::Telegram,
        ContactChannel::Zalo,
        ContactChannel::Whatsapp,
        ContactChannel::Instagram,
        ContactChannel::Twitter,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ContactChannel::Phone => "Phone",
            ContactChannel::Facebook => "Facebook",
            ContactChannel::Telegram => "Telegram",
            ContactChannel::Zalo => "Zalo",
            ContactChannel::Whatsapp => "WhatsApp",
            ContactChannel::Instagram => "Instagram",
            ContactChannel::Twitter => "Twitter",
        }
    }
}

impl Contact {
    pub fn channel_value(&self, ch: ContactChannel) -> &str {
        match ch {
            ContactChannel::Phone => &self.phone,
            ContactChannel::Facebook => &self.facebook,
            ContactChannel::Telegram => &self.telegram,
            ContactChannel::Zalo => &self.zalo,
            ContactChannel::Whatsapp => &self.whatsapp,
            ContactChannel::Instagram => &self.instagram,
            ContactChannel::Twitter => &self.twitter,
        }
    }

    /// URL mở khi click vào một phương thức liên lạc.
    /// Trả về None nếu giá trị trông như đã là URL đầy đủ.
    pub fn channel_url(&self, ch: ContactChannel) -> Option<String> {
        let raw = self.channel_value(ch).trim();
        if raw.is_empty() {
            return None;
        }
        if raw.starts_with("http://") || raw.starts_with("https://") {
            return Some(raw.to_string());
        }
        let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
        let handle = raw.trim_start_matches('@');
        Some(match ch {
            ContactChannel::Phone => format!("tel:{}", raw),
            ContactChannel::Facebook => format!("https://facebook.com/{}", handle),
            ContactChannel::Telegram => format!("https://t.me/{}", handle),
            ContactChannel::Zalo => {
                if digits.len() >= 8 {
                    format!("https://zalo.me/{}", digits)
                } else {
                    format!("https://zalo.me/{}", handle)
                }
            }
            ContactChannel::Whatsapp => {
                if digits.len() >= 8 {
                    format!("https://wa.me/{}", digits)
                } else {
                    format!("https://wa.me/{}", handle)
                }
            }
            ContactChannel::Instagram => format!("https://instagram.com/{}", handle),
            ContactChannel::Twitter => format!("https://x.com/{}", handle),
        })
    }
}

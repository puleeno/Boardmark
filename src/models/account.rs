use serde::{Deserialize, Serialize};

use super::attachment::Attachment;

/// Loại tài khoản do người dùng tự quản lý (cá nhân, công việc, ngân hàng...).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountType {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub color: String,
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Một tài khoản đăng nhập. Các trường nhạy cảm (password, câu trả lời bảo
/// mật, backup/login codes) được lưu dạng ciphertext — xem `crate::crypto`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub owner_id: String,
    /// Tên dịch vụ / tài khoản (vd: "Gmail", "Facebook").
    pub name: String,
    /// Username / email đăng nhập.
    pub username: String,
    /// Mật khẩu — AES-256-GCM ciphertext (xem crypto.rs).
    pub password: String,
    /// URL trang đăng nhập.
    #[serde(default)]
    pub url: String,
    /// Ứng dụng dùng để đăng nhập (app, extension, thiết bị...).
    #[serde(default)]
    pub app: String,
    /// Gợi ý mật khẩu.
    #[serde(default)]
    pub password_hint: String,
    #[serde(default)]
    pub sec_q1: String,
    /// Câu trả lời bảo mật 1 — ciphertext.
    #[serde(default)]
    pub sec_a1: String,
    #[serde(default)]
    pub sec_q2: String,
    /// Câu trả lời bảo mật 2 — ciphertext.
    #[serde(default)]
    pub sec_a2: String,
    #[serde(default)]
    pub sec_q3: String,
    /// Câu trả lời bảo mật 3 — ciphertext.
    #[serde(default)]
    pub sec_a3: String,
    /// Backup/recovery codes — ciphertext, mỗi code một dòng.
    #[serde(default)]
    pub backup_codes: String,
    /// Mã đăng nhập 2FA / TOTP secret — ciphertext.
    #[serde(default)]
    pub login_code: String,
    #[serde(default)]
    pub notes: String,
    /// Ảnh/file đính kèm (upload Catbox).
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// id của AccountType; rỗng = chưa phân loại.
    #[serde(default)]
    pub type_id: String,
    #[serde(default)]
    pub favorite: bool,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

pub const ACCOUNT_TYPE_COLORS: &[&str] = &[
    "#1D63D8", "#0F766E", "#4338CA", "#B45309",
    "#15803D", "#BE123C", "#0369A1", "#475569",
];

/// Tên loại tài khoản mặc định cho workspace mới / data cũ chưa có loại nào.
pub fn default_account_type_seeds(owner_id: &str, now: i64) -> Vec<AccountType> {
    [
        ("Cá nhân", "#0F766E"),
        ("Công việc", "#1D63D8"),
        ("Tài chính", "#B45309"),
        ("Mạng xã hội", "#BE123C"),
        ("Khác", "#475569"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (name, color))| AccountType {
        id: format!("atype_{}_{}", owner_id, i),
        owner_id: owner_id.to_string(),
        name: name.to_string(),
        color: color.to_string(),
        position: (i as i64 + 1) * 1000,
        created_at: now,
        updated_at: now,
    })
    .collect()
}

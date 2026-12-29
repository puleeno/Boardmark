use std::fs;
use std::path::PathBuf;

use chrono::Utc;
use directories::ProjectDirs;
use libsql::Builder;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::account::{default_account_type_seeds, Account, AccountType};
use crate::models::bookmark::{Bookmark, BookmarkCollection, BookmarkContentType};
use crate::models::contact::Contact;
use crate::models::kanban::{
    BackgroundType, Board, BoardCard, BoardList, CardComment, CardPriority, ChecklistItem,
    Project, default_board_labels,
};
use crate::models::note::Note;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub uid: String,
    pub display_name: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceData {
    pub user: Option<UserProfile>,
    pub projects: Vec<Project>,
    pub boards: Vec<Board>,
    pub lists: Vec<BoardList>,
    pub cards: Vec<BoardCard>,
    pub checklists: Vec<ChecklistItem>,
    pub comments: Vec<CardComment>,
    pub collections: Vec<BookmarkCollection>,
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub notes: Vec<Note>,
    #[serde(default)]
    pub contacts: Vec<Contact>,
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub account_types: Vec<AccountType>,
    #[serde(default = "default_dark_mode")]
    pub dark_mode: bool,
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_dark_mode() -> bool {
    true
}

fn default_language() -> String {
    "en".to_string()
}

impl Default for WorkspaceData {
    fn default() -> Self {
        Self::seeded("local_user", "Puleeno", "local@boardmark.app")
    }
}

impl WorkspaceData {
    pub fn seeded(uid: &str, name: &str, email: &str) -> Self {
        let now = Utc::now().timestamp();
        let board_id = format!("main_{}", uid);
        let life_proj_id = format!("life_{}", uid);
        let work_proj_id = format!("work_{}", uid);

        let projects = vec![
            Project {
                id: life_proj_id.clone(),
                owner_id: uid.to_string(),
                name: "Cá nhân & Đời sống".to_string(),
                description: "Các công việc cá nhân, học tập và kế hoạch hàng ngày".to_string(),
                color: "#0F766E".to_string(),
                is_default: true,
                tags: vec!["cá nhân".to_string()],
                archived: false,
                position: 1000,
                created_at: now,
                updated_at: now,
            },
            Project {
                id: work_proj_id.clone(),
                owner_id: uid.to_string(),
                name: "Sản phẩm Boardmark".to_string(),
                description: "Phát triển ứng dụng quản lý công việc & dấu trang".to_string(),
                color: "#1D63D8".to_string(),
                is_default: false,
                tags: vec!["công ty".to_string(), "sản phẩm".to_string()],
                archived: false,
                position: 2000,
                created_at: now,
                updated_at: now,
            },
        ];

        let boards = vec![Board {
            id: board_id.clone(),
            title: "Không gian làm việc chính".to_string(),
            description: "Bảng Kanban tổng hợp công việc và dự án".to_string(),
            owner_id: uid.to_string(),
            background_type: BackgroundType::Image,
            background_value: "assets/images/board_cover_mountain_mist_1798332410293.jpg".to_string(),
            starred: true,
            archived: false,
            position: 1000,
            labels: default_board_labels(),
            labels_seeded: true,
            created_at: now,
            updated_at: now,
        }];

        let list_todo = Uuid::new_v4().to_string();
        let list_doing = Uuid::new_v4().to_string();
        let list_review = Uuid::new_v4().to_string();
        let list_done = Uuid::new_v4().to_string();

        let lists = vec![
            BoardList {
                id: list_todo.clone(),
                board_id: board_id.clone(),
                owner_id: uid.to_string(),
                title: "Cần làm".to_string(),
                position: 1000,
                wip_limit: 0,
                archived: false,
                created_at: now,
                updated_at: now,
            },
            BoardList {
                id: list_doing.clone(),
                board_id: board_id.clone(),
                owner_id: uid.to_string(),
                title: "Đang thực hiện".to_string(),
                position: 2000,
                wip_limit: 3,
                archived: false,
                created_at: now,
                updated_at: now,
            },
            BoardList {
                id: list_review.clone(),
                board_id: board_id.clone(),
                owner_id: uid.to_string(),
                title: "Đang kiểm tra".to_string(),
                position: 3000,
                wip_limit: 0,
                archived: false,
                created_at: now,
                updated_at: now,
            },
            BoardList {
                id: list_done.clone(),
                board_id: board_id.clone(),
                owner_id: uid.to_string(),
                title: "Hoàn thành".to_string(),
                position: 4000,
                wip_limit: 0,
                archived: false,
                created_at: now,
                updated_at: now,
            },
        ];

        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let tomorrow = (chrono::Local::now() + chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();
        let next_week = (chrono::Local::now() + chrono::Duration::days(5))
            .format("%Y-%m-%d")
            .to_string();

        let card1_id = Uuid::new_v4().to_string();
        let card2_id = Uuid::new_v4().to_string();
        let card3_id = Uuid::new_v4().to_string();
        let card4_id = Uuid::new_v4().to_string();

        let cards = vec![
            BoardCard {
                id: card1_id.clone(),
                board_id: board_id.clone(),
                list_id: list_todo.clone(),
                project_id: work_proj_id.clone(),
                owner_id: uid.to_string(),
                title: "Thiết kế giao diện bảng Kanban & Dấu trang".to_string(),
                description: "Hoàn thiện bố cục tối giản, hỗ trợ lọc theo dự án và nhãn màu.".to_string(),
                position: 1000,
                priority: CardPriority::High,
                label_ids: vec!["design".to_string(), "product".to_string()],
                attached_bookmark_ids: vec![],
                due_date: today.clone(),
                is_completed: false,
                assignee_name: name.to_string(),
                checklist_total: 2,
                checklist_done: 1,
                comment_count: 1,
                attachments: vec![],
                archived: false,
                created_at: now,
                updated_at: now,
            },
            BoardCard {
                id: card2_id.clone(),
                board_id: board_id.clone(),
                list_id: list_doing.clone(),
                project_id: work_proj_id.clone(),
                owner_id: uid.to_string(),
                title: "Chuyển đổi ứng dụng sang Rust & Iced".to_string(),
                description: "Xây dựng ứng dụng desktop native hiệu năng cao bằng Rust và thư viện Iced.".to_string(),
                position: 1000,
                priority: CardPriority::Urgent,
                label_ids: vec!["engineering".to_string(), "launch".to_string()],
                attached_bookmark_ids: vec![],
                due_date: tomorrow,
                is_completed: false,
                assignee_name: name.to_string(),
                checklist_total: 0,
                checklist_done: 0,
                comment_count: 0,
                attachments: vec![],
                archived: false,
                created_at: now,
                updated_at: now,
            },
            BoardCard {
                id: card3_id,
                board_id: board_id.clone(),
                list_id: list_review.clone(),
                project_id: life_proj_id.clone(),
                owner_id: uid.to_string(),
                title: "Tổng hợp tài liệu tham khảo UI/UX".to_string(),
                description: "Lưu các bài viết hay vào mục Dấu trang để tiện tra cứu.".to_string(),
                position: 1000,
                priority: CardPriority::Medium,
                label_ids: vec!["research".to_string()],
                attached_bookmark_ids: vec![],
                due_date: next_week,
                is_completed: false,
                assignee_name: name.to_string(),
                checklist_total: 0,
                checklist_done: 0,
                comment_count: 0,
                attachments: vec![],
                archived: false,
                created_at: now,
                updated_at: now,
            },
            BoardCard {
                id: card4_id,
                board_id: board_id.clone(),
                list_id: list_done.clone(),
                project_id: life_proj_id,
                owner_id: uid.to_string(),
                title: "Khởi tạo không gian làm việc Boardmark".to_string(),
                description: "Thiết lập cấu trúc dữ liệu và lưu trữ Turso.".to_string(),
                position: 1000,
                priority: CardPriority::Low,
                label_ids: vec!["qa".to_string()],
                attached_bookmark_ids: vec![],
                due_date: today,
                is_completed: true,
                assignee_name: name.to_string(),
                checklist_total: 0,
                checklist_done: 0,
                comment_count: 0,
                attachments: vec![],
                archived: false,
                created_at: now,
                updated_at: now,
            },
        ];

        let checklists = vec![
            ChecklistItem {
                id: Uuid::new_v4().to_string(),
                board_id: board_id.clone(),
                card_id: card1_id.clone(),
                owner_id: uid.to_string(),
                text: "Xác định bảng màu chính".to_string(),
                done: true,
                position: 1000,
                created_at: now,
                updated_at: now,
            },
            ChecklistItem {
                id: Uuid::new_v4().to_string(),
                board_id: board_id.clone(),
                card_id: card1_id.clone(),
                owner_id: uid.to_string(),
                text: "Kiểm tra hiển thị trên màn hình desktop".to_string(),
                done: false,
                position: 2000,
                created_at: now,
                updated_at: now,
            },
        ];

        let comments = vec![CardComment {
            id: Uuid::new_v4().to_string(),
            board_id,
            card_id: card1_id,
            owner_id: uid.to_string(),
            author_name: name.to_string(),
            text: "Đã kết nối cơ sở dữ liệu Turso.".to_string(),
            created_at: now,
            updated_at: now,
        }];

        let col_dev = Uuid::new_v4().to_string();
        let col_design = Uuid::new_v4().to_string();

        let collections = vec![
            BookmarkCollection {
                id: col_dev.clone(),
                owner_id: uid.to_string(),
                name: "Rust & Iced".to_string(),
                color: "#1D63D8".to_string(),
                position: 1000,
                created_at: now,
                updated_at: now,
            },
            BookmarkCollection {
                id: col_design.clone(),
                owner_id: uid.to_string(),
                name: "Cảm hứng Thiết kế".to_string(),
                color: "#0F766E".to_string(),
                position: 2000,
                created_at: now,
                updated_at: now,
            },
        ];

        let bookmarks = vec![
            Bookmark {
                id: Uuid::new_v4().to_string(),
                owner_id: uid.to_string(),
                url: "https://iced.rs".to_string(),
                domain: "iced.rs".to_string(),
                title: "Iced - A cross-platform GUI library for Rust".to_string(),
                excerpt: "Thư viện giao diện người dùng đa nền tảng viết bằng Rust theo kiến trúc Elm.".to_string(),
                collection_id: col_dev,
                content_type: BookmarkContentType::Link,
                tags: vec!["rust".to_string(), "gui".to_string()],
                cover_color: "#1D63D8".to_string(),
                favorite: true,
                attachments: vec![],
                archived: false,
                created_at: now,
                updated_at: now,
            },
            Bookmark {
                id: Uuid::new_v4().to_string(),
                owner_id: uid.to_string(),
                url: "https://turso.tech".to_string(),
                domain: "turso.tech".to_string(),
                title: "Turso - SQLite for Production".to_string(),
                excerpt: "Cơ sở dữ liệu libSQL phân tán cho ứng dụng hiện đại.".to_string(),
                collection_id: String::new(),
                content_type: BookmarkContentType::Document,
                tags: vec!["turso".to_string(), "database".to_string()],
                cover_color: "#0F766E".to_string(),
                favorite: true,
                attachments: vec![],
                archived: false,
                created_at: now,
                updated_at: now,
            },
        ];

        let notes = vec![
            Note {
                id: Uuid::new_v4().to_string(),
                owner_id: uid.to_string(),
                title: "Ghi chú chào mừng Boardmark".to_string(),
                content: "Đây là nơi lưu nhanh ý tưởng, tài liệu cuộc họp và ghi chú cá nhân.\n\nMọi thay đổi đều được lưu tự động vào local SQLite và đồng bộ lên Turso.".to_string(),
                checklist: vec![],
                attachments: vec![],
                color: "#1D63D8".to_string(),
                pinned: true,
                archived: false,
                created_at: now,
                updated_at: now,
            },
        ];

        let contacts = vec![Contact {
            id: Uuid::new_v4().to_string(),
            owner_id: uid.to_string(),
            name: "Nguyễn Văn An".to_string(),
            nickname: "An".to_string(),
            company: "Công ty ABC".to_string(),
            address: "123 Nguyễn Huệ, Quận 1, TP.HCM".to_string(),
            phone: "0901234567".to_string(),
            facebook: "an.nguyen".to_string(),
            telegram: "an_nguyen".to_string(),
            zalo: "0901234567".to_string(),
            whatsapp: "+84901234567".to_string(),
            instagram: "an.nguyen".to_string(),
            twitter: "annguyen".to_string(),
            color: "#1D63D8".to_string(),
            group: "partner".to_string(),
            favorite: true,
            attachments: vec![],
            archived: false,
            created_at: now,
            updated_at: now,
        }];

        Self {
            user: Some(UserProfile {
                uid: uid.to_string(),
                display_name: name.to_string(),
                email: email.to_string(),
            }),
            projects,
            boards,
            lists,
            cards,
            checklists,
            comments,
            collections,
            bookmarks,
            notes,
            contacts,
            accounts: Vec::new(),
            account_types: default_account_type_seeds(uid, now),
            dark_mode: true,
            language: "en".to_string(),
        }
    }
}

/// Data cũ (trước khi có quản lý tài khoản) chưa có loại tài khoản nào —
/// seed bộ loại mặc định để form account luôn có gì đó để chọn.
pub fn ensure_account_types(data: &mut WorkspaceData) {
    if data.account_types.is_empty() {
        let uid = data
            .user
            .as_ref()
            .map(|u| u.uid.clone())
            .unwrap_or_else(|| "local_user".to_string());
        data.account_types = default_account_type_seeds(&uid, Utc::now().timestamp());
    }
}

/// Seed nhãn mặc định đúng một lần cho mỗi board: board cũ chưa có nhãn
/// (payload thiếu trường `labels`) được gán từ BOARD_LABELS và đánh dấu
/// `labels_seeded`, còn board mà user đã xóa hết nhãn thì giữ nguyên
/// danh sách rỗng thay vì seed lại.
pub fn ensure_board_labels(data: &mut WorkspaceData) {
    for board in &mut data.boards {
        if board.labels_seeded {
            continue;
        }
        if board.labels.is_empty() {
            board.labels = default_board_labels();
        }
        board.labels_seeded = true;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    pub width: f32,
    pub height: f32,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            width: 1280.0,
            height: 820.0,
            x: None,
            y: None,
        }
    }
}

fn window_state_path() -> PathBuf {
    if let Some(proj_dirs) = ProjectDirs::from("app", "Boardmark", "Boardmark") {
        let dir = proj_dirs.data_dir();
        let _ = fs::create_dir_all(dir);
        dir.join("window_state.json")
    } else {
        PathBuf::from("boardmark_window_state.json")
    }
}

pub fn load_window_state() -> WindowState {
    let path = window_state_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut ws) = serde_json::from_str::<WindowState>(&content) {
            ws.width = ws.width.max(600.0);
            ws.height = ws.height.max(400.0);
            crate::platform::sanitize_window_position(&mut ws.x, &mut ws.y, ws.width, ws.height);
            return ws;
        }
    }
    WindowState::default()
}

pub fn save_window_state(ws: &WindowState) {
    let path = window_state_path();
    if let Ok(json) = serde_json::to_string_pretty(ws) {
        let _ = fs::write(path, json);
    }
}

fn data_file_path() -> PathBuf {
    if let Some(proj_dirs) = ProjectDirs::from("app", "Boardmark", "Boardmark") {
        let dir = proj_dirs.data_dir();
        let _ = fs::create_dir_all(dir);
        dir.join("workspace.json")
    } else {
        PathBuf::from("boardmark_workspace.json")
    }
}

pub fn load_local_cache() -> WorkspaceData {
    let path = data_file_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(data) = serde_json::from_str::<WorkspaceData>(&content) {
            return data;
        }
    }
    WorkspaceData::default()
}

pub fn save_local_cache(data: &WorkspaceData) {
    let path = data_file_path();
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(path, json);
    }
}

async fn open_primary_conn() -> Result<libsql::Connection, String> {
    let (url, token) = turso_credentials();
    if url.trim().is_empty() {
        return Err("TURSO_DATABASE_URL is not set".to_string());
    }
    let db = Builder::new_remote(url, token)
        .build()
        .await
        .map_err(|e| format!("Turso connect error: {}", e))?;
    db.connect()
        .map_err(|e| format!("Turso connection error: {}", e))
}

fn turso_credentials() -> (String, String) {
    let _ = dotenvy::dotenv();
    let url = std::env::var("TURSO_DATABASE_URL")
        .ok()
        .or_else(|| option_env!("TURSO_DATABASE_URL").map(str::to_string))
        .unwrap_or_default();
    let token = std::env::var("TURSO_AUTH_TOKEN")
        .ok()
        .or_else(|| option_env!("TURSO_AUTH_TOKEN").map(str::to_string))
        .unwrap_or_default();
    (url, token)
}

async fn ensure_schema(conn: &libsql::Connection) -> Result<(), libsql::Error> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS boardmark_items (
            kind TEXT NOT NULL,
            id TEXT NOT NULL,
            updated_at INTEGER NOT NULL,
            data TEXT NOT NULL,
            PRIMARY KEY (kind, id)
        )",
        (),
    )
    .await?;
    Ok(())
}

fn local_cache_secs() -> Option<i64> {
    let modified = fs::metadata(data_file_path()).ok()?.modified().ok()?;
    modified.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs() as i64)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SyncItem {
    kind: String,
    id: String,
    updated_at: i64,
    data: String,
}

#[derive(Debug, Clone, Default)]
pub struct SyncReport {
    pub changed: usize,
    pub deleted: usize,
}

fn sync_snapshot_path() -> PathBuf {
    if let Some(proj_dirs) = ProjectDirs::from("app", "Boardmark", "Boardmark") {
        let dir = proj_dirs.data_dir();
        let _ = fs::create_dir_all(dir);
        dir.join("workspace_synced.json")
    } else {
        PathBuf::from("boardmark_synced.json")
    }
}

fn load_snapshot() -> Option<WorkspaceData> {
    let content = fs::read_to_string(sync_snapshot_path()).ok()?;
    serde_json::from_str(&content).ok()
}

fn save_snapshot(data: &WorkspaceData) {
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(sync_snapshot_path(), json);
    }
}

fn empty_workspace() -> WorkspaceData {
    WorkspaceData {
        user: None,
        projects: Vec::new(),
        boards: Vec::new(),
        lists: Vec::new(),
        cards: Vec::new(),
        checklists: Vec::new(),
        comments: Vec::new(),
        collections: Vec::new(),
        bookmarks: Vec::new(),
        notes: Vec::new(),
        contacts: Vec::new(),
        accounts: Vec::new(),
        account_types: Vec::new(),
        dark_mode: true,
        language: "en".to_string(),
    }
}

fn workspaces_equal(a: &WorkspaceData, b: &WorkspaceData) -> bool {
    match (serde_json::to_value(a), serde_json::to_value(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn entity_item<T: Serialize>(kind: &str, entity: &T) -> Result<SyncItem, String> {
    let data = serde_json::to_string(entity).map_err(|e| e.to_string())?;
    let value: serde_json::Value =
        serde_json::from_str(&data).map_err(|e| e.to_string())?;
    let id = value
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing id".to_string())?
        .to_string();
    let updated_at = value
        .get("updated_at")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "missing updated_at".to_string())?;
    Ok(SyncItem {
        kind: kind.to_string(),
        id,
        updated_at,
        data,
    })
}

fn local_items(data: &WorkspaceData) -> Result<Vec<SyncItem>, String> {
    let mut items = Vec::new();
    for project in &data.projects {
        items.push(entity_item("project", project)?);
    }
    for board in &data.boards {
        items.push(entity_item("board", board)?);
    }
    for list in &data.lists {
        items.push(entity_item("list", list)?);
    }
    for card in &data.cards {
        items.push(entity_item("card", card)?);
    }
    for checklist in &data.checklists {
        items.push(entity_item("checklist", checklist)?);
    }
    for comment in &data.comments {
        items.push(entity_item("comment", comment)?);
    }
    for collection in &data.collections {
        items.push(entity_item("collection", collection)?);
    }
    for bookmark in &data.bookmarks {
        items.push(entity_item("bookmark", bookmark)?);
    }
    for note in &data.notes {
        items.push(entity_item("note", note)?);
    }
    for contact in &data.contacts {
        items.push(entity_item("contact", contact)?);
    }
    for account in &data.accounts {
        items.push(entity_item("account", account)?);
    }
    for account_type in &data.account_types {
        items.push(entity_item("account_type", account_type)?);
    }

    let max_ts = data
        .projects
        .iter()
        .map(|p| p.updated_at)
        .chain(data.boards.iter().map(|b| b.updated_at))
        .chain(data.lists.iter().map(|l| l.updated_at))
        .chain(data.cards.iter().map(|c| c.updated_at))
        .chain(data.checklists.iter().map(|c| c.updated_at))
        .chain(data.comments.iter().map(|c| c.updated_at))
        .chain(data.collections.iter().map(|c| c.updated_at))
        .chain(data.bookmarks.iter().map(|b| b.updated_at))
        .chain(data.notes.iter().map(|n| n.updated_at))
        .chain(data.contacts.iter().map(|c| c.updated_at))
        .chain(data.accounts.iter().map(|a| a.updated_at))
        .chain(data.account_types.iter().map(|t| t.updated_at))
        .max()
        .unwrap_or(0);

    let user = serde_json::to_string(&data.user).map_err(|e| e.to_string())?;
    items.push(SyncItem {
        kind: "user".to_string(),
        id: "profile".to_string(),
        updated_at: max_ts,
        data: user,
    });

    Ok(items)
}

fn items_to_workspace(items: &[SyncItem]) -> Result<WorkspaceData, String> {
    let mut data = empty_workspace();
    for item in items {
        match item.kind.as_str() {
            "project" => data.projects.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "board" => data.boards.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "list" => data.lists.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "card" => data.cards.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "checklist" => data.checklists.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "comment" => data.comments.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "collection" => data.collections.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "bookmark" => data.bookmarks.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "note" => data.notes.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "contact" => data.contacts.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "account" => data.accounts.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "account_type" => data.account_types.push(
                serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?,
            ),
            "user" => {
                data.user =
                    serde_json::from_str(&item.data).map_err(|e| format!("Turso data error: {}", e))?;
            }
            _ => {}
        }
    }
    Ok(data)
}

async fn fetch_items(conn: &libsql::Connection) -> Result<Vec<SyncItem>, String> {
    let mut rows = conn
        .query("SELECT kind, id, updated_at, data FROM boardmark_items", ())
        .await
        .map_err(|e| format!("Turso query error: {}", e))?;

    let mut items = Vec::new();
    while let Some(row) = rows.next().await.map_err(|e| format!("Turso row error: {}", e))? {
        items.push(SyncItem {
            kind: row.get(0).map_err(|e| format!("Turso get error: {}", e))?,
            id: row.get(1).map_err(|e| format!("Turso get error: {}", e))?,
            updated_at: row.get(2).map_err(|e| format!("Turso get error: {}", e))?,
            data: row.get(3).map_err(|e| format!("Turso get error: {}", e))?,
        });
    }
    Ok(items)
}

async fn upsert_item(conn: &libsql::Connection, item: &SyncItem) -> Result<(), String> {
    conn.execute(
        "INSERT INTO boardmark_items (kind, id, updated_at, data) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(kind, id) DO UPDATE SET updated_at = excluded.updated_at, data = excluded.data",
        libsql::params![
            item.kind.clone(),
            item.id.clone(),
            item.updated_at,
            item.data.clone()
        ],
    )
    .await
    .map_err(|e| format!("Turso upsert error: {}", e))?;
    Ok(())
}

async fn delete_item(conn: &libsql::Connection, item: &SyncItem) -> Result<(), String> {
    conn.execute(
        "DELETE FROM boardmark_items WHERE kind = ?1 AND id = ?2",
        libsql::params![item.kind.clone(), item.id.clone()],
    )
    .await
    .map_err(|e| format!("Turso delete error: {}", e))?;
    Ok(())
}

async fn push_delta(
    conn: &libsql::Connection,
    current: &WorkspaceData,
    baseline: &WorkspaceData,
) -> Result<SyncReport, String> {
    let current_items = local_items(current)?;
    let baseline_items = local_items(baseline)?;

    let baseline_map: std::collections::HashMap<(String, String), String> = baseline_items
        .iter()
        .map(|item| ((item.kind.clone(), item.id.clone()), item.data.clone()))
        .collect();

    let mut upserts = Vec::new();
    let mut seen: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    for item in &current_items {
        let key = (item.kind.clone(), item.id.clone());
        if baseline_map.get(&key) != Some(&item.data) {
            upserts.push(item.clone());
        }
        seen.insert(key);
    }
    let deletions: Vec<SyncItem> = baseline_items
        .iter()
        .filter(|item| !seen.contains(&(item.kind.clone(), item.id.clone())))
        .cloned()
        .collect();

    for item in &upserts {
        upsert_item(conn, item).await?;
    }
    for item in &deletions {
        delete_item(conn, item).await?;
    }

    Ok(SyncReport {
        changed: upserts.len(),
        deleted: deletions.len(),
    })
}

async fn migrate_legacy(conn: &libsql::Connection) -> Result<(), String> {
    let count: i64 = {
        let mut rows = conn
            .query("SELECT COUNT(*) FROM boardmark_items", ())
            .await
            .map_err(|e| format!("Turso query error: {}", e))?;
        match rows.next().await.map_err(|e| format!("Turso row error: {}", e))? {
            Some(row) => row.get(0).map_err(|e| format!("Turso get error: {}", e))?,
            None => 0,
        }
    };
    if count > 0 {
        return Ok(());
    }

    let legacy_count: i64 = match conn
        .query("SELECT COUNT(*) FROM boardmark_workspace", ())
        .await
    {
        Ok(mut rows) => match rows.next().await.map_err(|e| format!("Turso row error: {}", e))? {
            Some(row) => row.get(0).map_err(|e| format!("Turso get error: {}", e))?,
            None => 0,
        },
        Err(_) => 0,
    };
    if legacy_count == 0 {
        return Ok(());
    }

    let mut rows = conn
        .query(
            "SELECT data FROM boardmark_workspace WHERE id = 'default' LIMIT 1",
            (),
        )
        .await
        .map_err(|e| format!("Turso query error: {}", e))?;
    let Some(row) = rows.next().await.map_err(|e| format!("Turso row error: {}", e))? else {
        return Ok(());
    };
    let json: String = row.get(0).map_err(|e| format!("Turso get error: {}", e))?;
    let data: WorkspaceData =
        serde_json::from_str(&json).map_err(|e| format!("Legacy JSON error: {}", e))?;

    for item in local_items(&data)? {
        upsert_item(conn, &item).await?;
    }
    save_snapshot(&data);
    Ok(())
}

pub async fn load_from_turso() -> Result<WorkspaceData, String> {
    let conn = open_primary_conn().await?;
    ensure_schema(&conn)
        .await
        .map_err(|e| format!("Turso schema error: {}", e))?;
    migrate_legacy(&conn).await?;

    let remote_items = fetch_items(&conn).await?;
    let remote_data = items_to_workspace(&remote_items)?;
    let local = load_local_cache();
    let snapshot = load_snapshot();

    match snapshot {
        Some(baseline) => {
            if workspaces_equal(&local, &baseline) {
                let effective = if remote_items.is_empty() {
                    baseline.clone()
                } else {
                    remote_data.clone()
                };
                if !workspaces_equal(&effective, &baseline) {
                    save_snapshot(&effective);
                    save_local_cache(&effective);
                }
                Ok(effective)
            } else {
                let _ = push_delta(&conn, &local, &baseline).await?;
                save_snapshot(&local);
                save_local_cache(&local);
                Ok(local)
            }
        }
        None => {
            if remote_items.is_empty() {
                let data = local.clone();
                let _ = push_delta(&conn, &data, &empty_workspace()).await?;
                save_snapshot(&data);
                save_local_cache(&data);
                Ok(data)
            } else {
                let remote_max = remote_items.iter().map(|i| i.updated_at).max().unwrap_or(0);
                let local_newer =
                    local_cache_secs().map(|m| m as i64 > remote_max).unwrap_or(false);
                if local_newer && !workspaces_equal(&local, &remote_data) {
                    let _ = push_delta(&conn, &local, &remote_data).await?;
                    save_snapshot(&local);
                    Ok(local)
                } else {
                    save_snapshot(&remote_data.clone());
                    save_local_cache(&remote_data.clone());
                    Ok(remote_data)
                }
            }
        }
    }
}

pub async fn save_to_turso(data: WorkspaceData) -> Result<SyncReport, String> {
    save_local_cache(&data);
    let conn = open_primary_conn().await?;
    ensure_schema(&conn)
        .await
        .map_err(|e| format!("Turso schema error: {}", e))?;
    migrate_legacy(&conn).await?;

    let baseline = match load_snapshot() {
        Some(snapshot) => snapshot,
        None => items_to_workspace(&fetch_items(&conn).await?)?,
    };

    let report = push_delta(&conn, &data, &baseline).await?;
    save_snapshot(&data);
    Ok(report)
}

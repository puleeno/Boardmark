use std::fs;
use std::path::PathBuf;

use chrono::Utc;
use directories::ProjectDirs;
use libsql::Builder;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::bookmark::{Bookmark, BookmarkCollection, BookmarkContentType};
use crate::models::kanban::{
    BackgroundType, Board, BoardCard, BoardList, CardComment, CardPriority, ChecklistItem,
    Project,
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
                cover_color: "#1D63D8".to_string(),
                label_ids: vec!["design".to_string(), "product".to_string()],
                attached_bookmark_ids: vec![],
                due_date: today.clone(),
                is_completed: false,
                assignee_name: name.to_string(),
                checklist_total: 2,
                checklist_done: 1,
                comment_count: 1,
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
                cover_color: "#0F766E".to_string(),
                label_ids: vec!["engineering".to_string(), "launch".to_string()],
                attached_bookmark_ids: vec![],
                due_date: tomorrow,
                is_completed: false,
                assignee_name: name.to_string(),
                checklist_total: 0,
                checklist_done: 0,
                comment_count: 0,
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
                cover_color: String::new(),
                label_ids: vec!["research".to_string()],
                attached_bookmark_ids: vec![],
                due_date: next_week,
                is_completed: false,
                assignee_name: name.to_string(),
                checklist_total: 0,
                checklist_done: 0,
                comment_count: 0,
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
                cover_color: String::new(),
                label_ids: vec!["qa".to_string()],
                attached_bookmark_ids: vec![],
                due_date: today,
                is_completed: true,
                assignee_name: name.to_string(),
                checklist_total: 0,
                checklist_done: 0,
                comment_count: 0,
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
                color: "#1D63D8".to_string(),
                pinned: true,
                archived: false,
                created_at: now,
                updated_at: now,
            },
        ];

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
        }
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
        "CREATE TABLE IF NOT EXISTS boardmark_workspace (
            id TEXT PRIMARY KEY,
            data TEXT NOT NULL,
            updated_at INTEGER NOT NULL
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

pub async fn load_from_turso() -> Result<WorkspaceData, String> {
    let conn = open_primary_conn().await?;
    ensure_schema(&conn)
        .await
        .map_err(|e| format!("Turso schema error: {}", e))?;

    let mut rows = conn
        .query(
            "SELECT data, updated_at FROM boardmark_workspace WHERE id = 'default' LIMIT 1",
            (),
        )
        .await
        .map_err(|e| format!("Turso query error: {}", e))?;

    if let Some(row) = rows.next().await.map_err(|e| format!("Turso row error: {}", e))? {
        let json: String = row.get(0).map_err(|e| format!("Turso get error: {}", e))?;
        let updated_at: i64 = row.get(1).map_err(|e| format!("Turso get error: {}", e))?;
        let remote: WorkspaceData =
            serde_json::from_str(&json).map_err(|e| format!("JSON parse error: {}", e))?;

        let local = load_local_cache();
        let differs =
            serde_json::to_value(&local).ok() != serde_json::to_value(&remote).ok();
        let local_newer = local_cache_secs()
            .map(|m| m >= updated_at)
            .unwrap_or(false);

        if differs && local_newer {
            save_to_turso(local.clone()).await?;
            return Ok(local);
        }

        save_local_cache(&remote);
        return Ok(remote);
    }

    let local = load_local_cache();
    save_to_turso(local.clone()).await?;
    Ok(local)
}

pub async fn save_to_turso(data: WorkspaceData) -> Result<(), String> {
    save_local_cache(&data);
    let conn = open_primary_conn().await?;
    ensure_schema(&conn)
        .await
        .map_err(|e| format!("Turso schema error: {}", e))?;

    let json = serde_json::to_string(&data).map_err(|e| format!("JSON error: {}", e))?;
    let now = Utc::now().timestamp();

    conn.execute(
        "INSERT INTO boardmark_workspace (id, data, updated_at) VALUES ('default', ?1, ?2)
         ON CONFLICT(id) DO UPDATE SET data = excluded.data, updated_at = excluded.updated_at",
        libsql::params![json, now],
    )
    .await
    .map_err(|e| format!("Turso save error: {}", e))?;

    Ok(())
}

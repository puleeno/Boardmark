use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundType {
    Color,
    Gradient,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardPriority {
    Low,
    Medium,
    High,
    Urgent,
}

impl CardPriority {
    pub fn all() -> &'static [CardPriority] {
        &[
            CardPriority::Low,
            CardPriority::Medium,
            CardPriority::High,
            CardPriority::Urgent,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            CardPriority::Urgent => "Khẩn cấp",
            CardPriority::High => "Cao",
            CardPriority::Medium => "Trung bình",
            CardPriority::Low => "Thấp",
        }
    }

    pub fn color_hex(&self) -> &'static str {
        match self {
            CardPriority::Urgent => "#DC2626",
            CardPriority::High => "#D97706",
            CardPriority::Medium => "#1D63D8",
            CardPriority::Low => "#64748B",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Board,
    Calendar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceSection {
    Kanban,
    Bookmarks,
    Notes,
    Projects,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub description: String,
    pub color: String,
    pub is_default: bool,
    pub archived: bool,
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

pub const PROJECT_COLORS: &[&str] = &[
    "#0F766E", "#1D63D8", "#4338CA", "#B45309",
    "#15803D", "#BE123C", "#0369A1", "#475569",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    pub id: String,
    pub title: String,
    pub description: String,
    pub owner_id: String,
    pub background_type: BackgroundType,
    pub background_value: String,
    pub starred: bool,
    pub archived: bool,
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardList {
    pub id: String,
    pub board_id: String,
    pub owner_id: String,
    pub title: String,
    pub position: i64,
    pub wip_limit: i64,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardCard {
    pub id: String,
    pub board_id: String,
    pub list_id: String,
    pub project_id: String,
    pub owner_id: String,
    pub title: String,
    pub description: String,
    pub position: i64,
    pub priority: CardPriority,
    pub cover_color: String,
    pub label_ids: Vec<String>,
    pub attached_bookmark_ids: Vec<String>,
    pub due_date: String, // YYYY-MM-DD or empty
    pub is_completed: bool,
    pub assignee_name: String,
    pub checklist_total: usize,
    pub checklist_done: usize,
    pub comment_count: usize,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChecklistItem {
    pub id: String,
    pub board_id: String,
    pub card_id: String,
    pub owner_id: String,
    pub text: String,
    pub done: bool,
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardComment {
    pub id: String,
    pub board_id: String,
    pub card_id: String,
    pub owner_id: String,
    pub author_name: String,
    pub text: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone)]
pub struct LabelDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
}

pub const BOARD_LABELS: &[LabelDefinition] = &[
    LabelDefinition { id: "design", name: "Thiết kế", color: "#0F766E" },
    LabelDefinition { id: "engineering", name: "Kỹ thuật", color: "#1D4ED8" },
    LabelDefinition { id: "product", name: "Sản phẩm", color: "#4338CA" },
    LabelDefinition { id: "content", name: "Nội dung", color: "#B45309" },
    LabelDefinition { id: "customer", name: "Khách hàng", color: "#15803D" },
    LabelDefinition { id: "qa", name: "Kiểm thử", color: "#BE123C" },
    LabelDefinition { id: "research", name: "Nghiên cứu", color: "#475569" },
    LabelDefinition { id: "launch", name: "Ra mắt", color: "#0369A1" },
];

pub fn find_label(id: &str) -> Option<&'static LabelDefinition> {
    BOARD_LABELS.iter().find(|l| l.id == id)
}

pub const COVER_COLOR_PRESETS: &[(&str, &str)] = &[
    ("", "Không màu bìa"),
    ("#1D63D8", "Xanh coban"),
    ("#0F766E", "Xanh mòng két"),
    ("#15803D", "Xanh lục bảo"),
    ("#D97706", "Vàng hổ phách"),
    ("#BE123C", "Đỏ hồng trầm"),
    ("#334155", "Xám đá phiến"),
];

pub const BACKGROUND_PRESETS: &[(&str, &str, BackgroundType, &str, bool)] = &[
    ("img-mountain", "Sương núi", BackgroundType::Image, "assets/images/board_cover_mountain_mist_1798332410293.jpg", true),
    ("img-slate", "Chân trời biển", BackgroundType::Image, "assets/images/board_cover_slate_horizon_1798332412763.jpg", true),
    ("img-stone", "Đá kiến trúc", BackgroundType::Image, "assets/images/board_cover_stone_geometry_1798332413702.jpg", true),
    ("img-sage", "Bóng lá xô thơm", BackgroundType::Image, "assets/images/board_cover_sage_shadow_1798332413968.jpg", false),
    ("color-ink", "Xanh mực trầm", BackgroundType::Color, "#1E293B", true),
    ("color-ocean", "Xanh đại dương", BackgroundType::Color, "#0F3D73", true),
    ("color-forest", "Rừng thông", BackgroundType::Color, "#134E4A", true),
    ("color-canvas", "Giấy sáng tối giản", BackgroundType::Color, "#ECEFF4", false),
    ("color-steel", "Xám thép lạnh", BackgroundType::Color, "#E2E8F0", false),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DueStatusFilter {
    All,
    Overdue,
    Today,
    Upcoming,
    None,
    Completed,
}

#[derive(Debug, Clone)]
pub struct CardFilters {
    pub query: String,
    pub project_id: String,
    pub label_id: String,
    pub priority: Option<CardPriority>,
    pub due_status: DueStatusFilter,
    pub show_archived: bool,
}

impl Default for CardFilters {
    fn default() -> Self {
        Self {
            query: String::new(),
            project_id: "all".to_string(),
            label_id: "all".to_string(),
            priority: None,
            due_status: DueStatusFilter::All,
            show_archived: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueState {
    None,
    Completed,
    Overdue,
    Today,
    Upcoming,
}

pub fn get_local_date_string() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn get_due_state(due_date: &str, is_completed: bool) -> DueState {
    if due_date.is_empty() {
        return DueState::None;
    }
    if is_completed {
        return DueState::Completed;
    }
    let today = get_local_date_string();
    if due_date < today.as_str() {
        DueState::Overdue
    } else if due_date == today.as_str() {
        DueState::Today
    } else {
        DueState::Upcoming
    }
}

pub fn format_short_date_vi(date_str: &str) -> String {
    if date_str.is_empty() {
        return String::new();
    }
    if let Ok(d) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        use chrono::Datelike;
        format!("{} thg {}", d.day(), d.month())
    } else {
        date_str.to_string()
    }
}

pub fn get_initials(name: &str) -> String {
    let cleaned = name.trim();
    if cleaned.is_empty() {
        return "BN".to_string();
    }
    let parts: Vec<&str> = cleaned.split_whitespace().collect();
    if parts.len() == 1 {
        parts[0].chars().take(2).collect::<String>().to_uppercase()
    } else {
        let first = parts[0].chars().next().unwrap_or('B');
        let last = parts[parts.len() - 1].chars().next().unwrap_or('N');
        format!("{}{}", first, last).to_uppercase()
    }
}

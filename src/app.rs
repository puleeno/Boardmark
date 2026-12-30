use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::{Datelike, Local, Utc};
use iced::widget::{button, column, container, mouse_area, row, stack, text, text_editor};
use iced::{Alignment, Element, Length, Point, Subscription, Task};
#[cfg(target_os = "windows")]
use iced::Color;
use uuid::Uuid;

use crate::models::attachment::{Attachment, AttachmentType, OgCache};
use crate::models::bookmark::{
    extract_domain, normalize_tags, sanitize_http_url, Bookmark, BookmarkCollection,
    BookmarkContentType, BookmarkSortMode, COLLECTION_COLORS,
};
use crate::models::account::{Account, AccountType, ACCOUNT_TYPE_COLORS};
use crate::models::contact::{Contact, CONTACT_COLORS};
use crate::models::note::NoteChecklistItem;
use crate::models::kanban::{
    BackgroundType, Board, BoardCard, BoardLabel, BoardList, CardComment, CardFilters,
    CardPriority, ChecklistItem, Project, ViewMode, WorkspaceSection, LABEL_COLORS,
    PROJECT_COLORS, default_board_labels,
};
use crate::i18n::{self, Lang};
use crate::search::{SearchEngine, SearchResults};
use crate::storage::{self, UserProfile, WorkspaceData};
use crate::theme;
use crate::views;

use std::fs::OpenOptions;
use std::io::Write;
fn log_drag(msg: &str) {
    let path = "C:\\Users\\Administrator\\AppData\\Local\\Temp\\bm_drag.log";
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {}", chrono::Local::now().format("%H:%M:%S%.3f"), msg);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActiveModal {
    None,
    CardDetail(String),
    BoardSettings, // chỉnh sửa board duy nhất
    BookmarkForm(Option<String>),  // None = create, Some(id) = edit
    CollectionForm(Option<String>),
    ProjectForm(Option<String>),
    ArchivedCards,
    ListForm(String), // chỉnh sửa list (cột kanban)
    CardMenu(String),
    MoveCard(String), // modal chọn cột đích khi move card
    BookmarkMenu(String),
    NoteMenu(String),
    CommandPalette,
    TrelloImport,
    ContactForm(Option<String>), // None = create, Some(id) = edit
    AccountForm(Option<String>), // None = create, Some(id) = edit
    AccountTypes,                // quản lý loại tài khoản
    AccountTypeForm(Option<String>),
    LabelManager,                // quản lý nhãn (label) của board
    LabelForm(String),           // form sửa nhãn (label)
}

/// Dropdown nào đang mở trong card detail header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardDetailDropdown {
    Project,
    Priority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactField {
    Name,
    Nickname,
    Company,
    Address,
    Phone,
    Facebook,
    Telegram,
    Zalo,
    Whatsapp,
    Instagram,
    Twitter,
    Color,
    Group,
}

/// Toàn bộ input của form danh bạ — 12 trường nên gom vào một struct
/// thay vì mỗi field một message riêng.
#[derive(Debug, Clone, Default)]
pub struct ContactInputs {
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
    pub group: String,
    pub favorite: bool,
    pub attachments: Vec<Attachment>,
    /// Token định danh phiên form — dùng cho AttachmentTarget::ContactForm.
    pub form_token: String,
}

/// Field của form tài khoản — password/các câu trả lời/codes ở dạng
/// plaintext trong input, chỉ mã hoá khi lưu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountField {
    Name,
    Username,
    Password,
    Url,
    App,
    PasswordHint,
    SecQ1,
    SecA1,
    SecQ2,
    SecA2,
    SecQ3,
    SecA3,
    BackupCodes,
    LoginCode,
    Notes,
    TypeId,
}

#[derive(Debug, Clone, Default)]
pub struct AccountInputs {
    pub name: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub app: String,
    pub password_hint: String,
    pub sec_q1: String,
    pub sec_a1: String,
    pub sec_q2: String,
    pub sec_a2: String,
    pub sec_q3: String,
    pub sec_a3: String,
    pub backup_codes: String,
    pub login_code: String,
    pub notes: String,
    pub attachments: Vec<Attachment>,
    /// Token định danh phiên form — dùng cho AttachmentTarget::AccountForm.
    pub form_token: String,
    pub type_id: String,
    pub favorite: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AccountTypeInputs {
    pub name: String,
    pub color: String,
}

/// Đích đến của ảnh đính kèm: gắn vào card, note, hoặc form tài khoản.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentTarget {
    Card(String),
    Note(String),
    /// Form token: id của account khi edit, uuid tạm khi tạo mới — tránh
    /// upload xong lại gắn nhầm sang form khác nếu user đóng/mở modal nhanh.
    AccountForm(String),
    ContactForm(String),
    BookmarkForm(String),
}

/// Upload đang chờ Catbox trả về.
#[derive(Debug, Clone)]
pub struct PendingUpload {
    pub id: String,
    pub target: AttachmentTarget,
    pub file_name: String,
}

/// Trạng thái lightbox xem ảnh full-size: danh sách ảnh của entity hiện tại
/// + index đang xem (next/prev xoay vòng trong danh sách này).
#[derive(Debug, Clone)]
pub struct LightboxState {
    pub attachments: Vec<Attachment>,
    pub index: usize,
    /// Entity sở hữu các ảnh — cần để xóa attachment ngay trong lightbox.
    pub target: AttachmentTarget,
}

/// Trạng thái cache ảnh thumbnail (download từ URL Catbox).
/// Lưu `Handle` (Arc-based) thay vì Vec<u8> để clone rẻ mỗi frame và giữ
/// nguyên image id — tránh iced decode/upload lại texture liên tục.
#[derive(Debug, Clone)]
pub enum AttachmentImageState {
    Loading,
    Ready(iced::widget::image::Handle),
    Failed,
}

/// Điền form sửa tài khoản: giải mã các trường nhạy cảm bằng salt của build
/// hiện tại. Build khác salt sẽ thấy các trường này trống.
fn account_inputs_from(a: &Account) -> AccountInputs {
    let dec = |s: &str| crate::crypto::decrypt(s).unwrap_or_default();
    AccountInputs {
        name: a.name.clone(),
        username: a.username.clone(),
        password: dec(&a.password),
        url: a.url.clone(),
        app: a.app.clone(),
        password_hint: a.password_hint.clone(),
        sec_q1: a.sec_q1.clone(),
        sec_a1: dec(&a.sec_a1),
        sec_q2: a.sec_q2.clone(),
        sec_a2: dec(&a.sec_a2),
        sec_q3: a.sec_q3.clone(),
        sec_a3: dec(&a.sec_a3),
        backup_codes: dec(&a.backup_codes)
            .lines()
            .collect::<Vec<_>>()
            .join(", "),
        login_code: dec(&a.login_code),
        notes: a.notes.clone(),
        attachments: a.attachments.clone(),
        form_token: String::new(),
        type_id: a.type_id.clone(),
        favorite: a.favorite,
    }
}

#[derive(Debug, Clone)]
pub enum BookmarkFilterScope {
    All,
    Favorites,
    Inbox,
    Archived,
    Collection(String),
}

/// Boardmark dùng đúng 1 board duy nhất: giữ board đầu tiên (ưu tiên board
/// chưa lưu trữ), gộp mọi list/card/checklist/comment về board đó và xóa
/// các board còn lại (dữ liệu cũ có thể chứa nhiều board).
fn normalize_single_board(data: &mut WorkspaceData) {
    if data.boards.is_empty() {
        let now = Utc::now().timestamp();
        data.boards.push(Board {
            id: "main".to_string(),
            title: i18n::tr(Lang::from_code(&data.language), "Workspace"),
            description: String::new(),
            owner_id: data
                .user
                .as_ref()
                .map(|u| u.uid.clone())
                .unwrap_or_else(|| "local_user".to_string()),
            background_type: BackgroundType::Image,
            background_value:
                "assets/images/board_cover_mountain_mist_1798332410293.jpg".to_string(),
            starred: true,
            archived: false,
            position: 1000,
            labels: default_board_labels(),
            labels_seeded: true,
            created_at: now,
            updated_at: now,
        });
    }
    if let Some(pos) = data.boards.iter().position(|b| !b.archived) {
        if pos != 0 {
            data.boards.swap(0, pos);
        }
    }
    let main_id = data.boards[0].id.clone();
    data.boards.truncate(1);
    for l in &mut data.lists {
        l.board_id = main_id.clone();
    }
    for c in &mut data.cards {
        c.board_id = main_id.clone();
    }
    for i in &mut data.checklists {
        i.board_id = main_id.clone();
    }
    for c in &mut data.comments {
        c.board_id = main_id.clone();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncKind {
    Info,
    Warning,
    Danger,
}

#[derive(Debug, Clone)]
pub struct SyncStatus {
    pub kind: SyncKind,
    pub text: String,
}

pub struct BoardmarkApp {
    pub data: WorkspaceData,
    pub active_section: WorkspaceSection,
    pub active_board_id: String,
    pub view_mode: ViewMode,
    pub show_archived: bool,
    pub filters: CardFilters,
    pub active_modal: ActiveModal,

    // Kanban board horizontal scroll preservation across modal open/close.
    pub board_scroll_offset: f32,
    pub restore_board_scroll: bool,

    // Auth Gate inputs
    pub auth_name_input: String,
    pub auth_email_input: String,

    // Kanban inline inputs
    pub new_list_title: String,
    pub adding_list: bool,
    pub adding_card_list_id: Option<String>,
    pub new_card_title: String,
    pub list_title_input: String,
    pub list_wip_input: String,

    // Card Detail Modal inputs
    pub card_title_input: String,
    pub card_desc_editor: text_editor::Content,
    pub card_desc_preview: bool,
    pub card_desc_md_items: Vec<iced::widget::markdown::Item>,
    pub card_due_input: String,
    pub card_assignee_input: String,
    pub new_checklist_text: String,
    pub new_comment_text: String,
    /// URL đang nhập để đính kèm vào attachment target (chỉ hiện khi target khớp).
    pub url_attachment_input: String,
    /// Target hiện đang chờ thêm URL attachment (None = không đang nhập).
    pub url_attachment_target: Option<AttachmentTarget>,
    /// Dropdown project/priority trên header card detail + ô search của nó.
    pub card_dd_open: Option<CardDetailDropdown>,
    pub card_dd_query: String,

    // Board Modal inputs
    pub board_title_input: String,
    pub board_desc_editor: text_editor::Content,
    pub board_desc_preview: bool,
    pub board_desc_md_items: Vec<iced::widget::markdown::Item>,
    pub board_bg_type: BackgroundType,
    pub board_bg_value: String,

    // Project Modal inputs
    pub project_name_input: String,
    pub project_desc_editor: text_editor::Content,
    pub project_desc_preview: bool,
    pub project_desc_md_items: Vec<iced::widget::markdown::Item>,
    pub project_color_input: String,
    pub project_tags_input: String,
    pub account_notes_editor: text_editor::Content,
    pub account_notes_preview: bool,
    pub account_notes_md_items: Vec<iced::widget::markdown::Item>,

    // Label Manager inputs (thêm mới trong modal quản lý + sửa trong form)
    pub label_name_input: String,
    pub label_color_input: String,

    // Bookmark Manager state
    pub bm_scope: BookmarkFilterScope,
    pub bm_search: String,
    pub bm_sort_mode: BookmarkSortMode,
    pub bm_url_input: String,
    pub bm_title_input: String,
    pub bm_excerpt_input: String,
    pub bm_tags_input: String,
    pub bm_collection_input: String,
    pub bm_type_input: BookmarkContentType,
    pub bm_error: Option<String>,
    pub bm_attachments: Vec<Attachment>,
    pub bm_form_token: String,

    // Collection Modal inputs
    pub col_name_input: String,
    pub col_color_input: String,

    // Calendar state
    pub calendar_year: i32,
    pub calendar_month: u32,

    // Command Palette
    pub command_query: String,
    pub pending_save: bool,
    pub sync_status: Option<SyncStatus>,
    pub sync_busy: bool,
    // Drag & drop card between lists
    pub drag_card_id: Option<String>,
    pub drag_hover_list: Option<String>,
    pub drag_active: bool,
    drag_moved: bool,
    pub hovered_card_id: Option<String>,
    pub drag_cursor: Option<Point>,
    drag_press_pos: Option<Point>,
    drag_press_seq: u64,
    drag_insert: Option<(String, bool)>,
    last_drag_end: Option<std::time::Instant>,
    // Drag & drop list reorder
    pub drag_list_id: Option<String>,
    pub drag_list_moved: bool,
    pub list_hover: Option<(String, f32)>,
    drag_list_insert: Option<usize>,
    drag_list_press_pos: Option<Point>,
    last_titlebar_press: Option<std::time::Instant>,
    pub window_state: storage::WindowState,

    // Trello JSON import
    pub trello_error: Option<String>,

    // Notes
    pub active_note_id: Option<String>,
    pub note_search: String,
    pub note_title_input: String,
    pub note_content_input: text_editor::Content,
    pub note_preview: bool,
    pub note_md_items: Vec<iced::widget::markdown::Item>,
    pub note_checklist_text: String,

    // Contacts
    pub contact_query: String,
    pub contact_inputs: ContactInputs,

    // Accounts
    pub account_query: String,
    pub account_inputs: AccountInputs,
    pub account_type_inputs: AccountTypeInputs,
    pub revealed_account: Option<String>,
    /// Password đã giải mã của account đang reveal — giữ trong state để view
    /// borrow được (không leak plaintext vào element cục bộ).
    pub revealed_password: Option<String>,

    // Attachments (Catbox uploads)
    pub pending_uploads: Vec<PendingUpload>,
    pub attachment_images: HashMap<String, AttachmentImageState>,
    pub lightbox: Option<LightboxState>,
    /// Chỉ scan lại danh sách URL ảnh khi data attachment thay đổi —
    /// trước đây hàm ensure chạy sau MỌI message (kể cả mouse move).
    attachments_dirty: bool,

    // Performance: debounce save + reindex search ngoài UI thread
    /// Đánh dấu cần reindex; task nền rebuild engine rồi báo lại.
    search_dirty: bool,
    search_running: bool,
    /// Save Turso được gom qua debounce 400ms thay vì mỗi mutation một lần.
    save_debounce_armed: bool,
    pending_turso_data: Option<WorkspaceData>,
    /// Giới hạn số card render mỗi cột — click "Show more" để tăng dần.
    pub list_card_limits: HashMap<String, usize>,

    // Full-text search index (rebuilt on data change, off the UI thread)
    pub search_engine: SharedSearchEngine,
}

/// SearchEngine được chia sẻ giữa UI thread và task reindex chạy nền —
/// reindex toàn bộ index với data lớn đủ nặng để phải đưa ra khỏi UI thread.
#[derive(Clone)]
pub struct SharedSearchEngine(pub Arc<Mutex<SearchEngine>>);

impl SharedSearchEngine {
    pub fn new(engine: SearchEngine) -> Self {
        Self(Arc::new(Mutex::new(engine)))
    }

    /// Tra cứu với cache theo query — rẻ khi được gọi mỗi frame.
    pub fn search(&self, query: &str) -> Arc<SearchResults> {
        self.0
            .lock()
            .map(|e| e.search(query))
            .unwrap_or_else(|_| Arc::new(SearchResults::default()))
    }
}

impl std::fmt::Debug for SharedSearchEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedSearchEngine").finish()
    }
}

fn copy_to_clipboard(text: &str) {
    if let Ok(mut cb) = arboard::Clipboard::new() {
        let _ = cb.set_text(text.to_string());
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    // Auth
    AuthNameChanged(String),
    AuthEmailChanged(String),
    SignInLocal,
    SignOut,
    ToggleTheme,
    SetLanguage(String),

    // Window chrome (custom titlebar)
    TitlebarDrag,
    // Chỉ được tạo trên Windows (custom titlebar); stub trên macOS.
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    CloseWindow,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    MinimizeWindow,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    MaximizeWindow,

    // Navigation
    SwitchSection(WorkspaceSection),
    SwitchViewMode(ViewMode),
    ToggleShowArchived,
    OpenModal(ActiveModal),
    CloseModal,
    BoardScrollChanged(f32),

    // Kanban Filters
    FilterQueryChanged(String),

    // Kanban Lists
    StartAddList,
    CancelAddList,
    NewListTitleChanged(String),
    SubmitAddList,
    DeleteList(String),
    ListTitleChanged(String),
    ListWipChanged(String),
    SaveList,
    ArchiveList(String),

    // Kanban Cards
    StartAddCard(String),
    CancelAddCard,
    NewCardTitleChanged(String),
    SubmitAddCard(String),
    OpenCardDetail(String),
    ToggleCardCompleted(String),
    MoveCardToList(String, String),
    DeleteCard(String),
    ArchiveCard(String),
    ShowMoreListCards(String),

    // Card Detail Modal
    CardTitleChanged(String),
    CardDescAction(text_editor::Action),
    SetCardDescPreview(bool),
    CardDueChanged(String),
    CardAssigneeChanged(String),
    CardPriorityChanged(CardPriority),
    CardProjectChanged(String),
    ToggleCardDropdown(CardDetailDropdown),
    CardDropdownQueryChanged(String),
    ToggleCardLabel(String),
    SaveCardDetails,
    NewChecklistTextChanged(String),
    AddChecklistItem,
    ToggleChecklistItem(String),
    DeleteChecklistItem(String),
    NewCommentTextChanged(String),
    AddComment,

    // Board Modal
    BoardTitleChanged(String),
    BoardDescAction(text_editor::Action),
    SetBoardDescPreview(bool),
    BoardBgSelected(BackgroundType, String),
    PickBoardBackground,
    BoardBackgroundFilePicked(Option<String>),
    SaveBoard,

    // Label Manager (nhãn của board)
    OpenLabelManager,
    AddLabel,
    EditLabel(String),
    DeleteLabel(String),
    SaveLabel,
    NewLabelNameChanged(String),
    NewLabelColorChanged(String),

    // Project Modal
    ProjectNameChanged(String),
    ProjectDescAction(text_editor::Action),
    SetProjectDescPreview(bool),
    ProjectColorChanged(String),
    ProjectTagsChanged(String),
    SaveProject,
    DeleteProject(String),

    // Bookmarks
    BmScopeChanged(BookmarkFilterScope),
    BmSearchChanged(String),
    BmSortModeChanged(BookmarkSortMode),
    BmUrlChanged(String),
    BmTitleChanged(String),
    BmExcerptChanged(String),
    BmTagsChanged(String),
    BmCollectionChanged(String),
    BmTypeChanged(BookmarkContentType),
    SaveBookmark,
    ToggleBookmarkFavorite(String),
    ToggleBookmarkArchive(String),
    DeleteBookmark(String),
    OpenBookmarkUrl(String),

    // Collections
    ColNameChanged(String),
    ColColorChanged(String),
    SaveCollection,
    DeleteCollection(String),

    // Kanban drag & drop
    CardPress(String),
    CardRelease(String),
    CardHoldElapsed(u64, String),
    CardHoverEnter(String),
    CardHoverExit,
    DropZoneEnter(String, bool),
    DropZoneExit(String, bool),
    DragCursorMove(Point),
    ColumnRelease(String),
    ListDragEnter(String),
    ListDragExit,
    ListPress(String),
    ListColumnMove(String, f32),
    GlobalMouseUp,

    // Calendar
    CalendarPrevMonth,
    CalendarNextMonth,
    CalendarToday,

    // Command Palette
    CommandQueryChanged(String),
    KeyPress(iced::keyboard::Key, iced::keyboard::Modifiers),

    // Turso Sync
    TursoLoaded(Result<WorkspaceData, String>),
    TursoSaved(Result<storage::SyncReport, String>),
    SyncNow,
    SyncTick,
    /// Debounce 400ms sau mutation cuối cùng → flush save_to_turso.
    SaveDebounceElapsed,
    /// SearchEngine mới được rebuild xong trên thread nền.
    SearchReindexed(SharedSearchEngine),
    WindowEvent(iced::window::Event),
    ImportTrelloFile,
    TrelloFilePicked(Option<String>),

    // Notes
    SelectNote(String),
    CreateNote,
    NoteSearchChanged(String),
    NoteTitleChanged(String),
    NoteContentAction(text_editor::Action),
    SetNotePreview(bool),
    MarkdownExitEdit(u8),
    MarkdownLink(String),
    AccountNotesAction(text_editor::Action),
    SetAccountNotesPreview(bool),
    SetNoteFormat(crate::views::markdown_view::FormatKind),
    SetCardDescFormat(crate::views::markdown_view::FormatKind),
    SetBoardDescFormat(crate::views::markdown_view::FormatKind),
    SetProjectDescFormat(crate::views::markdown_view::FormatKind),
    SetAccountNotesFormat(crate::views::markdown_view::FormatKind),
    NoteChecklistTextChanged(String),
    AddNoteChecklistItem,
    ToggleNoteChecklistItem(String),
    DeleteNoteChecklistItem(String),
    ToggleNotePin(String),
    DeleteNote(String),

    // Contacts
    ContactQueryChanged(String),
    ContactFieldChanged(ContactField, String),
    SaveContact,
    DeleteContact(String),
    ToggleContactFavorite(String),
    ContactFavoriteToggled,

    // Accounts
    AccountQueryChanged(String),
    AccountFieldChanged(AccountField, String),
    AccountFavoriteToggled,
    SaveAccount,
    DeleteAccount(String),
    ToggleAccountFavorite(String),
    ToggleAccountReveal(String),
    CopyAccountUsername(String),
    CopyAccountPassword(String),
    CopyAccountBackupCodes(String),
    CopyAccountLoginCode(String),
    AccountTypeNameChanged(String),
    AccountTypeColorChanged(String),
    SaveAccountType,
    DeleteAccountType(String),
    OpenExternalUrl(String),

    // Attachments (Catbox image uploads)
    PickAttachments(AttachmentTarget),
    AttachmentsPicked(AttachmentTarget, Vec<crate::attachments::PickedFile>),
    AttachmentUploaded(AttachmentTarget, String, Result<Attachment, String>),
    DeleteAttachment(AttachmentTarget, String),
    AttachmentImageLoaded(String, Result<Vec<u8>, String>),

    // URL attachment + OG cache
    UrlAttachmentChanged(String),
    SetUrlAttachmentTarget(Option<AttachmentTarget>),
    AddUrlAttachment,
    AttachmentOgFetched(String, Result<OgCache, String>),

    // Lightbox xem ảnh full-size
    OpenAttachmentViewer(AttachmentTarget, Vec<Attachment>, usize),
    /// Xóa attachment đang xem trong lightbox.
    DeleteViewerAttachment,
    /// No-op: chặn click trên vùng modal card không xuyên xuống backdrop.
    ModalInteract,
    AttachmentViewerPrev,
    AttachmentViewerNext,
    CloseAttachmentViewer,
    /// No-op để chặn click xuyên qua ảnh xuống backdrop đóng lightbox.
    AttachmentViewerInteract,
}

/// Global event handler while a markdown field is in edit mode: leaves edit
/// mode when the left mouse button is pressed outside the field bounds, or
/// when Escape is pressed.
fn markdown_edit_event(
    event: iced::Event,
    _status: iced::event::Status,
    _id: iced::window::Id,
) -> Option<Message> {
    use crate::views::markdown_view as mv;
    match event {
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
            mv::set_cursor(position);
            None
        }
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => {
            let pos = mv::cursor_pos();
            for field_id in 0..5u8 {
                if mv::is_editing(field_id) {
                    let inside = match mv::bounds(field_id) {
                        Some(b) => pos.map(|p| b.contains(p)).unwrap_or(false),
                        None => false,
                    };
                    if !inside {
                        return Some(Message::MarkdownExitEdit(field_id));
                    }
                }
            }
            None
        }
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            ..
        }) => (0..5u8)
            .find(|id| mv::is_editing(*id))
            .map(Message::MarkdownExitEdit),
        _ => None,
    }
}

impl BoardmarkApp {
    pub fn new() -> (Self, Task<Message>) {
        let mut data = storage::load_local_cache();
        normalize_single_board(&mut data);
        let active_board_id = data
            .boards
            .first()
            .map(|b| b.id.clone())
            .unwrap_or_default();

        let now = Local::now();

        let mut app = Self {
            data,
            active_section: WorkspaceSection::Kanban,
            active_board_id,
            view_mode: ViewMode::Board,
            show_archived: false,
            filters: CardFilters::default(),
            active_modal: ActiveModal::None,
            board_scroll_offset: 0.0,
            restore_board_scroll: false,

            auth_name_input: "Puleeno".to_string(),
            auth_email_input: "local@boardmark.app".to_string(),

            new_list_title: String::new(),
            adding_list: false,
            adding_card_list_id: None,
            new_card_title: String::new(),
            list_title_input: String::new(),
            list_wip_input: String::new(),

            card_title_input: String::new(),
            card_desc_editor: text_editor::Content::new(),
            card_desc_preview: true,
            card_desc_md_items: Vec::new(),
            card_due_input: String::new(),
            card_assignee_input: String::new(),
            new_checklist_text: String::new(),
            new_comment_text: String::new(),
            url_attachment_input: String::new(),
            url_attachment_target: None,
            card_dd_open: None,
            card_dd_query: String::new(),

            board_title_input: String::new(),
            board_desc_editor: text_editor::Content::new(),
            board_desc_preview: true,
            board_desc_md_items: Vec::new(),
            board_bg_type: BackgroundType::Image,
            board_bg_value: "assets/images/board_cover_mountain_mist_1798332410293.jpg".to_string(),

            project_name_input: String::new(),
            project_desc_editor: text_editor::Content::new(),
            project_desc_preview: true,
            project_desc_md_items: Vec::new(),
            project_color_input: PROJECT_COLORS[0].to_string(),
            project_tags_input: String::new(),
            account_notes_editor: text_editor::Content::new(),
            account_notes_preview: true,
            account_notes_md_items: Vec::new(),

            label_name_input: String::new(),
            label_color_input: LABEL_COLORS[0].to_string(),

            bm_scope: BookmarkFilterScope::All,
            bm_search: String::new(),

            bm_sort_mode: BookmarkSortMode::Newest,
            bm_url_input: String::new(),
            bm_title_input: String::new(),
            bm_excerpt_input: String::new(),
            bm_tags_input: String::new(),
            bm_collection_input: String::new(),
            bm_type_input: BookmarkContentType::Link,
            bm_error: None,
            bm_attachments: Vec::new(),
            bm_form_token: String::new(),

            col_name_input: String::new(),
            col_color_input: COLLECTION_COLORS[0].to_string(),

            calendar_year: now.year(),
            calendar_month: now.month(),

            command_query: String::new(),
            pending_save: false,
            sync_status: None,
            sync_busy: true,
            drag_card_id: None,
            drag_hover_list: None,
            drag_active: false,
            drag_moved: false,
            hovered_card_id: None,
            drag_cursor: None,
            drag_press_pos: None,
            drag_press_seq: 0,
            drag_insert: None,
            drag_list_id: None,
            drag_list_moved: false,
            list_hover: None,
            drag_list_insert: None,
            drag_list_press_pos: None,
            last_drag_end: None,
            last_titlebar_press: None,
            window_state: storage::load_window_state(),
            trello_error: None,

            active_note_id: None,
            note_search: String::new(),
            note_title_input: String::new(),
            note_content_input: text_editor::Content::new(),
            note_preview: true,
            note_md_items: Vec::new(),
            note_checklist_text: String::new(),

            contact_query: String::new(),
            contact_inputs: ContactInputs {
                color: CONTACT_COLORS[0].to_string(),
                group: "other".to_string(),
                ..Default::default()
            },

            account_query: String::new(),
            account_inputs: AccountInputs::default(),
            account_type_inputs: AccountTypeInputs {
                color: ACCOUNT_TYPE_COLORS[0].to_string(),
                ..Default::default()
            },
            revealed_account: None,
            revealed_password: None,

            pending_uploads: Vec::new(),
            attachment_images: HashMap::new(),
            lightbox: None,
            attachments_dirty: true,

            search_dirty: false,
            search_running: false,
            save_debounce_armed: false,
            pending_turso_data: None,
            list_card_limits: HashMap::new(),

            search_engine: SharedSearchEngine::new(SearchEngine::new()),
        };
        storage::ensure_account_types(&mut app.data);
        storage::ensure_board_labels(&mut app.data);
        {
            let mut engine = SearchEngine::new();
            engine.reindex(&app.data);
            app.search_engine = SharedSearchEngine::new(engine);
        }

        (app, Task::perform(storage::load_from_turso(), Message::TursoLoaded))
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // Global subscription helper: see `markdown_edit_event` below.
        let resize_sub = iced::window::resize_events()
            .map(|(_id, size)| Message::WindowEvent(iced::window::Event::Resized(size)));

        let move_sub = iced::event::listen_with(|event, _status, _id| {
            match event {
                iced::Event::Window(iced::window::Event::Moved(point)) => {
                    Some(Message::WindowEvent(iced::window::Event::Moved(point)))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )) => Some(Message::GlobalMouseUp),
                _ => None,
            }
        });

        let key_sub = iced::keyboard::on_key_press(|key, modifiers| {
            Some(Message::KeyPress(key, modifiers))
        });

        // Periodic pull so changes made on other devices (edits, deletions)
        // show up without restarting the app.
        let sync_tick = iced::time::every(std::time::Duration::from_secs(30))
            .map(|_| Message::SyncTick);

        // Leave markdown edit mode on a click outside the field or on Escape.
        // Field bounds are recorded by the shared markdown editor widget.
        use crate::views::markdown_view as mv;
        let editing = [
            !self.card_desc_preview,
            !self.board_desc_preview,
            !self.project_desc_preview,
            !self.account_notes_preview,
            !self.note_preview,
        ];
        mv::set_editing(editing);
        let edit_sub = if editing.iter().any(|e| *e) {
            iced::event::listen_with(markdown_edit_event)
        } else {
            Subscription::none()
        };

        Subscription::batch([resize_sub, move_sub, key_sub, sync_tick, edit_sub])
    }

    pub fn title(&self) -> String {
        if let Some(board) = self.data.boards.iter().find(|b| b.id == self.active_board_id) {
            format!("Boardmark — {}", board.title)
        } else {
            "Boardmark".to_string()
        }
    }

    fn save(&mut self) {
        // Reindex chạy nền (xem tail của update) — đánh dấu dirty thay vì
        // rebuild tantivy index ngay trên UI thread sau mỗi mutation.
        self.search_dirty = true;
        self.pending_save = true;
    }

    fn flash_copied(&mut self) {
        self.sync_status = Some(SyncStatus {
            kind: SyncKind::Info,
            text: i18n::tr(self.lang(), "Copied to clipboard"),
        });
    }

    fn current_uid(&self) -> String {
        self.data
            .user
            .as_ref()
            .map(|u| u.uid.clone())
            .unwrap_or_else(|| "local_user".to_string())
    }

    fn current_user_name(&self) -> String {
        self.data
            .user
            .as_ref()
            .map(|u| u.display_name.clone())
            .unwrap_or_else(|| i18n::tr(self.lang(), "You"))
    }

    /// Thêm attachment vào đúng entity/form tương ứng với `target`.
    /// Trả về id attachment vừa thêm (nếu target khớp form/entity hiện tại).
    fn add_attachment_to_target(&mut self, target: &AttachmentTarget, att: Attachment) -> Option<String> {
        self.attachments_dirty = true;
        let att_id = att.id.clone();
        match target {
            AttachmentTarget::Card(id) => {
                if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == id) {
                    card.attachments.push(att);
                    card.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            AttachmentTarget::Note(id) => {
                if let Some(note) = self.data.notes.iter_mut().find(|n| &n.id == id) {
                    note.attachments.push(att);
                    note.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            AttachmentTarget::AccountForm(token) => {
                // Form tài khoản chỉ lưu khi bấm Save — attachments nằm trong inputs.
                // Bỏ qua nếu user đã đóng/mở form khác trong lúc upload.
                if self.account_inputs.form_token == *token {
                    self.account_inputs.attachments.push(att);
                }
            }
            AttachmentTarget::ContactForm(token) => {
                if self.contact_inputs.form_token == *token {
                    self.contact_inputs.attachments.push(att);
                }
            }
            AttachmentTarget::BookmarkForm(token) => {
                if self.bm_form_token == *token {
                    self.bm_attachments.push(att);
                }
            }
        }
        Some(att_id)
    }

    /// Xóa attachment khỏi entity/form tương ứng với `target`.
    fn remove_attachment_from_target(&mut self, target: &AttachmentTarget, att_id: &str) {
        self.attachments_dirty = true;
        match target {
            AttachmentTarget::Card(id) => {
                if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == id) {
                    card.attachments.retain(|a| a.id != att_id);
                    card.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            AttachmentTarget::Note(id) => {
                if let Some(note) = self.data.notes.iter_mut().find(|n| &n.id == id) {
                    note.attachments.retain(|a| a.id != att_id);
                    note.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            AttachmentTarget::AccountForm(token) => {
                if self.account_inputs.form_token == *token {
                    self.account_inputs
                        .attachments
                        .retain(|a| a.id != att_id);
                }
            }
            AttachmentTarget::ContactForm(token) => {
                if self.contact_inputs.form_token == *token {
                    self.contact_inputs
                        .attachments
                        .retain(|a| a.id != att_id);
                }
            }
            AttachmentTarget::BookmarkForm(token) => {
                if self.bm_form_token == *token {
                    self.bm_attachments.retain(|a| a.id != att_id);
                }
            }
        }
    }

    /// Đảm bảo mọi URL attachment đều có trong cache ảnh; tải những cái còn thiếu.
    /// Gọi ở cuối `update` để không bỏ sót attachment mới sync về.
    fn ensure_attachment_images_loaded(&mut self) -> Task<Message> {
        // Chỉ scan khi attachment thay đổi — trước đây hàm này duyệt toàn bộ
        // cards/notes/accounts/... sau MỌI message (kể cả mouse move).
        if !self.attachments_dirty {
            return Task::none();
        }
        self.attachments_dirty = false;
        // (cache_key, download_url): cache_key là attachment.url (dùng tra cứu view),
        // download_url là URL cần tải bytes. Với attachment kiểu Url (trang HTML),
        // ta tải og:image (nếu có) và lưu khóa cache dưới attachment.url để view tìm được.
        let mut items: Vec<(String, String)> = Vec::new();
        let push = |items: &mut Vec<(String, String)>, att: &Attachment| {
            if att.attachment_type == AttachmentType::Url {
                if let Some(og) = &att.og_cache {
                    if let Some(img) = &og.image {
                        if !img.is_empty() {
                            items.push((att.url.clone(), img.clone()));
                        }
                    }
                }
            } else {
                items.push((att.url.clone(), att.url.clone()));
            }
        };
        for card in &self.data.cards {
            for att in &card.attachments {
                push(&mut items, att);
            }
        }
        for note in &self.data.notes {
            for att in &note.attachments {
                push(&mut items, att);
            }
        }
        for account in &self.data.accounts {
            for att in &account.attachments {
                push(&mut items, att);
            }
        }
        for contact in &self.data.contacts {
            for att in &contact.attachments {
                push(&mut items, att);
            }
        }
        for bm in &self.data.bookmarks {
            for att in &bm.attachments {
                push(&mut items, att);
            }
        }
        for att in &self.account_inputs.attachments {
            push(&mut items, att);
        }
        for att in &self.contact_inputs.attachments {
            push(&mut items, att);
        }
        for att in &self.bm_attachments {
            push(&mut items, att);
        }
        // Ảnh nền board lưu dưới dạng URL (upload từ web/desktop) cần tải qua cache ảnh.
        for board in &self.data.boards {
            let v = &board.background_value;
            if board.background_type == BackgroundType::Image
                && (v.starts_with("http://") || v.starts_with("https://"))
            {
                items.push((v.clone(), v.clone()));
            }
        }
        // Dedup theo cache_key.
        items.sort();
        items.dedup();

        let mut tasks = Vec::new();
        for (cache_key, download_url) in items {
            if self.attachment_images.contains_key(&cache_key) {
                continue;
            }
            self.attachment_images
                .insert(cache_key.clone(), AttachmentImageState::Loading);
            let u = download_url.clone();
            let key = cache_key.clone();
            tasks.push(Task::perform(
                crate::attachments::download_image(u),
                move |res| Message::AttachmentImageLoaded(key.clone(), res),
            ));
        }
        Task::batch(tasks)
    }

    pub fn lang(&self) -> Lang {
        Lang::from_code(&self.data.language)
    }

    /// Vị trí board đang mở trong `data.boards`: ưu tiên `active_board_id`,
    /// fallback về board đầu tiên. Đọc lẫn ghi nhãn (label) đều đi qua index
    /// này để hai đường không bao giờ lệch nhau.
    fn active_board_index(&self) -> Option<usize> {
        Some(
            self.data
                .boards
                .iter()
                .position(|b| b.id == self.active_board_id)
                .unwrap_or(0),
        )
    }

    fn active_board_mut(&mut self) -> Option<&mut Board> {
        self.active_board_index()
            .and_then(|i| self.data.boards.get_mut(i))
    }

    /// Nhãn (label) của board đang mở — App dùng đúng 1 board duy nhất.
    pub fn board_labels(&self) -> &[BoardLabel] {
        self.active_board_index()
            .and_then(|i| self.data.boards.get(i))
            .map(|b| b.labels.as_slice())
            .unwrap_or(&[])
    }

    /// Tra thẻ theo id: ưu tiên thẻ custom của board, fallback về
    /// BOARD_LABELS cho dữ liệu cũ chưa migrate. Trả về (tên, màu hex).
    pub fn resolve_label(&self, id: &str) -> Option<(String, String)> {
        if let Some(l) = self.board_labels().iter().find(|l| l.id == id) {
            return Some((l.name.clone(), l.color.clone()));
        }
        crate::models::kanban::find_label(id)
            .map(|d| (d.name.to_string(), d.color.to_string()))
    }

    /// Màu kế tiếp trong bảng màu thẻ — dùng khi mở form thêm thẻ mới.
    fn next_label_color(&self) -> String {
        LABEL_COLORS[self.board_labels().len() % LABEL_COLORS.len()].to_string()
    }

    fn open_card_detail(&mut self, card_id: &str) {
        if let Some(card) = self.data.cards.iter().find(|c| c.id == card_id) {
            self.card_title_input = card.title.clone();
            self.card_desc_editor = text_editor::Content::with_text(&card.description);
            self.card_desc_preview = true;
            self.card_desc_md_items =
                crate::views::markdown_view::parse_items(&card.description);
            self.card_due_input = card.due_date.clone();
            self.card_assignee_input = card.assignee_name.clone();
            self.new_checklist_text.clear();
            self.new_comment_text.clear();
            self.card_dd_open = None;
            self.card_dd_query.clear();
            self.active_modal = ActiveModal::CardDetail(card_id.to_string());
        }
    }

    /// Commits the pending drag & drop: moves `card_id` into the column the
    /// cursor is over (`drag_hover_list`), inserting at the position tracked
    /// by the drop zones (`drag_insert`). Callers must clear `drag_active`
    /// first so the trailing `save()` reindexes the search engine.
    fn commit_drag_drop(&mut self, card_id: &str) {
        eprintln!("[dnd] commit {card_id} insert={:?} hover={:?}", self.drag_insert, self.drag_hover_list);
        let insert = self.drag_insert.take();
        // The drop target is the list of the card under the cursor (tracked
        // by the drop zones); fall back to the highlighted column for
        // empty-space drops, which appends at the end.
        let (list_id, before) = match &insert {
            Some((cid, top)) => {
                let Some(zone_card) =
                    self.data.cards.iter().find(|c| c.id == *cid)
                else {
                    return;
                };
                let list_id = zone_card.list_id.clone();
                let before = if *top {
                    Some(cid.clone())
                } else {
                    self.next_card_id(cid, card_id, &list_id)
                };
                (list_id, before)
            }
            None => {
                let Some(list_id) = self.drag_hover_list.clone() else {
                    return;
                };
                (list_id, None)
            }
        };
        self.reorder_card_in_list(card_id, &list_id, before.as_deref());
    }

    /// Returns the id of the card right after `zone_card_id` within `list_id`,
    /// excluding the dragged card itself.
    fn next_card_id(
        &self,
        zone_card_id: &str,
        dragged_id: &str,
        list_id: &str,
    ) -> Option<String> {
        let mut cards: Vec<&BoardCard> = self
            .data
            .cards
            .iter()
            .filter(|c| c.list_id == list_id && c.id != dragged_id)
            .collect();
        cards.sort_by_key(|c| c.position);
        let idx = cards.iter().position(|c| c.id == zone_card_id)?;
        cards.get(idx + 1).map(|c| c.id.clone())
    }

    fn reorder_card_in_list(
        &mut self,
        card_id: &str,
        list_id: &str,
        before_id: Option<&str>,
    ) {
        let mut ids: Vec<String> = {
            let mut cards: Vec<&BoardCard> = self
                .data
                .cards
                .iter()
                .filter(|c| c.list_id == list_id && c.id != card_id)
                .collect();
            cards.sort_by_key(|c| c.position);
            cards.into_iter().map(|c| c.id.clone()).collect()
        };
        let insert_idx = match before_id {
            Some(b) => ids.iter().position(|id| id == b).unwrap_or(ids.len()),
            None => ids.len(),
        };
        ids.insert(insert_idx, card_id.to_string());

        if let Some(card) = self.data.cards.iter_mut().find(|c| c.id == card_id) {
            card.list_id = list_id.to_string();
            card.updated_at = Utc::now().timestamp();
        }
        for (i, id) in ids.iter().enumerate() {
            if let Some(c) = self.data.cards.iter_mut().find(|c| c.id == *id) {
                c.position = (i as i64 + 1) * 1000;
            }
        }
        self.save();
    }

    fn ordered_list_ids(&self) -> Vec<String> {
        let mut lists: Vec<_> = self
            .data
            .lists
            .iter()
            .filter(|l| l.board_id == self.active_board_id && !l.archived)
            .collect();
        lists.sort_by_key(|l| l.position);
        lists.into_iter().map(|l| l.id.clone()).collect()
    }

    fn reorder_list(&mut self, list_id: &str, insert_idx: usize) {
        log_drag(&format!(
            "reorder_list start id={} insert={} before={:?}",
            list_id,
            insert_idx,
            self.ordered_list_ids()
        ));
        let mut ordered = self.ordered_list_ids();
        let Some(pos) = ordered.iter().position(|id| id == list_id) else {
            return;
        };
        ordered.remove(pos);
        let insert_idx = insert_idx.min(ordered.len());
        ordered.insert(insert_idx, list_id.to_string());

        let now = Utc::now().timestamp();
        for (i, id) in ordered.iter().enumerate() {
            if let Some(list) = self.data.lists.iter_mut().find(|l| &l.id == id) {
                list.position = (i as i64 + 1) * 1000;
                list.updated_at = now;
            }
        }
        log_drag(&format!(
            "reorder_list after id={} ordered={:?}",
            list_id, ordered
        ));
        self.save();
    }

    fn commit_list_drag(&mut self) {
        log_drag(&format!(
            "commit_list_drag dragged={:?} moved={} insert={:?} list_hover={:?}",
            self.drag_list_id, self.drag_list_moved, self.drag_list_insert, self.list_hover
        ));
        let Some(dragged_id) = self.drag_list_id.take() else {
            return;
        };
        let insert = self.drag_list_insert.take();
        self.list_hover = None;
        if self.drag_list_moved {
            if let Some(insert) = insert {
                self.reorder_list(&dragged_id, insert);
            }
        }
        self.drag_list_moved = false;
        self.drag_list_press_pos = None;
    }

    fn main_board_id(&self) -> String {
        self.data
            .boards
            .first()
            .map(|b| b.id.clone())
            .unwrap_or_default()
    }

    /// Merge imported Trello data into the single main board.
    fn absorb_trello_import(
        &mut self,
        mut imported: crate::trello_import::ImportedTrelloData,
    ) {
        let board_id = self.main_board_id();
        for l in &mut imported.lists {
            l.board_id = board_id.clone();
        }
        for c in &mut imported.cards {
            c.board_id = board_id.clone();
        }
        for i in &mut imported.checklists {
            i.board_id = board_id.clone();
        }
        self.data.lists.extend(imported.lists);
        self.data.cards.extend(imported.cards);
        self.data.checklists.extend(imported.checklists);
        self.active_section = WorkspaceSection::Kanban;
        self.save();
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::AuthNameChanged(v) => self.auth_name_input = v,
            Message::AuthEmailChanged(v) => self.auth_email_input = v,
            Message::SignInLocal => {
                let name = if self.auth_name_input.trim().is_empty() {
                    "Puleeno".to_string()
                } else {
                    self.auth_name_input.trim().to_string()
                };
                let email = if self.auth_email_input.trim().is_empty() {
                    "local@boardmark.app".to_string()
                } else {
                    self.auth_email_input.trim().to_string()
                };
                self.data.user = Some(UserProfile {
                    uid: "local_user".to_string(),
                    display_name: name,
                    email,
                });
                self.save();
            }
            Message::SignOut => {
                self.data.user = None;
                self.save();
            }
            Message::ToggleTheme => {
                self.data.dark_mode = !self.data.dark_mode;
                self.save();
            }
            Message::SetLanguage(code) => {
                let lang = Lang::from_code(&code);
                if lang.code() != self.lang().code() {
                    self.data.language = lang.code().to_string();
                    self.save();
                }
            }

            // Window chrome
            Message::TitlebarDrag => {
                let now = std::time::Instant::now();
                let is_double = self
                    .last_titlebar_press
                    .map(|t| now.duration_since(t).as_millis() < 400)
                    .unwrap_or(false);
                self.last_titlebar_press = Some(now);
                if is_double {
                    #[cfg(target_os = "macos")]
                    crate::window_chrome::zoom_window();
                    #[cfg(target_os = "windows")]
                    crate::window_chrome::zoom_window();
                    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                    {
                        return iced::window::get_latest()
                            .then(|id| {
                                if let Some(id) = id {
                                    iced::window::maximize(id, true)
                                } else {
                                    Task::none()
                                }
                            });
                    }
                } else {
                    #[cfg(target_os = "macos")]
                    crate::window_chrome::drag_window();
                    #[cfg(target_os = "windows")]
                    crate::window_chrome::drag_window();
                    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                    {
                        return iced::window::get_latest()
                            .then(|id| {
                                if let Some(id) = id {
                                    iced::window::drag(id)
                                } else {
                                    Task::none()
                                }
                            });
                    }
                }
            }

            Message::CloseWindow => {
                #[cfg(target_os = "windows")]
                crate::window_chrome::close_window();
                #[cfg(not(target_os = "windows"))]
                {
                    return iced::window::get_latest()
                        .then(|id| {
                            if let Some(id) = id {
                                iced::window::close(id)
                            } else {
                                Task::none()
                            }
                        });
                }
            }

            Message::MinimizeWindow => {
                #[cfg(target_os = "windows")]
                crate::window_chrome::minimize_window();
                #[cfg(not(target_os = "windows"))]
                {
                    return iced::window::get_latest()
                        .then(|id| {
                            if let Some(id) = id {
                                iced::window::minimize(id, true)
                            } else {
                                Task::none()
                            }
                        });
                }
            }

            Message::MaximizeWindow => {
                #[cfg(target_os = "windows")]
                crate::window_chrome::zoom_window();
                #[cfg(not(target_os = "windows"))]
                {
                    return iced::window::get_latest()
                        .then(|id| {
                            if let Some(id) = id {
                                iced::window::toggle_maximize(id)
                            } else {
                                Task::none()
                            }
                        });
                }
            }

            Message::SwitchSection(sec) => {
                self.active_section = sec;
            }
            Message::SwitchViewMode(mode) => {
                self.view_mode = mode;
            }
            Message::ToggleShowArchived => {
                self.show_archived = !self.show_archived;
            }
            Message::OpenModal(modal) => {
                match &modal {
                    ActiveModal::BoardSettings => {
                        if let Some(b) = self.data.boards.first() {
                            self.board_title_input = b.title.clone();
                            self.board_desc_editor = text_editor::Content::with_text(&b.description);
                            self.board_desc_preview = true;
                            self.board_desc_md_items =
                                crate::views::markdown_view::parse_items(&b.description);
                            self.board_bg_type = b.background_type;
                            self.board_bg_value = b.background_value.clone();
                        }
                    }
                    ActiveModal::BookmarkForm(Some(id)) => {
                        if let Some(bm) = self.data.bookmarks.iter().find(|b| &b.id == id) {
                            self.bm_url_input = bm.url.clone();
                            self.bm_title_input = bm.title.clone();
                            self.bm_excerpt_input = bm.excerpt.clone();
                            self.bm_tags_input = bm.tags.join(", ");
                            self.bm_collection_input = bm.collection_id.clone();
                            self.bm_type_input = bm.content_type;
                            self.bm_attachments = bm.attachments.clone();
                            self.bm_form_token = id.clone();
                            self.bm_error = None;
                        }
                    }
                    ActiveModal::BookmarkForm(None) => {
                        self.bm_url_input.clear();
                        self.bm_title_input.clear();
                        self.bm_excerpt_input.clear();
                        self.bm_tags_input.clear();
                        self.bm_collection_input = match &self.bm_scope {
                            BookmarkFilterScope::Collection(cid) => cid.clone(),
                            _ => String::new(),
                        };
                        self.bm_type_input = BookmarkContentType::Link;
                        self.bm_attachments.clear();
                        self.bm_form_token = Uuid::new_v4().to_string();
                        self.bm_error = None;
                    }
                    ActiveModal::CollectionForm(Some(id)) => {
                        if let Some(c) = self.data.collections.iter().find(|c| &c.id == id) {
                            self.col_name_input = c.name.clone();
                            self.col_color_input = c.color.clone();
                        }
                    }
                    ActiveModal::CollectionForm(None) => {
                        self.col_name_input.clear();
                        self.col_color_input = COLLECTION_COLORS[0].to_string();
                    }
                    ActiveModal::ProjectForm(Some(id)) => {
                        if let Some(p) = self.data.projects.iter().find(|p| &p.id == id) {
                            self.project_name_input = p.name.clone();
                            self.project_desc_editor = text_editor::Content::with_text(&p.description);
                            self.project_desc_preview = true;
                            self.project_desc_md_items =
                                crate::views::markdown_view::parse_items(&p.description);
                            self.project_color_input = p.color.clone();
                            self.project_tags_input = p.tags.join(", ");
                        }
                    }
                    ActiveModal::ProjectForm(None) => {
                        self.project_name_input.clear();
                        self.project_desc_editor = text_editor::Content::new();
                        self.project_desc_md_items = Vec::new();
                        self.project_desc_preview = true;
                        self.project_color_input = PROJECT_COLORS[0].to_string();
                        self.project_tags_input.clear();
                    }
                    ActiveModal::ListForm(id) => {
                        if let Some(l) = self.data.lists.iter().find(|l| &l.id == id) {
                            self.list_title_input = l.title.clone();
                            self.list_wip_input = if l.wip_limit > 0 {
                                l.wip_limit.to_string()
                            } else {
                                String::new()
                            };
                        }
                    }
                    ActiveModal::ContactForm(Some(id)) => {
                        if let Some(c) = self.data.contacts.iter().find(|c| &c.id == id) {
                            self.contact_inputs = ContactInputs {
                                name: c.name.clone(),
                                nickname: c.nickname.clone(),
                                company: c.company.clone(),
                                address: c.address.clone(),
                                phone: c.phone.clone(),
                                facebook: c.facebook.clone(),
                                telegram: c.telegram.clone(),
                                zalo: c.zalo.clone(),
                                whatsapp: c.whatsapp.clone(),
                                instagram: c.instagram.clone(),
                                twitter: c.twitter.clone(),
                                color: c.color.clone(),
                                group: c.group.clone(),
                                favorite: c.favorite,
                                attachments: c.attachments.clone(),
                                form_token: id.clone(),
                            };
                        }
                    }
                    ActiveModal::ContactForm(None) => {
                        self.contact_inputs = ContactInputs {
                            color: CONTACT_COLORS[0].to_string(),
                            group: "other".to_string(),
                            form_token: Uuid::new_v4().to_string(),
                            ..Default::default()
                        };
                    }
                    ActiveModal::AccountForm(Some(id)) => {
                        if let Some(a) = self.data.accounts.iter().find(|a| &a.id == id) {
                            self.account_inputs = account_inputs_from(a);
                            self.account_inputs.form_token = id.clone();
                            self.account_notes_editor = text_editor::Content::with_text(&a.notes);
                            self.account_notes_preview = true;
                            self.account_notes_md_items =
                                crate::views::markdown_view::parse_items(&a.notes);
                        }
                    }
                    ActiveModal::AccountForm(None) => {
                        self.account_inputs = AccountInputs {
                            type_id: self
                                .data
                                .account_types
                                .first()
                                .map(|t| t.id.clone())
                                .unwrap_or_default(),
                            form_token: Uuid::new_v4().to_string(),
                            ..Default::default()
                        };
                        self.account_notes_editor = text_editor::Content::new();
                        self.account_notes_preview = true;
                        self.account_notes_md_items = Vec::new();
                    }
                    ActiveModal::AccountTypeForm(Some(id)) => {
                        if let Some(t) = self.data.account_types.iter().find(|t| &t.id == id) {
                            self.account_type_inputs = AccountTypeInputs {
                                name: t.name.clone(),
                                color: t.color.clone(),
                            };
                        }
                    }
                    ActiveModal::AccountTypeForm(None) => {
                        self.account_type_inputs = AccountTypeInputs {
                            color: ACCOUNT_TYPE_COLORS
                                [self.data.account_types.len() % ACCOUNT_TYPE_COLORS.len()]
                                .to_string(),
                            ..Default::default()
                        };
                    }
                    ActiveModal::LabelManager => {
                        self.label_name_input.clear();
                        self.label_color_input = self.next_label_color();
                    }
                    ActiveModal::LabelForm(id) => {
                        let found = self
                            .board_labels()
                            .iter()
                            .find(|l| &l.id == id)
                            .map(|l| (l.name.clone(), l.color.clone()));
                        if let Some((name, color)) = found {
                            self.label_name_input = name;
                            self.label_color_input = color;
                        }
                    }
                    ActiveModal::CommandPalette => {
                        self.command_query.clear();
                    }
                    _ => {}
                }
                self.active_modal = modal;
                self.restore_board_scroll = true;
            }
            Message::CloseModal => {
                self.active_modal = ActiveModal::None;
                self.restore_board_scroll = true;
            }
            Message::BoardScrollChanged(offset) => {
                self.board_scroll_offset = offset;
            }
            Message::FilterQueryChanged(q) => self.filters.query = q,

            // Lists
            Message::StartAddList => {
                self.adding_list = true;
                self.new_list_title.clear();
            }
            Message::CancelAddList => {
                self.adding_list = false;
                self.new_list_title.clear();
            }
            Message::NewListTitleChanged(v) => self.new_list_title = v,
            Message::SubmitAddList => {
                let title = self.new_list_title.trim().to_string();
                if !title.is_empty() && !self.active_board_id.is_empty() {
                    let now = Utc::now().timestamp();
                    let max_pos = self
                        .data
                        .lists
                        .iter()
                        .filter(|l| l.board_id == self.active_board_id)
                        .map(|l| l.position)
                        .max()
                        .unwrap_or(0);
                    self.data.lists.push(BoardList {
                        id: Uuid::new_v4().to_string(),
                        board_id: self.active_board_id.clone(),
                        owner_id: self.current_uid(),
                        title,
                        position: max_pos + 1000,
                        wip_limit: 0,
                        archived: false,
                        created_at: now,
                        updated_at: now,
                    });
                    self.adding_list = false;
                    self.new_list_title.clear();
                    self.save();
                }
            }
            Message::DeleteList(list_id) => {
                self.data.lists.retain(|l| l.id != list_id);
                self.data.cards.retain(|c| c.list_id != list_id);
                if matches!(self.active_modal, ActiveModal::ListForm(ref id) if *id == list_id) {
                    self.active_modal = ActiveModal::None;
                }
                self.save();
            }
            Message::ListTitleChanged(v) => self.list_title_input = v,
            Message::ListWipChanged(v) => self.list_wip_input = v,
            Message::SaveList => {
                if let ActiveModal::ListForm(ref id) = self.active_modal {
                    let title = self.list_title_input.trim().to_string();
                    if !title.is_empty() {
                        let wip = self
                            .list_wip_input
                            .trim()
                            .parse::<i64>()
                            .unwrap_or(0)
                            .max(0);
                        if let Some(l) = self.data.lists.iter_mut().find(|l| &l.id == id) {
                            l.title = title;
                            l.wip_limit = wip;
                            l.updated_at = Utc::now().timestamp();
                        }
                        self.active_modal = ActiveModal::None;
                        self.save();
                    }
                }
            }
            Message::ArchiveList(list_id) => {
                if let Some(l) = self.data.lists.iter_mut().find(|l| l.id == list_id) {
                    l.archived = !l.archived;
                    l.updated_at = Utc::now().timestamp();
                }
                if matches!(self.active_modal, ActiveModal::ListForm(ref id) if *id == list_id) {
                    self.active_modal = ActiveModal::None;
                }
                self.save();
            }

            // Cards
            Message::StartAddCard(list_id) => {
                self.adding_card_list_id = Some(list_id);
                self.new_card_title.clear();
            }
            Message::CancelAddCard => {
                self.adding_card_list_id = None;
                self.new_card_title.clear();
            }
            Message::NewCardTitleChanged(v) => self.new_card_title = v,
            Message::SubmitAddCard(list_id) => {
                let title = self.new_card_title.trim().to_string();
                if !title.is_empty() {
                    let now = Utc::now().timestamp();
                    let max_pos = self
                        .data
                        .cards
                        .iter()
                        .filter(|c| c.list_id == list_id)
                        .map(|c| c.position)
                        .max()
                        .unwrap_or(0);
                    let default_proj = self
                        .data
                        .projects
                        .iter()
                        .find(|p| p.is_default)
                        .or_else(|| self.data.projects.first())
                        .map(|p| p.id.clone())
                        .unwrap_or_default();
                    self.data.cards.push(BoardCard {
                        id: Uuid::new_v4().to_string(),
                        board_id: self.active_board_id.clone(),
                        list_id,
                        project_id: default_proj,
                        owner_id: self.current_uid(),
                        title,
                        description: String::new(),
                        position: max_pos + 1000,
                        priority: CardPriority::Medium,
                        label_ids: vec![],
                        attached_bookmark_ids: vec![],
                        due_date: String::new(),
                        is_completed: false,
                        assignee_name: self.current_user_name(),
                        checklist_total: 0,
                        checklist_done: 0,
                        comment_count: 0,
                        attachments: vec![],
                        archived: false,
                        created_at: now,
                        updated_at: now,
                    });
                    self.adding_card_list_id = None;
                    self.new_card_title.clear();
                    self.save();
                }
            }
            Message::OpenCardDetail(card_id) => {
                // Ignore the click that ends a drag & drop gesture.
                if self
                    .last_drag_end
                    .map(|t| t.elapsed().as_millis() < 400)
                    .unwrap_or(false)
                {
                    return Task::none();
                }
                self.open_card_detail(&card_id);
            }
            Message::ToggleCardCompleted(card_id) => {
                if let Some(card) = self.data.cards.iter_mut().find(|c| c.id == card_id) {
                    card.is_completed = !card.is_completed;
                    card.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            Message::MoveCardToList(card_id, target_list_id) => {
                let max_pos = self
                    .data
                    .cards
                    .iter()
                    .filter(|c| c.list_id == target_list_id)
                    .map(|c| c.position)
                    .max()
                    .unwrap_or(0);
                if let Some(card) = self.data.cards.iter_mut().find(|c| c.id == card_id) {
                    card.list_id = target_list_id;
                    card.position = max_pos + 1000;
                    card.updated_at = Utc::now().timestamp();
                    self.save();
                }
                if matches!(self.active_modal, ActiveModal::MoveCard(ref id) if *id == card_id) {
                    self.active_modal = ActiveModal::None;
                }
            }
            Message::DeleteCard(card_id) => {
                self.data.cards.retain(|c| c.id != card_id);
                self.data.checklists.retain(|i| i.card_id != card_id);
                self.data.comments.retain(|c| c.card_id != card_id);
                if matches!(
                    self.active_modal,
                    ActiveModal::CardDetail(_) | ActiveModal::CardMenu(_)
                ) {
                    self.active_modal = ActiveModal::None;
                }
                self.save();
            }
            Message::ArchiveCard(card_id) => {
                if let Some(card) = self.data.cards.iter_mut().find(|c| c.id == card_id) {
                    card.archived = !card.archived;
                    card.updated_at = Utc::now().timestamp();
                }
                if matches!(
                    self.active_modal,
                    ActiveModal::CardDetail(_) | ActiveModal::CardMenu(_)
                ) {
                    self.active_modal = ActiveModal::None;
                }
                self.save();
            }

            // Card Detail Modal
            Message::CardTitleChanged(v) => self.card_title_input = v,
            Message::MarkdownExitEdit(field_id) => {
                use crate::views::markdown_view as mv;
                let exit = match field_id {
                    mv::FIELD_CARD_DESC => Message::SetCardDescPreview(true),
                    mv::FIELD_BOARD_DESC => Message::SetBoardDescPreview(true),
                    mv::FIELD_PROJECT_DESC => Message::SetProjectDescPreview(true),
                    mv::FIELD_ACCOUNT_NOTES => Message::SetAccountNotesPreview(true),
                    mv::FIELD_NOTE => Message::SetNotePreview(true),
                    _ => return Task::none(),
                };
                return self.update(exit);
            }
            Message::CardDescAction(action) => {
                self.card_desc_editor.perform(action);
                if self.card_desc_preview {
                    let text = self.card_desc_editor.text();
                    self.card_desc_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::SetCardDescPreview(preview) => {
                self.card_desc_preview = preview;
                if preview {
                    let text = self.card_desc_editor.text();
                    self.card_desc_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::CardDueChanged(v) => self.card_due_input = v,
            Message::CardAssigneeChanged(v) => self.card_assignee_input = v,
            Message::CardPriorityChanged(p) => {
                if let ActiveModal::CardDetail(ref card_id) = self.active_modal {
                    if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == card_id) {
                        card.priority = p;
                        card.updated_at = Utc::now().timestamp();
                        self.save();
                    }
                }
                self.card_dd_open = None;
                self.card_dd_query.clear();
            }
            Message::CardProjectChanged(pid) => {
                if let ActiveModal::CardDetail(ref card_id) = self.active_modal {
                    if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == card_id) {
                        card.project_id = pid;
                        card.updated_at = Utc::now().timestamp();
                        self.save();
                    }
                }
                self.card_dd_open = None;
                self.card_dd_query.clear();
            }
            Message::ToggleCardDropdown(which) => {
                if self.card_dd_open == Some(which) {
                    self.card_dd_open = None;
                } else {
                    self.card_dd_open = Some(which);
                }
                self.card_dd_query.clear();
            }
            Message::CardDropdownQueryChanged(q) => self.card_dd_query = q,
            Message::ToggleCardLabel(label_id) => {
                if let ActiveModal::CardDetail(ref card_id) = self.active_modal {
                    if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == card_id) {
                        let mut changed = false;
                        if let Some(pos) = card.label_ids.iter().position(|l| l == &label_id) {
                            card.label_ids.remove(pos);
                            changed = true;
                        } else if card.label_ids.len() < LABEL_COLORS.len() {
                            // Giới hạn số nhãn mỗi card theo kích thước bảng màu
                            // để hàng chip không dài vô hạn trên card board.
                            card.label_ids.push(label_id);
                            changed = true;
                        }
                        if changed {
                            card.updated_at = Utc::now().timestamp();
                            self.save();
                        }
                    }
                }
            }
            Message::SaveCardDetails => {
                if let ActiveModal::CardDetail(ref card_id) = self.active_modal {
                    if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == card_id) {
                        let title = self.card_title_input.trim();
                        if !title.is_empty() {
                            card.title = title.to_string();
                        }
                        card.description = self.card_desc_editor.text();
                        card.due_date = self.card_due_input.trim().to_string();
                        card.assignee_name = self.card_assignee_input.trim().to_string();
                        card.updated_at = Utc::now().timestamp();
                        self.save();
                    }
                }
                self.active_modal = ActiveModal::None;
            }
            Message::NewChecklistTextChanged(v) => self.new_checklist_text = v,
            Message::AddChecklistItem => {
                if let ActiveModal::CardDetail(ref card_id) = self.active_modal {
                    let text = self.new_checklist_text.trim().to_string();
                    if !text.is_empty() {
                        let now = Utc::now().timestamp();
                        let max_pos = self
                            .data
                            .checklists
                            .iter()
                            .filter(|i| &i.card_id == card_id)
                            .map(|i| i.position)
                            .max()
                            .unwrap_or(0);
                        self.data.checklists.push(ChecklistItem {
                            id: Uuid::new_v4().to_string(),
                            board_id: self.active_board_id.clone(),
                            card_id: card_id.clone(),
                            owner_id: self.current_uid(),
                            text,
                            done: false,
                            position: max_pos + 1000,
                            created_at: now,
                            updated_at: now,
                        });
                        if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == card_id) {
                            card.checklist_total += 1;
                        }
                        self.new_checklist_text.clear();
                        self.save();
                    }
                }
            }
            Message::ToggleChecklistItem(item_id) => {
                let mut target_card_id = None;
                if let Some(item) = self.data.checklists.iter_mut().find(|i| i.id == item_id) {
                    item.done = !item.done;
                    target_card_id = Some(item.card_id.clone());
                }
                if let Some(cid) = target_card_id {
                    let total = self.data.checklists.iter().filter(|i| i.card_id == cid).count();
                    let done = self
                        .data
                        .checklists
                        .iter()
                        .filter(|i| i.card_id == cid && i.done)
                        .count();
                    if let Some(card) = self.data.cards.iter_mut().find(|c| c.id == cid) {
                        card.checklist_total = total;
                        card.checklist_done = done;
                    }
                    self.save();
                }
            }
            Message::DeleteChecklistItem(item_id) => {
                let cid = self
                    .data
                    .checklists
                    .iter()
                    .find(|i| i.id == item_id)
                    .map(|i| i.card_id.clone());
                self.data.checklists.retain(|i| i.id != item_id);
                if let Some(cid) = cid {
                    let total = self.data.checklists.iter().filter(|i| i.card_id == cid).count();
                    let done = self
                        .data
                        .checklists
                        .iter()
                        .filter(|i| i.card_id == cid && i.done)
                        .count();
                    if let Some(card) = self.data.cards.iter_mut().find(|c| c.id == cid) {
                        card.checklist_total = total;
                        card.checklist_done = done;
                    }
                    self.save();
                }
            }
            Message::NewCommentTextChanged(v) => self.new_comment_text = v,
            Message::AddComment => {
                if let ActiveModal::CardDetail(ref card_id) = self.active_modal {
                    let text = self.new_comment_text.trim().to_string();
                    if !text.is_empty() {
                        let now = Utc::now().timestamp();
                        self.data.comments.push(CardComment {
                            id: Uuid::new_v4().to_string(),
                            board_id: self.active_board_id.clone(),
                            card_id: card_id.clone(),
                            owner_id: self.current_uid(),
                            author_name: self.current_user_name(),
                            text,
                            created_at: now,
                            updated_at: now,
                        });
                        if let Some(card) = self.data.cards.iter_mut().find(|c| &c.id == card_id) {
                            card.comment_count += 1;
                        }
                        self.new_comment_text.clear();
                        self.save();
                    }
                }
            }

            // Board Modal
            Message::BoardTitleChanged(v) => self.board_title_input = v,
            Message::BoardDescAction(action) => {
                self.board_desc_editor.perform(action);
                if self.board_desc_preview {
                    let text = self.board_desc_editor.text();
                    self.board_desc_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::SetBoardDescPreview(preview) => {
                self.board_desc_preview = preview;
                if preview {
                    let text = self.board_desc_editor.text();
                    self.board_desc_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::BoardBgSelected(t, v) => {
                self.board_bg_type = t;
                self.board_bg_value = v;
                self.attachments_dirty = true;
            }
            Message::PickBoardBackground => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Image", &["png", "jpg", "jpeg", "webp", "gif"])
                            .pick_file()
                            .await
                            .map(|f| f.path().to_string_lossy().to_string())
                    },
                    Message::BoardBackgroundFilePicked,
                );
            }
            Message::BoardBackgroundFilePicked(Some(path)) => {
                self.board_bg_type = BackgroundType::Image;
                self.board_bg_value = path;
                self.attachments_dirty = true;
            }
            Message::BoardBackgroundFilePicked(None) => {}
            Message::SaveBoard => {
                let title = self.board_title_input.trim().to_string();
                if !title.is_empty() {
                    let now = Utc::now().timestamp();
                    if let Some(b) = self.data.boards.first_mut() {
                        b.title = title;
                        b.description = self.board_desc_editor.text();
                        b.background_type = self.board_bg_type;
                        b.background_value = self.board_bg_value.clone();
                        b.updated_at = now;
                    }
                    self.active_modal = ActiveModal::None;
                    self.save();
                }
            }

            // Label Manager (nhãn của board)
            Message::OpenLabelManager => {
                return self.update(Message::OpenModal(ActiveModal::LabelManager));
            }
            Message::NewLabelNameChanged(v) => self.label_name_input = v,
            Message::NewLabelColorChanged(v) => self.label_color_input = v,
            Message::AddLabel => {
                let name = self.label_name_input.trim().to_string();
                if !name.is_empty() {
                    let label = BoardLabel {
                        id: Uuid::new_v4().to_string(),
                        name,
                        color: self.label_color_input.clone(),
                    };
                    if let Some(b) = self.active_board_mut() {
                        b.labels.push(label);
                        b.updated_at = Utc::now().timestamp();
                    }
                    self.label_name_input.clear();
                    self.label_color_input = self.next_label_color();
                    self.save();
                }
            }
            Message::EditLabel(id) => {
                return self.update(Message::OpenModal(ActiveModal::LabelForm(id)));
            }
            Message::SaveLabel => {
                let name = self.label_name_input.trim().to_string();
                let color = self.label_color_input.clone();
                if !name.is_empty() {
                    if let ActiveModal::LabelForm(id) = &self.active_modal {
                        let id = id.clone();
                        if let Some(b) = self.active_board_mut() {
                            if let Some(l) = b.labels.iter_mut().find(|l| l.id == id) {
                                l.name = name;
                                l.color = color;
                            }
                            b.updated_at = Utc::now().timestamp();
                        }
                    }
                    self.active_modal = ActiveModal::LabelManager;
                    self.save();
                }
            }
            Message::DeleteLabel(id) => {
                if let Some(b) = self.active_board_mut() {
                    b.labels.retain(|l| l.id != id);
                    b.updated_at = Utc::now().timestamp();
                }
                for card in &mut self.data.cards {
                    if let Some(pos) = card.label_ids.iter().position(|l| l == &id) {
                        card.label_ids.remove(pos);
                        card.updated_at = Utc::now().timestamp();
                    }
                }
                if matches!(self.active_modal, ActiveModal::LabelForm(ref lid) if *lid == id) {
                    self.active_modal = ActiveModal::LabelManager;
                }
                self.save();
            }

            // Project Modal
            Message::ProjectNameChanged(v) => self.project_name_input = v,
            Message::ProjectDescAction(action) => {
                self.project_desc_editor.perform(action);
                if self.project_desc_preview {
                    let text = self.project_desc_editor.text();
                    self.project_desc_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::SetProjectDescPreview(preview) => {
                self.project_desc_preview = preview;
                if preview {
                    let text = self.project_desc_editor.text();
                    self.project_desc_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::AccountNotesAction(action) => {
                self.account_notes_editor.perform(action);
                if self.account_notes_preview {
                    let text = self.account_notes_editor.text();
                    self.account_notes_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::SetAccountNotesPreview(preview) => {
                self.account_notes_preview = preview;
                if preview {
                    let text = self.account_notes_editor.text();
                    self.account_notes_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::SetNoteFormat(kind) => {
                let new_text =
                    crate::views::markdown_view::apply_format(&self.note_content_input, kind);
                self.note_content_input = text_editor::Content::with_text(&new_text);
                if self.note_preview {
                    self.note_md_items = crate::views::markdown_view::parse_items(&new_text);
                }
                if let Some(id) = &self.active_note_id {
                    if let Some(note) = self.data.notes.iter_mut().find(|n| &n.id == id) {
                        note.content = new_text.clone();
                        note.updated_at = Utc::now().timestamp();
                        self.save();
                    }
                }
            }
            Message::SetCardDescFormat(kind) => {
                let new_text =
                    crate::views::markdown_view::apply_format(&self.card_desc_editor, kind);
                self.card_desc_editor = text_editor::Content::with_text(&new_text);
                if self.card_desc_preview {
                    self.card_desc_md_items = crate::views::markdown_view::parse_items(&new_text);
                }
            }
            Message::SetBoardDescFormat(kind) => {
                let new_text =
                    crate::views::markdown_view::apply_format(&self.board_desc_editor, kind);
                self.board_desc_editor = text_editor::Content::with_text(&new_text);
                if self.board_desc_preview {
                    self.board_desc_md_items = crate::views::markdown_view::parse_items(&new_text);
                }
            }
            Message::SetProjectDescFormat(kind) => {
                let new_text =
                    crate::views::markdown_view::apply_format(&self.project_desc_editor, kind);
                self.project_desc_editor = text_editor::Content::with_text(&new_text);
                if self.project_desc_preview {
                    self.project_desc_md_items = crate::views::markdown_view::parse_items(&new_text);
                }
            }
            Message::SetAccountNotesFormat(kind) => {
                let new_text =
                    crate::views::markdown_view::apply_format(&self.account_notes_editor, kind);
                self.account_notes_editor = text_editor::Content::with_text(&new_text);
                if self.account_notes_preview {
                    self.account_notes_md_items = crate::views::markdown_view::parse_items(&new_text);
                }
            }
            Message::ProjectColorChanged(v) => self.project_color_input = v,
            Message::ProjectTagsChanged(v) => self.project_tags_input = v,
            Message::SaveProject => {
                let name = self.project_name_input.trim().to_string();
                if !name.is_empty() {
                    let now = Utc::now().timestamp();
                    let tags: Vec<String> = self
                        .project_tags_input
                        .split(',')
                        .map(|t| t.trim().to_string())
                        .filter(|t| !t.is_empty())
                        .collect();
                    match &self.active_modal {
                        ActiveModal::ProjectForm(Some(id)) => {
                            if let Some(p) = self.data.projects.iter_mut().find(|p| &p.id == id) {
                                p.name = name;
                                p.description = self.project_desc_editor.text();
                                p.color = self.project_color_input.clone();
                                p.tags = tags;
                                p.updated_at = now;
                            }
                        }
                        ActiveModal::ProjectForm(None) => {
                            let max_pos =
                                self.data.projects.iter().map(|p| p.position).max().unwrap_or(0);
                            self.data.projects.push(Project {
                                id: Uuid::new_v4().to_string(),
                                owner_id: self.current_uid(),
                                name,
                                description: self.project_desc_editor.text(),
                                color: self.project_color_input.clone(),
                                is_default: false,
                                tags,
                                archived: false,
                                position: max_pos + 1000,
                                created_at: now,
                                updated_at: now,
                            });
                        }
                        _ => {}
                    }
                    self.active_modal = ActiveModal::None;
                    self.save();
                }
            }
            Message::DeleteProject(id) => {
                self.data.projects.retain(|p| p.id != id || p.is_default);
                self.active_modal = ActiveModal::None;
                self.save();
            }

            // Bookmarks
            Message::BmScopeChanged(scope) => self.bm_scope = scope,
            Message::BmSearchChanged(q) => self.bm_search = q,
            Message::BmSortModeChanged(m) => self.bm_sort_mode = m,
            Message::BmUrlChanged(v) => {
                self.bm_url_input = v;
                self.bm_error = None;
            }
            Message::BmTitleChanged(v) => self.bm_title_input = v,
            Message::BmExcerptChanged(v) => self.bm_excerpt_input = v,
            Message::BmTagsChanged(v) => self.bm_tags_input = v,
            Message::BmCollectionChanged(v) => self.bm_collection_input = v,
            Message::BmTypeChanged(t) => self.bm_type_input = t,
            Message::SaveBookmark => {
                if let Some(url) = sanitize_http_url(&self.bm_url_input) {
                    let domain = extract_domain(&url);
                    let title = if self.bm_title_input.trim().is_empty() {
                        domain.clone()
                    } else {
                        self.bm_title_input.trim().to_string()
                    };
                    let tags_raw: Vec<String> = self
                        .bm_tags_input
                        .split(',')
                        .map(|s| s.to_string())
                        .collect();
                    let tags = normalize_tags(&tags_raw);
                    let now = Utc::now().timestamp();

                    match &self.active_modal {
                        ActiveModal::BookmarkForm(Some(id)) => {
                            if let Some(bm) = self.data.bookmarks.iter_mut().find(|b| &b.id == id) {
                                bm.url = url;
                                bm.domain = domain;
                                bm.title = title;
                                bm.excerpt = self.bm_excerpt_input.trim().to_string();
                                bm.collection_id = self.bm_collection_input.clone();
                                bm.content_type = self.bm_type_input;
                                bm.tags = tags;
                                bm.cover_color = self.bm_type_input.color_hex().to_string();
                                bm.attachments = self.bm_attachments.clone();
                                bm.updated_at = now;
                            }
                        }
                        ActiveModal::BookmarkForm(None) => {
                            self.data.bookmarks.insert(
                                0,
                                Bookmark {
                                    id: Uuid::new_v4().to_string(),
                                    owner_id: self.current_uid(),
                                    url,
                                    domain,
                                    title,
                                    excerpt: self.bm_excerpt_input.trim().to_string(),
                                    collection_id: self.bm_collection_input.clone(),
                                    content_type: self.bm_type_input,
                                    tags,
                                    cover_color: self.bm_type_input.color_hex().to_string(),
                                    favorite: false,
                                    attachments: self.bm_attachments.clone(),
                                    archived: false,
                                    created_at: now,
                                    updated_at: now,
                                },
                            );
                        }
                        _ => {}
                    }
                    self.active_modal = ActiveModal::None;
                    self.save();
                } else {
                    self.bm_error = Some(i18n::tr(
                        self.lang(),
                        "Invalid URL (e.g. https://iced.rs)",
                    ));
                }
            }
            Message::ToggleBookmarkFavorite(id) => {
                if let Some(bm) = self.data.bookmarks.iter_mut().find(|b| b.id == id) {
                    bm.favorite = !bm.favorite;
                    bm.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            Message::ToggleBookmarkArchive(id) => {
                if let Some(bm) = self.data.bookmarks.iter_mut().find(|b| b.id == id) {
                    bm.archived = !bm.archived;
                    bm.updated_at = Utc::now().timestamp();
                    if matches!(self.active_modal, ActiveModal::BookmarkMenu(_)) {
                        self.active_modal = ActiveModal::None;
                    }
                    self.save();
                }
            }
            Message::DeleteBookmark(id) => {
                self.data.bookmarks.retain(|b| b.id != id);
                self.active_modal = ActiveModal::None;
                self.save();
            }
            Message::OpenBookmarkUrl(url) => {
                let _ = open::that(url);
            }

            // Collections
            Message::ColNameChanged(v) => self.col_name_input = v,
            Message::ColColorChanged(v) => self.col_color_input = v,
            Message::SaveCollection => {
                let name = self.col_name_input.trim().to_string();
                if !name.is_empty() {
                    let now = Utc::now().timestamp();
                    match &self.active_modal {
                        ActiveModal::CollectionForm(Some(id)) => {
                            if let Some(c) = self.data.collections.iter_mut().find(|c| &c.id == id) {
                                c.name = name;
                                c.color = self.col_color_input.clone();
                                c.updated_at = now;
                            }
                        }
                        ActiveModal::CollectionForm(None) => {
                            let max_pos = self
                                .data
                                .collections
                                .iter()
                                .map(|c| c.position)
                                .max()
                                .unwrap_or(0);
                            self.data.collections.push(BookmarkCollection {
                                id: Uuid::new_v4().to_string(),
                                owner_id: self.current_uid(),
                                name,
                                color: self.col_color_input.clone(),
                                position: max_pos + 1000,
                                created_at: now,
                                updated_at: now,
                            });
                        }
                        _ => {}
                    }
                    self.active_modal = ActiveModal::None;
                    self.save();
                }
            }
            Message::DeleteCollection(id) => {
                self.data.collections.retain(|c| c.id != id);
                for bm in &mut self.data.bookmarks {
                    if bm.collection_id == id {
                        bm.collection_id.clear();
                    }
                }
                self.bm_scope = BookmarkFilterScope::All;
                self.active_modal = ActiveModal::None;
                self.save();
            }

            // Kanban drag & drop
            Message::CardPress(card_id) => {
                self.drag_card_id = Some(card_id.clone());
                // Chưa drag ngay: giữ chuột một lúc (long press) mới bật drag.
                self.drag_active = false;
                self.drag_moved = false;
                self.drag_insert = None;
                self.drag_press_pos = self.drag_cursor;
                self.drag_press_seq = self.drag_press_seq.wrapping_add(1);
                let seq = self.drag_press_seq;
                // The press starts inside the card's own column.
                self.drag_hover_list = self
                    .data
                    .cards
                    .iter()
                    .find(|c| c.id == card_id)
                    .map(|c| c.list_id.clone());
                let hold_id = card_id.clone();
                return Task::perform(
                    async move {
                        tokio::time::sleep(std::time::Duration::from_millis(450)).await;
                        (seq, hold_id)
                    },
                    |(seq, card_id)| Message::CardHoldElapsed(seq, card_id),
                );
            }
            Message::CardHoldElapsed(seq, card_id) => {
                if self.drag_press_seq == seq
                    && self.drag_card_id.as_deref() == Some(card_id.as_str())
                    && !self.drag_active
                    && !self.drag_moved
                {
                    // Long press xong: cho phép drag card.
                    self.drag_active = true;
                    self.drag_insert = None;
                }
            }
            Message::DropZoneEnter(card_id, top) => {
                eprintln!("[dnd] zone enter {card_id} top={top} active={}", self.drag_active);
                if self.drag_active {
                    self.drag_insert = Some((card_id, top));
                }
            }
            Message::DropZoneExit(card_id, top) => {
                eprintln!("[dnd] zone exit {card_id} top={top}");
                if self.drag_active
                    && matches!(
                        &self.drag_insert,
                        Some((id, t)) if *id == card_id && *t == top
                    )
                {
                    self.drag_insert = None;
                }
            }
            Message::DragCursorMove(point) => {
                self.drag_cursor = Some(point);
                // Drag chỉ bắt đầu sau long press; khi đang giữ chờ long press,
                // di chuyển chuột quá ngưỡng thì huỷ press (không mở card, không drag).
                let far = self
                    .drag_press_pos
                    .map(|pp| (point.x - pp.x).hypot(point.y - pp.y) > 8.0)
                    .unwrap_or(false);
                if far && self.drag_card_id.is_some() && !self.drag_active {
                    self.drag_card_id = None;
                    self.drag_press_pos = None;
                    self.drag_hover_list = None;
                    self.drag_insert = None;
                } else if self.drag_active && !self.drag_moved && far {
                    self.drag_moved = true;
                }
                if self.drag_list_id.is_some() && !self.drag_list_moved {
                    if let Some(pp) = self.drag_list_press_pos {
                        if (point.x - pp.x).hypot(point.y - pp.y) > 8.0 {
                            self.drag_list_moved = true;
                        }
                    }
                }
                if self.drag_list_id.is_some() {
                    let ordered = self.ordered_list_ids();
                    let dragged_id = self.drag_list_id.clone().unwrap();
                    if let Some(dragged_pos) = ordered.iter().position(|id| *id == dragged_id) {
                        let press_x = self
                            .drag_list_press_pos
                            .map(|p| p.x)
                            .unwrap_or(point.x);
                        let others: Vec<String> = ordered
                            .iter()
                            .filter(|id| **id != dragged_id)
                            .cloned()
                            .collect();
                        let center_offset = 130.0;
                        let step = 332.0;
                        let mut insert = 0usize;
                        for (k, id) in others.iter().enumerate() {
                            let full_idx = ordered.iter().position(|x| x == id).unwrap();
                            let center =
                                press_x + center_offset + (full_idx as f32 - dragged_pos as f32) * step;
                            if point.x > center {
                                insert = k + 1;
                            }
                        }
                        self.drag_list_insert = Some(insert);
                    }
                    log_drag(&format!(
                        "DragCursorMove point=({:.1},{:.1}) dragged={:?} moved={} press_pos={:?} insert={:?}",
                        point.x, point.y, self.drag_list_id, self.drag_list_moved, self.drag_list_press_pos, self.drag_list_insert
                    ));
                }
            }
            Message::ListPress(list_id) => {
                log_drag(&format!(
                    "ListPress id={} drag_list_id={:?} drag_cursor={:?} press_pos={:?}",
                    list_id, self.drag_list_id, self.drag_cursor, self.drag_list_press_pos
                ));
                if self.drag_list_id.is_some() {
                    return Task::none();
                }
                // Starting a list drag cancels any active card drag.
                self.drag_card_id = None;
                self.drag_active = false;
                self.drag_moved = false;
                self.drag_insert = None;
                self.drag_hover_list = None;
                self.drag_press_pos = None;
                self.drag_list_id = Some(list_id);
                self.drag_list_moved = false;
                self.drag_list_press_pos = self.drag_cursor;
                self.list_hover = None;
                self.drag_list_insert = None;
            }
            Message::ListColumnMove(list_id, local_x) => {
                log_drag(&format!(
                    "ListColumnMove target={} local_x={:.1} dragged={:?} moved={} insert={:?}",
                    list_id, local_x, self.drag_list_id, self.drag_list_moved, self.drag_list_insert
                ));
                let Some(dragged_id) = self.drag_list_id.clone() else {
                    return Task::none();
                };
                let ordered = self.ordered_list_ids();
                let dragged_pos = match ordered.iter().position(|id| id == &dragged_id) {
                    Some(p) => p,
                    None => return Task::none(),
                };
                let others: Vec<String> = ordered
                    .iter()
                    .filter(|id| *id != &dragged_id)
                    .cloned()
                    .collect();
                let Some(hover_idx) = others.iter().position(|id| id == &list_id) else {
                    return Task::none();
                };
                let insert = if list_id == dragged_id {
                    // Hovering the dragged column itself: no-op.
                    dragged_pos
                } else if local_x < 158.0 {
                    hover_idx
                } else {
                    hover_idx + 1
                };
                self.list_hover = Some((list_id, local_x));
                self.drag_list_insert = Some(insert);
            }
            Message::CardHoverEnter(card_id) => {
                self.hovered_card_id = Some(card_id);
            }
            Message::CardHoverExit => {
                self.hovered_card_id = None;
            }
            Message::CardRelease(released_card_id) => {
                if let Some(pressed_id) = self.drag_card_id.take() {
                    if self.drag_active {
                        self.drag_active = false;
                        if self.drag_moved {
                            self.commit_drag_drop(&pressed_id);
                        }
                    } else if !self.drag_moved && pressed_id == released_card_id {
                        // Click thường (không long press, không di chuyển) → mở chi tiết thẻ.
                        self.open_card_detail(&pressed_id);
                    }
                    self.drag_moved = false;
                    self.drag_hover_list = None;
                    self.drag_insert = None;
                    self.drag_press_pos = None;
                }
            }
            Message::ColumnRelease(_list_id) => {
                if self.drag_list_id.is_some() {
                    log_drag("ColumnRelease list branch");
                    self.commit_list_drag();
                    return Task::none();
                }
                // Released over column background (not a card).
                if let Some(dragged_id) = self.drag_card_id.take() {
                    if self.drag_active && self.drag_moved {
                        self.drag_active = false;
                        self.commit_drag_drop(&dragged_id);
                    } else {
                        self.drag_active = false;
                    }
                    self.drag_moved = false;
                    self.drag_hover_list = None;
                    self.drag_insert = None;
                    self.drag_press_pos = None;
                }
            }
            Message::ListDragEnter(list_id) => {
                if self.drag_active {
                    self.drag_hover_list = Some(list_id);
                    self.drag_moved = true;
                }
            }
            Message::ListDragExit => {
                if self.drag_active {
                    self.drag_hover_list = None;
                }
                if self.drag_list_id.is_some() {
                    self.list_hover = None;
                    self.drag_list_insert = None;
                }
            }
            Message::GlobalMouseUp => {
                if self.drag_list_id.is_some() {
                    log_drag("GlobalMouseUp list branch");
                    self.commit_list_drag();
                    return Task::none();
                }
                // Release outside any column/card: commit or cancel the drag.
                if self.drag_card_id.is_some() {
                    let dragged_id = self.drag_card_id.take().unwrap();
                    if self.drag_active && self.drag_moved {
                        self.drag_active = false;
                        self.last_drag_end = Some(std::time::Instant::now());
                        self.commit_drag_drop(&dragged_id);
                    } else {
                        self.drag_active = false;
                    }
                    self.drag_moved = false;
                    self.drag_hover_list = None;
                    self.drag_insert = None;
                    self.drag_press_pos = None;
                }
            }

            // Calendar
            Message::CalendarPrevMonth => {
                if self.calendar_month == 1 {
                    self.calendar_month = 12;
                    self.calendar_year -= 1;
                } else {
                    self.calendar_month -= 1;
                }
            }
            Message::CalendarNextMonth => {
                if self.calendar_month == 12 {
                    self.calendar_month = 1;
                    self.calendar_year += 1;
                } else {
                    self.calendar_month += 1;
                }
            }
            Message::CalendarToday => {
                let now = Local::now();
                self.calendar_year = now.year();
                self.calendar_month = now.month();
            }

            // Command Palette
            Message::CommandQueryChanged(q) => self.command_query = q,

            // Global hotkeys (only fires for Ignored key events, i.e. not
            // while typing into a text editor).
            Message::KeyPress(key, modifiers) => {
                use iced::keyboard::key::Named;
                use iced::keyboard::Key;
                // Lightbox đang mở: Esc/←/→ điều khiển viewer, nuốt mọi phím khác.
                if self.lightbox.is_some() {
                    match key {
                        Key::Named(Named::Escape) => self.lightbox = None,
                        Key::Named(Named::ArrowLeft) => {
                            return self.update(Message::AttachmentViewerPrev)
                        }
                        Key::Named(Named::ArrowRight) => {
                            return self.update(Message::AttachmentViewerNext)
                        }
                        _ => {}
                    }
                    return Task::none();
                }
                // Đang sửa mô tả/ghi chú: Esc chỉ thoát chế độ sửa, không đóng modal.
                if matches!(&key, Key::Named(Named::Escape)) {
                    let exits: Vec<Message> = [
                        (!self.card_desc_preview, Message::SetCardDescPreview(true)),
                        (!self.board_desc_preview, Message::SetBoardDescPreview(true)),
                        (
                            !self.project_desc_preview,
                            Message::SetProjectDescPreview(true),
                        ),
                        (
                            !self.account_notes_preview,
                            Message::SetAccountNotesPreview(true),
                        ),
                        (!self.note_preview, Message::SetNotePreview(true)),
                    ]
                    .into_iter()
                    .filter_map(|(on, m)| if on { Some(m) } else { None })
                    .collect();
                    if !exits.is_empty() {
                        return Task::batch(exits.into_iter().map(|m| self.update(m)));
                    }
                }
                // Dropdown trên header card detail đang mở: Esc đóng dropdown trước.
                if self.card_dd_open.is_some() {
                    match key {
                        Key::Named(Named::Escape) => {
                            self.card_dd_open = None;
                            self.card_dd_query.clear();
                        }
                        _ => {}
                    }
                    return Task::none();
                }
                match key {
                    Key::Named(Named::Escape) => {
                        if self.active_modal != ActiveModal::None {
                            self.active_modal = ActiveModal::None;
                        }
                    }
                    Key::Named(Named::Enter) => {
                        let submit = match self.active_modal {
                            ActiveModal::CardDetail(_) => Some(Message::SaveCardDetails),
                            ActiveModal::BoardSettings => Some(Message::SaveBoard),
                            ActiveModal::ProjectForm(_) => Some(Message::SaveProject),
                            ActiveModal::BookmarkForm(_) => Some(Message::SaveBookmark),
                            ActiveModal::CollectionForm(_) => Some(Message::SaveCollection),
                            ActiveModal::ListForm(_) => Some(Message::SaveList),
                            ActiveModal::ContactForm(_) => Some(Message::SaveContact),
                            ActiveModal::AccountForm(_) => Some(Message::SaveAccount),
                            ActiveModal::AccountTypeForm(_) => Some(Message::SaveAccountType),
                            ActiveModal::LabelForm(_) => Some(Message::SaveLabel),
                            ActiveModal::LabelManager => Some(Message::AddLabel),
                            _ => None,
                        };
                        if let Some(m) = submit {
                            return self.update(m);
                        }
                    }
                    Key::Character(c) if modifiers.command() => match c.as_str() {
                        "k" | "K" => {
                            if matches!(self.active_modal, ActiveModal::CommandPalette) {
                                self.active_modal = ActiveModal::None;
                            } else {
                                return self.update(Message::OpenModal(
                                    ActiveModal::CommandPalette,
                                ));
                            }
                        }
                        "1" => self.active_section = WorkspaceSection::Kanban,
                        "2" => self.active_section = WorkspaceSection::Bookmarks,
                        "3" => self.active_section = WorkspaceSection::Notes,
                        "4" => self.active_section = WorkspaceSection::Projects,
                        "5" => self.active_section = WorkspaceSection::Contacts,
                        "6" => self.active_section = WorkspaceSection::Accounts,
                        _ => {}
                    },
                    _ => {}
                }
            }

            // Turso Sync
            Message::TursoLoaded(Ok(mut remote_data)) => {
                self.sync_busy = false;
                normalize_single_board(&mut remote_data);
                storage::ensure_account_types(&mut remote_data);
                storage::ensure_board_labels(&mut remote_data);
                // dark_mode/language are device-local prefs, not sync items.
                remote_data.dark_mode = self.data.dark_mode;
                remote_data.language = self.data.language.clone();
                self.data = remote_data;
                // Reindex + rescan ảnh chạy nền qua dirty flags trong tail.
                self.search_dirty = true;
                self.attachments_dirty = true;
                // Nếu còn mutation chưa flush (debounce), push lại state sau
                // merge để không mất thay đổi local.
                if self.pending_save {
                    self.pending_turso_data = Some(self.data.clone());
                }
                self.sync_status = Some(SyncStatus {
                    kind: SyncKind::Info,
                    text: i18n::tr(self.lang(), "Synced with Turso"),
                });
                self.active_board_id = self.main_board_id();
            }
            Message::TursoLoaded(Err(e)) => {
                self.sync_busy = false;
                self.sync_status = Some(SyncStatus {
                    kind: SyncKind::Danger,
                    text: i18n::trf(self.lang(), "Couldn't load from Turso: {0}", &[&e]),
                });
            }
            Message::TursoSaved(Ok(report)) => {
                self.sync_busy = false;
                let time = chrono::Local::now().format("%H:%M:%S").to_string();
                self.sync_status = Some(SyncStatus {
                    kind: SyncKind::Info,
                    text: i18n::trf(
                        self.lang(),
                        "Synced · {0} ({1} changes, {2} deleted)",
                        &[
                            &time,
                            &report.changed.to_string(),
                            &report.deleted.to_string(),
                        ],
                    ),
                });
            }
            Message::TursoSaved(Err(e)) => {
                self.sync_busy = false;
                self.sync_status = Some(SyncStatus {
                    kind: SyncKind::Danger,
                    text: i18n::trf(self.lang(), "Sync error: {0}", &[&e]),
                });
            }
            Message::SyncNow => {
                self.sync_busy = true;
                self.sync_status = Some(SyncStatus {
                    kind: SyncKind::Warning,
                    text: i18n::tr(self.lang(), "Saving changes…"),
                });
                // Full reconcile: pushes pending local changes and pulls remote.
                return Task::perform(
                    storage::load_from_turso(),
                    Message::TursoLoaded,
                );
            }
            Message::SyncTick => {
                if self.data.user.is_none()
                    || self.sync_busy
                    || self.drag_active
                    || !matches!(self.active_modal, ActiveModal::None)
                {
                    return Task::none();
                }
                self.sync_busy = true;
                return Task::perform(
                    storage::load_from_turso(),
                    Message::TursoLoaded,
                );
            }
            Message::WindowEvent(event) => match event {
                iced::window::Event::Resized(size) => {
                    self.window_state.width = size.width;
                    self.window_state.height = size.height;
                    storage::save_window_state(&self.window_state);
                }
                iced::window::Event::Moved(point) => {
                    self.window_state.x = Some(point.x);
                    self.window_state.y = Some(point.y);
                    storage::save_window_state(&self.window_state);
                }
                _ => {}
            },
            Message::ImportTrelloFile => {
                return Task::perform(
                    async {
                        let file = rfd::AsyncFileDialog::new()
                            .add_filter("Trello JSON", &["json"])
                            .pick_file()
                            .await;
                        if let Some(handle) = file {
                            let bytes = handle.read().await;
                            String::from_utf8(bytes).ok()
                        } else {
                            None
                        }
                    },
                    Message::TrelloFilePicked,
                );
            }
            Message::TrelloFilePicked(Some(json_str)) => {
                self.trello_error = None;
                let uid = self.current_uid();
                let default_proj = self
                    .data
                    .projects
                    .iter()
                    .find(|p| p.is_default)
                    .or_else(|| self.data.projects.first())
                    .map(|p| p.id.clone())
                    .unwrap_or_default();
                match crate::trello_import::parse_trello_json(&json_str, &uid, &default_proj) {
                    Ok(imported) => {
                        self.absorb_trello_import(imported);
                        self.active_modal = ActiveModal::None;
                    }
                    Err(e) => {
                        self.trello_error = Some(e);
                    }
                }
            }
            Message::TrelloFilePicked(None) => {}
            Message::SelectNote(id) => {
                if matches!(self.active_modal, ActiveModal::NoteMenu(_)) {
                    self.active_modal = ActiveModal::None;
                }
                if let Some(note) = self.data.notes.iter().find(|n| n.id == id) {
                    self.active_note_id = Some(id);
                    self.note_title_input = note.title.clone();
                    let content = note.content.clone();
                    self.note_md_items = crate::views::markdown_view::parse_items(&content);
                    self.note_content_input = text_editor::Content::with_text(&content);
                    self.note_preview = true;
                }
                self.note_checklist_text.clear();
            }
            Message::CreateNote => {
                let now = Utc::now().timestamp();
                let new_id = Uuid::new_v4().to_string();
                self.data.notes.insert(
                    0,
                    crate::models::note::Note {
                        id: new_id.clone(),
                        owner_id: self.current_uid(),
                        title: i18n::tr(self.lang(), "New note title"),
                        content: String::new(),
                        checklist: vec![],
                        attachments: vec![],
                        color: "#1D63D8".to_string(),
                        pinned: false,
                        archived: false,
                        created_at: now,
                        updated_at: now,
                    },
                );
                self.active_note_id = Some(new_id);
                self.note_title_input = i18n::tr(self.lang(), "New note title");
                self.note_content_input = text_editor::Content::new();
                self.note_md_items = Vec::new();
                self.note_preview = true;
                self.note_checklist_text.clear();
                self.save();
            }
            Message::NoteSearchChanged(q) => {
                self.note_search = q;
            }
            Message::NoteTitleChanged(title) => {
                self.note_title_input = title.clone();
                if let Some(id) = &self.active_note_id {
                    if let Some(note) = self.data.notes.iter_mut().find(|n| &n.id == id) {
                        note.title = title;
                        note.updated_at = Utc::now().timestamp();
                        self.save();
                    }
                }
            }
            Message::NoteContentAction(action) => {
                let is_edit = action.is_edit();
                self.note_content_input.perform(action);
                if is_edit {
                    if let Some(id) = &self.active_note_id {
                        let text = self.note_content_input.text();
                        if let Some(note) = self.data.notes.iter_mut().find(|n| &n.id == id) {
                            note.content = text;
                            note.updated_at = Utc::now().timestamp();
                            self.save();
                        }
                    }
                }
            }
            Message::SetNotePreview(preview) => {
                self.note_preview = preview;
                if preview {
                    let text = self.note_content_input.text();
                    self.note_md_items = crate::views::markdown_view::parse_items(&text);
                }
            }
            Message::MarkdownLink(url) => {
                if url.starts_with("http://") || url.starts_with("https://") {
                    let _ = open::that(url);
                }
            }
            Message::NoteChecklistTextChanged(v) => self.note_checklist_text = v,
            Message::AddNoteChecklistItem => {
                let text = self.note_checklist_text.trim().to_string();
                if !text.is_empty() {
                    if let Some(id) = &self.active_note_id {
                        if let Some(note) =
                            self.data.notes.iter_mut().find(|n| &n.id == id)
                        {
                            let max_pos =
                                note.checklist.iter().map(|i| i.position).max().unwrap_or(0);
                            note.checklist.push(NoteChecklistItem {
                                id: Uuid::new_v4().to_string(),
                                text,
                                done: false,
                                position: max_pos + 1000,
                            });
                            note.updated_at = Utc::now().timestamp();
                            self.note_checklist_text.clear();
                            self.save();
                        }
                    }
                }
            }
            Message::ToggleNoteChecklistItem(item_id) => {
                for note in self.data.notes.iter_mut() {
                    if let Some(item) =
                        note.checklist.iter_mut().find(|i| i.id == item_id)
                    {
                        item.done = !item.done;
                        note.updated_at = Utc::now().timestamp();
                        self.save();
                        break;
                    }
                }
            }
            Message::DeleteNoteChecklistItem(item_id) => {
                for note in self.data.notes.iter_mut() {
                    if note.checklist.iter().any(|i| i.id == item_id) {
                        note.checklist.retain(|i| i.id != item_id);
                        note.updated_at = Utc::now().timestamp();
                        self.save();
                        break;
                    }
                }
            }
            Message::ToggleNotePin(id) => {
                if let Some(note) = self.data.notes.iter_mut().find(|n| n.id == id) {
                    note.pinned = !note.pinned;
                    note.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            Message::DeleteNote(id) => {
                self.data.notes.retain(|n| n.id != id);
                if matches!(self.active_modal, ActiveModal::NoteMenu(_)) {
                    self.active_modal = ActiveModal::None;
                }
                if self.active_note_id.as_deref() == Some(id.as_str()) {
                    self.active_note_id = None;
                    self.note_title_input.clear();
                    self.note_content_input = text_editor::Content::new();
                }
                self.save();
            }

            // Contacts
            Message::ContactQueryChanged(q) => self.contact_query = q,
            Message::ContactFieldChanged(field, v) => {
                let i = &mut self.contact_inputs;
                match field {
                    ContactField::Name => i.name = v,
                    ContactField::Nickname => i.nickname = v,
                    ContactField::Company => i.company = v,
                    ContactField::Address => i.address = v,
                    ContactField::Phone => i.phone = v,
                    ContactField::Facebook => i.facebook = v,
                    ContactField::Telegram => i.telegram = v,
                    ContactField::Zalo => i.zalo = v,
                    ContactField::Whatsapp => i.whatsapp = v,
                    ContactField::Instagram => i.instagram = v,
                    ContactField::Twitter => i.twitter = v,
                    ContactField::Color => i.color = v,
                    ContactField::Group => i.group = v,
                }
            }
            Message::ContactFavoriteToggled => {
                self.contact_inputs.favorite = !self.contact_inputs.favorite;
            }
            Message::ToggleContactFavorite(id) => {
                if let Some(c) = self.data.contacts.iter_mut().find(|c| c.id == id) {
                    c.favorite = !c.favorite;
                    c.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            Message::SaveContact => {
                let i = &self.contact_inputs;
                let name = i.name.trim().to_string();
                if !name.is_empty() {
                    let now = Utc::now().timestamp();
                    let trimmed = |s: &String| s.trim().to_string();
                    match &self.active_modal {
                        ActiveModal::ContactForm(Some(id)) => {
                            if let Some(c) = self.data.contacts.iter_mut().find(|c| &c.id == id) {
                                c.name = name;
                                c.nickname = trimmed(&i.nickname);
                                c.company = trimmed(&i.company);
                                c.address = trimmed(&i.address);
                                c.phone = trimmed(&i.phone);
                                c.facebook = trimmed(&i.facebook);
                                c.telegram = trimmed(&i.telegram);
                                c.zalo = trimmed(&i.zalo);
                                c.whatsapp = trimmed(&i.whatsapp);
                                c.instagram = trimmed(&i.instagram);
                                c.twitter = trimmed(&i.twitter);
                                c.color = i.color.clone();
                                c.group = trimmed(&i.group);
                                c.favorite = i.favorite;
                                c.attachments = i.attachments.clone();
                                c.updated_at = now;
                            }
                        }
                        ActiveModal::ContactForm(None) => {
                            self.data.contacts.push(Contact {
                                id: Uuid::new_v4().to_string(),
                                owner_id: self.current_uid(),
                                name,
                                nickname: trimmed(&i.nickname),
                                company: trimmed(&i.company),
                                address: trimmed(&i.address),
                                phone: trimmed(&i.phone),
                                facebook: trimmed(&i.facebook),
                                telegram: trimmed(&i.telegram),
                                zalo: trimmed(&i.zalo),
                                whatsapp: trimmed(&i.whatsapp),
                                instagram: trimmed(&i.instagram),
                                twitter: trimmed(&i.twitter),
                                color: i.color.clone(),
                                group: trimmed(&i.group),
                                favorite: i.favorite,
                                attachments: i.attachments.clone(),
                                archived: false,
                                created_at: now,
                                updated_at: now,
                            });
                        }
                        _ => {}
                    }
                    self.active_modal = ActiveModal::None;
                    self.save();
                }
            }
            Message::DeleteContact(id) => {
                self.data.contacts.retain(|c| c.id != id);
                if matches!(self.active_modal, ActiveModal::ContactForm(Some(ref cid)) if *cid == id) {
                    self.active_modal = ActiveModal::None;
                }
                self.save();
            }
            // Accounts
            Message::AccountQueryChanged(q) => self.account_query = q,
            Message::AccountFieldChanged(field, v) => {
                let i = &mut self.account_inputs;
                match field {
                    AccountField::Name => i.name = v,
                    AccountField::Username => i.username = v,
                    AccountField::Password => i.password = v,
                    AccountField::Url => i.url = v,
                    AccountField::App => i.app = v,
                    AccountField::PasswordHint => i.password_hint = v,
                    AccountField::SecQ1 => i.sec_q1 = v,
                    AccountField::SecA1 => i.sec_a1 = v,
                    AccountField::SecQ2 => i.sec_q2 = v,
                    AccountField::SecA2 => i.sec_a2 = v,
                    AccountField::SecQ3 => i.sec_q3 = v,
                    AccountField::SecA3 => i.sec_a3 = v,
                    AccountField::BackupCodes => i.backup_codes = v,
                    AccountField::LoginCode => i.login_code = v,
                    AccountField::Notes => i.notes = v,
                    AccountField::TypeId => i.type_id = v,
                }
            }
            Message::AccountFavoriteToggled => {
                self.account_inputs.favorite = !self.account_inputs.favorite;
            }
            Message::ToggleAccountFavorite(id) => {
                if let Some(a) = self.data.accounts.iter_mut().find(|a| a.id == id) {
                    a.favorite = !a.favorite;
                    a.updated_at = Utc::now().timestamp();
                    self.save();
                }
            }
            Message::ToggleAccountReveal(id) => {
                if self.revealed_account.as_deref() == Some(id.as_str()) {
                    self.revealed_account = None;
                    self.revealed_password = None;
                } else {
                    self.revealed_password = self
                        .data
                        .accounts
                        .iter()
                        .find(|a| a.id == id)
                        .and_then(|a| crate::crypto::decrypt(&a.password));
                    self.revealed_account = Some(id);
                }
            }
            Message::SaveAccount => {
                let i = &self.account_inputs;
                let name = i.name.trim().to_string();
                if !name.is_empty() {
                    let now = Utc::now().timestamp();
                    let trimmed = |s: &String| s.trim().to_string();
                    // Backup codes: input phân cách bằng dấu phẩy/khoảng trắng,
                    // lưu mỗi code một dòng trong blob đã mã hoá.
                    let backup_blob = crate::crypto::encrypt(
                        &i.backup_codes
                            .split([',', ';', '\n'])
                            .map(|c| c.trim())
                            .filter(|c| !c.is_empty())
                            .collect::<Vec<_>>()
                            .join("\n"),
                    );
                    let fields = (
                        crate::crypto::encrypt(i.password.trim()),
                        crate::crypto::encrypt(i.sec_a1.trim()),
                        crate::crypto::encrypt(i.sec_a2.trim()),
                        crate::crypto::encrypt(i.sec_a3.trim()),
                        crate::crypto::encrypt(i.login_code.trim()),
                    );
                    match &self.active_modal {
                        ActiveModal::AccountForm(Some(id)) => {
                            if let Some(a) = self.data.accounts.iter_mut().find(|a| &a.id == id)
                            {
                                a.name = name;
                                a.username = trimmed(&i.username);
                                a.password = fields.0.clone();
                                a.url = trimmed(&i.url);
                                a.app = trimmed(&i.app);
                                a.password_hint = trimmed(&i.password_hint);
                                a.sec_q1 = trimmed(&i.sec_q1);
                                a.sec_a1 = fields.1.clone();
                                a.sec_q2 = trimmed(&i.sec_q2);
                                a.sec_a2 = fields.2.clone();
                                a.sec_q3 = trimmed(&i.sec_q3);
                                a.sec_a3 = fields.3.clone();
                                a.backup_codes = backup_blob.clone();
                                a.login_code = fields.4.clone();
                                a.notes = self.account_notes_editor.text().trim().to_string();
                                a.attachments = i.attachments.clone();
                                a.type_id = trimmed(&i.type_id);
                                a.favorite = i.favorite;
                                a.updated_at = now;
                            }
                        }
                        ActiveModal::AccountForm(None) => {
                            self.data.accounts.push(Account {
                                id: Uuid::new_v4().to_string(),
                                owner_id: self.current_uid(),
                                name,
                                username: trimmed(&i.username),
                                password: fields.0,
                                url: trimmed(&i.url),
                                app: trimmed(&i.app),
                                password_hint: trimmed(&i.password_hint),
                                sec_q1: trimmed(&i.sec_q1),
                                sec_a1: fields.1,
                                sec_q2: trimmed(&i.sec_q2),
                                sec_a2: fields.2,
                                sec_q3: trimmed(&i.sec_q3),
                                sec_a3: fields.3,
                                backup_codes: backup_blob,
                                login_code: fields.4,
                                notes: self.account_notes_editor.text().trim().to_string(),
                                attachments: i.attachments.clone(),
                                type_id: trimmed(&i.type_id),
                                favorite: i.favorite,
                                archived: false,
                                created_at: now,
                                updated_at: now,
                            });
                        }
                        _ => {}
                    }
                    self.active_modal = ActiveModal::None;
                    self.save();
                }
            }
            Message::DeleteAccount(id) => {
                self.data.accounts.retain(|a| a.id != id);
                if self.revealed_account.as_deref() == Some(id.as_str()) {
                    self.revealed_account = None;
                    self.revealed_password = None;
                }
                if matches!(self.active_modal, ActiveModal::AccountForm(Some(ref aid)) if *aid == id) {
                    self.active_modal = ActiveModal::None;
                }
                self.save();
            }
            Message::CopyAccountUsername(id) => {
                if let Some(a) = self.data.accounts.iter().find(|a| a.id == id) {
                    copy_to_clipboard(&a.username);
                    self.flash_copied();
                }
            }
            Message::CopyAccountPassword(id) => {
                if let Some(a) = self.data.accounts.iter().find(|a| a.id == id) {
                    if let Some(p) = crate::crypto::decrypt(&a.password) {
                        copy_to_clipboard(&p);
                        self.flash_copied();
                    }
                }
            }
            Message::CopyAccountBackupCodes(id) => {
                if let Some(a) = self.data.accounts.iter().find(|a| a.id == id) {
                    if let Some(codes) = crate::crypto::decrypt(&a.backup_codes) {
                        copy_to_clipboard(&codes);
                        self.flash_copied();
                    }
                }
            }
            Message::CopyAccountLoginCode(id) => {
                if let Some(a) = self.data.accounts.iter().find(|a| a.id == id) {
                    if let Some(code) = crate::crypto::decrypt(&a.login_code) {
                        copy_to_clipboard(&code);
                        self.flash_copied();
                    }
                }
            }
            Message::AccountTypeNameChanged(v) => self.account_type_inputs.name = v,
            Message::AccountTypeColorChanged(v) => self.account_type_inputs.color = v,
            Message::SaveAccountType => {
                let name = self.account_type_inputs.name.trim().to_string();
                if !name.is_empty() {
                    let now = Utc::now().timestamp();
                    let color = self.account_type_inputs.color.clone();
                    match &self.active_modal {
                        ActiveModal::AccountTypeForm(Some(id)) => {
                            if let Some(t) =
                                self.data.account_types.iter_mut().find(|t| &t.id == id)
                            {
                                t.name = name;
                                t.color = color;
                                t.updated_at = now;
                            }
                        }
                        ActiveModal::AccountTypeForm(None) => {
                            let max_pos = self
                                .data
                                .account_types
                                .iter()
                                .map(|t| t.position)
                                .max()
                                .unwrap_or(0);
                            self.data.account_types.push(AccountType {
                                id: Uuid::new_v4().to_string(),
                                owner_id: self.current_uid(),
                                name,
                                color,
                                position: max_pos + 1000,
                                created_at: now,
                                updated_at: now,
                            });
                        }
                        _ => {}
                    }
                    self.active_modal = ActiveModal::AccountTypes;
                    self.save();
                }
            }
            Message::DeleteAccountType(id) => {
                self.data.account_types.retain(|t| t.id != id);
                for a in self.data.accounts.iter_mut() {
                    if a.type_id == id {
                        a.type_id = String::new();
                        a.updated_at = Utc::now().timestamp();
                    }
                }
                if matches!(self.active_modal, ActiveModal::AccountTypeForm(Some(ref tid)) if *tid == id)
                {
                    self.active_modal = ActiveModal::AccountTypes;
                }
                self.save();
            }
            Message::OpenExternalUrl(url) => {
                let _ = open::that(url);
            }

            // Performance: debounce save + reindex nền
            Message::SaveDebounceElapsed => {
                self.save_debounce_armed = false;
                if self.pending_save {
                    self.pending_save = false;
                    // Clone data tại đây (1 lần/burst) thay vì mỗi mutation.
                    self.pending_turso_data = Some(self.data.clone());
                }
            }
            Message::SearchReindexed(engine) => {
                self.search_engine = engine;
                self.search_running = false;
            }
            Message::ShowMoreListCards(list_id) => {
                *self.list_card_limits.entry(list_id).or_insert(100) += 100;
            }

            // Attachments (Catbox uploads)
            Message::PickAttachments(target) => {
                return Task::perform(
                    crate::attachments::pick_image_files(),
                    move |files| {
                        let t = target.clone();
                        Message::AttachmentsPicked(t, files)
                    },
                );
            }
            Message::AttachmentsPicked(target, files) => {
                if files.is_empty() {
                    return Task::none();
                }
                let owner_id = self.current_uid();
        let mut tasks = Vec::new();

        if self.restore_board_scroll {
            self.restore_board_scroll = false;
            tasks.push(iced::widget::scrollable::scroll_to(
                iced::widget::scrollable::Id::new("board_scroll"),
                iced::widget::scrollable::AbsoluteOffset {
                    x: self.board_scroll_offset,
                    y: 0.0,
                },
            ));
        }
                for file in files {
                    let upload_id = Uuid::new_v4().to_string();
                    self.pending_uploads.push(PendingUpload {
                        id: upload_id.clone(),
                        target: target.clone(),
                        file_name: file.file_name.clone(),
                    });
                    let t = target.clone();
                    let oid = owner_id.clone();
                    let uid = upload_id.clone();
                    tasks.push(Task::perform(
                        crate::attachments::upload_to_catbox(oid, file),
                        move |res| Message::AttachmentUploaded(t.clone(), uid.clone(), res),
                    ));
                }
                return Task::batch(tasks);
            }
            Message::AttachmentUploaded(target, upload_id, result) => {
                self.pending_uploads.retain(|p| p.id != upload_id);
                match result {
                    Ok(att) => {
                        self.add_attachment_to_target(&target, att);
                    }
                    Err(e) => {
                        self.sync_status = Some(SyncStatus {
                            kind: SyncKind::Danger,
                            text: i18n::trf(
                                self.lang(),
                                "Upload failed: {0}",
                                &[&e],
                            ),
                        });
                    }
                }
            }
            Message::DeleteAttachment(target, att_id) => {
                self.remove_attachment_from_target(&target, &att_id);
            }
            Message::AttachmentImageLoaded(url, result) => {
                match result {
                    Ok(bytes) => {
                        // Chỉ đánh dấu Ready khi bytes giải mã được: iced sẽ bỏ qua
                        // ảnh lỗi và làm lệch layer ảnh (icon modal dính lên board).
                        if image::load_from_memory(&bytes).is_ok() {
                            // Handle là Arc — clone rẻ, iced giữ nguyên texture id.
                            self.attachment_images.insert(
                                url,
                                AttachmentImageState::Ready(
                                    iced::widget::image::Handle::from_bytes(bytes),
                                ),
                            );
                        } else {
                            self.attachment_images
                                .insert(url, AttachmentImageState::Failed);
                        }
                    }
                    Err(_) => {
                        self.attachment_images
                            .insert(url, AttachmentImageState::Failed);
                    }
                }
            }
            Message::UrlAttachmentChanged(v) => {
                self.url_attachment_input = v;
            }
            Message::SetUrlAttachmentTarget(t) => {
                self.url_attachment_target = t;
                self.url_attachment_input.clear();
            }
            Message::AddUrlAttachment => {
                let Some(target) = self.url_attachment_target.take() else {
                    return Task::none();
                };
                let url = self.url_attachment_input.trim().to_string();
                self.url_attachment_input.clear();
                let Some(url) = sanitize_http_url(&url) else {
                    self.sync_status = Some(SyncStatus {
                        kind: SyncKind::Danger,
                        text: i18n::tr(self.lang(), "Invalid URL (e.g. https://iced.rs)"),
                    });
                    return Task::none();
                };
                let owner_id = self.current_uid();
                let att = crate::attachments::make_url_attachment(owner_id, url.clone());
                let att_id = att.id.clone();
                self.add_attachment_to_target(&target, att);
                return Task::perform(
                    crate::attachments::fetch_og_metadata(url),
                    move |res| Message::AttachmentOgFetched(att_id.clone(), res),
                );
            }
            Message::AttachmentOgFetched(att_id, result) => {
                if let Ok(og) = result {
                    let mut updated = false;
                    for card in &mut self.data.cards {
                        for att in &mut card.attachments {
                            if att.id == att_id {
                                att.og_cache = Some(og.clone());
                                att.updated_at = Utc::now().timestamp();
                                updated = true;
                            }
                        }
                    }
                    for note in &mut self.data.notes {
                        for att in &mut note.attachments {
                            if att.id == att_id {
                                att.og_cache = Some(og.clone());
                                att.updated_at = Utc::now().timestamp();
                                updated = true;
                            }
                        }
                    }
                    for att in &mut self.account_inputs.attachments {
                        if att.id == att_id {
                            att.og_cache = Some(og.clone());
                            att.updated_at = Utc::now().timestamp();
                            updated = true;
                        }
                    }
                    for att in &mut self.contact_inputs.attachments {
                        if att.id == att_id {
                            att.og_cache = Some(og.clone());
                            att.updated_at = Utc::now().timestamp();
                            updated = true;
                        }
                    }
                    for att in &mut self.bm_attachments {
                        if att.id == att_id {
                            att.og_cache = Some(og.clone());
                            att.updated_at = Utc::now().timestamp();
                            updated = true;
                        }
                    }
                    if updated {
                        self.attachments_dirty = true;
                        self.save();
                    }
                }
            }
            Message::OpenAttachmentViewer(target, atts, idx) => {
                if !atts.is_empty() {
                    self.lightbox = Some(LightboxState {
                        index: idx.min(atts.len() - 1),
                        attachments: atts,
                        target,
                    });
                }
            }
            Message::DeleteViewerAttachment => {
                let current = self.lightbox.as_ref().and_then(|lb| {
                    lb.attachments
                        .get(lb.index)
                        .map(|a| (lb.target.clone(), a.id.clone()))
                });
                if let Some((target, att_id)) = current {
                    self.remove_attachment_from_target(&target, &att_id);
                    // Cập nhật snapshot trong lightbox: bỏ ảnh vừa xóa,
                    // đóng lightbox nếu không còn ảnh nào.
                    if let Some(lb) = &mut self.lightbox {
                        lb.attachments.remove(lb.index);
                        if lb.attachments.is_empty() {
                            self.lightbox = None;
                        } else {
                            lb.index = lb.index.min(lb.attachments.len() - 1);
                        }
                    }
                }
            }
            Message::AttachmentViewerPrev => {
                if let Some(lb) = &mut self.lightbox {
                    let n = lb.attachments.len();
                    if n > 0 {
                        lb.index = (lb.index + n - 1) % n;
                    }
                }
            }
            Message::AttachmentViewerNext => {
                if let Some(lb) = &mut self.lightbox {
                    let n = lb.attachments.len();
                    if n > 0 {
                        lb.index = (lb.index + 1) % n;
                    }
                }
            }
            Message::CloseAttachmentViewer => self.lightbox = None,
            Message::AttachmentViewerInteract | Message::ModalInteract => {}
        }
        let mut tasks = Vec::new();

        // Debounce save_to_turso: gom burst mutation (gõ phím, kéo thả) thành
        // 1 lần clone+serialize+push sau 400ms yên tĩnh, thay vì mỗi message.
        if self.pending_save && !self.save_debounce_armed {
            self.save_debounce_armed = true;
            tasks.push(Task::perform(
                async {
                    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                },
                |_| Message::SaveDebounceElapsed,
            ));
        }
        if let Some(data) = self.pending_turso_data.take() {
            self.sync_busy = true;
            self.sync_status = Some(SyncStatus {
                kind: SyncKind::Warning,
                text: i18n::tr(self.lang(), "Saving changes…"),
            });
            tasks.push(Task::perform(
                storage::save_to_turso(data),
                Message::TursoSaved,
            ));
        }

        // Reindex tantivy trên thread nền — trước đây rebuild toàn bộ index
        // đồng bộ trên UI thread sau mỗi mutation.
        if self.search_dirty && !self.search_running && !self.drag_active {
            self.search_running = true;
            // Clear ngay khi spawn — mutation trong lúc reindex sẽ set lại
            // dirty qua save() và trigger thêm một lượt sau.
            self.search_dirty = false;
            let data = self.data.clone();
            tasks.push(Task::perform(
                async move {
                    let mut engine = SearchEngine::new();
                    engine.reindex(&data);
                    SharedSearchEngine::new(engine)
                },
                Message::SearchReindexed,
            ));
        }

        tasks.push(self.ensure_attachment_images_loaded());
        Task::batch(tasks)
    }

    pub fn filtered_cards(&self) -> Vec<&BoardCard> {
        let q = self.filters.query.trim();
        let results = if q.is_empty() {
            None
        } else {
            Some(self.search_engine.search(q))
        };
        // Set list archived một lần thay vì scan lists cho mỗi card mỗi frame.
        let archived_lists: std::collections::HashSet<&str> = self
            .data
            .lists
            .iter()
            .filter(|l| l.archived)
            .map(|l| l.id.as_str())
            .collect();
        self.data
            .cards
            .iter()
            .filter(|c| {
                if c.board_id != self.active_board_id {
                    return false;
                }
                if self.show_archived {
                    // Show archived cards (and cards in archived lists).
                    if !c.archived && !archived_lists.contains(c.list_id.as_str()) {
                        return false;
                    }
                } else {
                    if c.archived {
                        return false;
                    }
                    // Cards inside an archived list are hidden along with it.
                    if archived_lists.contains(c.list_id.as_str()) {
                        return false;
                    }
                }
                if let Some(r) = &results {
                    if !r.cards.contains(&c.id) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    pub fn view(&self) -> Element<'_, Message> {
        theme::set_dark(self.data.dark_mode);

        if self.data.user.is_none() {
            let auth = views::auth_gate::view(self);
            // macOS transparent titlebar: slim drag strip under the traffic
            // lights so the window stays draggable on the sign-in screen.
            #[cfg(target_os = "macos")]
            let auth = {
                let drag_overlay = container(
                    row![
                        iced::widget::horizontal_space().width(Length::Fixed(84.0)),
                        mouse_area(
                            container(text(" "))
                                .width(Length::Fill)
                                .height(Length::Fixed(28.0)),
                        )
                        .on_press(Message::TitlebarDrag),
                    ]
                    .width(Length::Fill)
                    .height(Length::Fixed(28.0)),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(Alignment::Start);
                stack![auth, drag_overlay]
            };
            return column![self.view_titlebar(), auth]
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        }

        {
            let header = self.view_header();

            let main_content: Element<'_, Message> = match self.active_section {
                WorkspaceSection::Kanban => match self.view_mode {
                    ViewMode::Board => views::kanban_board::view(self),
                    ViewMode::Calendar => views::calendar_view::view(self),
                },
                WorkspaceSection::Bookmarks => views::bookmark_manager::view(self),
                WorkspaceSection::Notes => views::notes_view::view(self),
                WorkspaceSection::Projects => views::projects_view::view(self),
                WorkspaceSection::Contacts => views::contacts_view::view(self),
                WorkspaceSection::Accounts => views::accounts_view::view(self),
            };

            let status_bar = self.view_status_bar();
            let base = container(
                column![header, main_content, status_bar]
                    .width(Length::Fill)
                    .height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::app_background);

            let mut el: Element<'_, Message> = base.into();
            if !matches!(self.active_modal, ActiveModal::None) {
                el = stack![el, views::modals::view(self)]
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into();
            }
            // Lightbox luôn nổi trên cùng — kể cả khi đang mở modal card/note.
            if self.lightbox.is_some() {
                el = stack![el, views::lightbox::view(self)]
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into();
            }
            return el;
        }
    }

    /// Custom titlebar - only for Windows with custom controls.
    #[cfg(target_os = "windows")]
    fn view_titlebar(&self) -> Element<'_, Message> {
        // Windows: custom window controls (minimize, maximize, close)
        let close_btn = button(text("✕").size(14))
            .padding([0, 12])
            .height(Length::Fixed(30.0))
            .style(move |_theme, _status| button::Style {
                background: Some(iced::Background::Color(Color::from_rgba8(232, 17, 35, 1.0))),
                text_color: Color::WHITE,
                border: iced::Border::default(),
                ..Default::default()
            })
            .on_press(Message::CloseWindow);

        let maximize_btn = button(text("□").size(12))
            .padding([0, 12])
            .height(Length::Fixed(30.0))
            .style(move |_theme, _status| button::Style {
                background: Some(iced::Background::Color(if theme::is_dark() {
                    Color::from_rgba8(50, 50, 50, 1.0)
                } else {
                    Color::from_rgba8(240, 240, 240, 1.0)
                })),
                text_color: theme::text_primary(),
                border: iced::Border::default(),
                ..Default::default()
            })
            .on_press(Message::MaximizeWindow);

        let minimize_btn = button(text("─").size(12))
            .padding([0, 12])
            .height(Length::Fixed(30.0))
            .style(move |_theme, _status| button::Style {
                background: Some(iced::Background::Color(if theme::is_dark() {
                    Color::from_rgba8(50, 50, 50, 1.0)
                } else {
                    Color::from_rgba8(240, 240, 240, 1.0)
                })),
                text_color: theme::text_primary(),
                border: iced::Border::default(),
                ..Default::default()
            })
            .on_press(Message::MinimizeWindow);

        let window_controls = row![minimize_btn, maximize_btn, close_btn]
            .align_y(Alignment::Center);

        container(window_controls)
            .width(Length::Fill)
            .height(Length::Fixed(30.0))
            .align_x(Alignment::End)
            .into()
    }

    /// Custom titlebar - only for Windows with custom controls.
    #[cfg(not(target_os = "windows"))]
    fn view_titlebar(&self) -> Element<'_, Message> {
        // Other platforms: empty container (use native titlebar)
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fixed(0.0))
            .into()
    }

    fn nav_pill<'a>(
        &self,
        icon: iced::widget::svg::Svg<'static>,
        label: String,
        active: bool,
        msg: Message,
    ) -> Element<'a, Message> {
        button(
            row![icon, text(label).size(13)]
                .spacing(7)
                .align_y(Alignment::Center),
        )
        .style(theme::nav_button(active))
        .padding([7, 13])
        .on_press(msg)
        .into()
    }

    fn view_header(&self) -> Element<'_, Message> {

        let lang = self.lang();
        let brand = row![
            crate::icons::app_logo(30.0),
            column![
                text("Boardmark").size(16).color(theme::text_primary()),
                text(i18n::tr(lang, "Workspace"))
                    .size(10)
                    .color(theme::text_muted()),
            ]
            .spacing(1),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let nav_kanban = self.nav_pill(
            crate::icons::kanban(
                15.0,
                if self.active_section == WorkspaceSection::Kanban {
                    theme::accent_text()
                } else {
                    theme::text_secondary()
                },
            ),
            i18n::tr(lang, "Kanban"),
            self.active_section == WorkspaceSection::Kanban,
            Message::SwitchSection(WorkspaceSection::Kanban),
        );

        let nav_bookmarks = self.nav_pill(
            crate::icons::bookmark(
                15.0,
                if self.active_section == WorkspaceSection::Bookmarks {
                    theme::accent_text()
                } else {
                    theme::text_secondary()
                },
            ),
            i18n::tr(lang, "Bookmarks"),
            self.active_section == WorkspaceSection::Bookmarks,
            Message::SwitchSection(WorkspaceSection::Bookmarks),
        );

        let nav_notes = self.nav_pill(
            crate::icons::note(
                15.0,
                if self.active_section == WorkspaceSection::Notes {
                    theme::accent_text()
                } else {
                    theme::text_secondary()
                },
            ),
            i18n::tr(lang, "Notes"),
            self.active_section == WorkspaceSection::Notes,
            Message::SwitchSection(WorkspaceSection::Notes),
        );

        let nav_projects = self.nav_pill(
            crate::icons::folder(
                15.0,
                if self.active_section == WorkspaceSection::Projects {
                    theme::accent_text()
                } else {
                    theme::text_secondary()
                },
            ),
            i18n::tr(lang, "Projects"),
            self.active_section == WorkspaceSection::Projects,
            Message::SwitchSection(WorkspaceSection::Projects),
        );

        let nav_contacts = self.nav_pill(
            crate::icons::users(
                15.0,
                if self.active_section == WorkspaceSection::Contacts {
                    theme::accent_text()
                } else {
                    theme::text_secondary()
                },
            ),
            i18n::tr(lang, "Contacts"),
            self.active_section == WorkspaceSection::Contacts,
            Message::SwitchSection(WorkspaceSection::Contacts),
        );

        let nav_accounts = self.nav_pill(
            crate::icons::key(
                15.0,
                if self.active_section == WorkspaceSection::Accounts {
                    theme::accent_text()
                } else {
                    theme::text_secondary()
                },
            ),
            i18n::tr(lang, "Accounts"),
            self.active_section == WorkspaceSection::Accounts,
            Message::SwitchSection(WorkspaceSection::Accounts),
        );

        let cmd_btn = button(
            row![
                crate::icons::command(14.0, theme::text_secondary()),
                text(i18n::tr(lang, "Search")).size(12).color(theme::text_secondary()),
                text("⌘K").size(11).color(theme::text_muted()),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::nav_button(false))
        .padding([6, 12])
        .on_press(Message::OpenModal(ActiveModal::CommandPalette));

        let user_name = self.current_user_name();
        let avatar = crate::avatar::avatar(&user_name, 30.0);
        let user_chip = container(
            row![avatar, text(user_name).size(13).color(theme::text_primary())]
                .spacing(9)
                .align_y(Alignment::Center),
        )
        .padding([5, 10])
        .style(theme::glass_card);

        let theme_icon = if self.data.dark_mode {
            crate::icons::sun(15.0, theme::text_secondary())
        } else {
            crate::icons::moon(15.0, theme::text_secondary())
        };
        let theme_btn = button(theme_icon)
            .style(theme::nav_button(false))
            .padding(9)
            .on_press(Message::ToggleTheme);

        let lang_btn = button(
            text(lang.code().to_uppercase())
                .size(11)
                .color(theme::text_secondary()),
        )
        .style(theme::nav_button(false))
        .padding([6, 10])
        .on_press(Message::SetLanguage(lang.other().code().to_string()));

        let signout_btn = button(crate::icons::logout(15.0, theme::text_secondary()))
            .style(theme::nav_button(false))
            .padding(9)
            .on_press(Message::SignOut);

        // Brand/logo click navigates back to the Kanban board.
        let brand_btn = button(brand)
            .style(theme::ghost_button)
            .padding([4, 8])
            .on_press(Message::SwitchSection(WorkspaceSection::Kanban));
        let drag_space = mouse_area(iced::widget::horizontal_space())
            .on_press(Message::TitlebarDrag);
        // Drag regions: top strip (clear of the macOS traffic lights) +
        // flexible middle space. Brand/logo is a button -> Kanban section.
        let drag_top = row![
            iced::widget::horizontal_space().width(Length::Fixed(84.0)),
            mouse_area(
                container(text(" "))
                    .width(Length::Fill)
                    .height(Length::Fixed(28.0)),
            )
            .on_press(Message::TitlebarDrag),
        ]
        .width(Length::Fill)
        .height(Length::Fixed(28.0));

        let controls = row![
            brand_btn,
            nav_kanban,
            nav_bookmarks,
            nav_notes,
            nav_projects,
            nav_contacts,
            nav_accounts,
            drag_space,
            cmd_btn,
            user_chip,
            lang_btn,
            theme_btn,
            signout_btn,
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .padding([8, 20]);

        let bar = column![drag_top, controls]
            .spacing(0)
            .align_x(Alignment::Start)
            .width(Length::Fill);

        container(bar)
            .width(Length::Fill)
            .style(theme::header_bar)
            .into()
    }

    fn view_status_bar(&self) -> Element<'_, Message> {
        let color = match &self.sync_status {
            Some(s) => match s.kind {
                SyncKind::Danger => theme::danger(),
                SyncKind::Warning => theme::warning(),
                SyncKind::Info => theme::success(),
            },
            None => theme::text_muted(),
        };
        let label = self.sync_status.as_ref().map(|s| s.text.clone()).unwrap_or_else(|| {
            i18n::tr(self.lang(), "Turso: not synced yet")
        });

        let sync_btn = button(
            text(i18n::tr(self.lang(), "Sync now"))
                .size(12)
                .color(theme::accent_text()),
        )
        .style(theme::ghost_button)
        .padding([4, 12])
        .on_press(Message::SyncNow);

        let bar = row![
            text("●").size(10).color(color),
            text(label).size(12).color(theme::text_secondary()),
            iced::widget::horizontal_space(),
            sync_btn,
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .padding([6, 20]);

        container(bar)
            .width(Length::Fill)
            .style(theme::status_bar)
            .into()
    }
}

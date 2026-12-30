//! Lightweight i18n: English strings double as keys; `tr` returns the
//! Vietnamese translation when `lang == Vi`, otherwise the key itself.

use chrono::Datelike;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Vi,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Vi => "vi",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s {
            "vi" => Lang::Vi,
            _ => Lang::En,
        }
    }

    pub fn other(self) -> Self {
        match self {
            Lang::En => Lang::Vi,
            Lang::Vi => Lang::En,
        }
    }
}

/// Translate a key. English returns the key unchanged.
pub fn tr(lang: Lang, key: &str) -> String {
    if lang == Lang::En {
        return key.to_string();
    }
    vi(key).unwrap_or(key).to_string()
}

/// Translate + substitute `{0}`, `{1}`, ... placeholders.
pub fn trf(lang: Lang, key: &str, args: &[&str]) -> String {
    let mut s = tr(lang, key);
    for (i, arg) in args.iter().enumerate() {
        s = s.replace(&format!("{{{}}}", i), arg);
    }
    s
}

fn vi(key: &str) -> Option<&'static str> {
    Some(match key {
        // ---- Header / nav ----
        "Workspace" => "Không gian làm việc",
        "Bookmarks" => "Dấu trang",
        "Notes" => "Ghi chú",
        "Projects" => "Dự án",
        "Search" => "Tìm nhanh",
        "Sync now" => "Đồng bộ ngay",
        "Turso: not synced yet" => "Turso: chưa đồng bộ",
        "Synced with Turso" => "Đã đồng bộ Turso",
        "Couldn't load from Turso: {0}" => "Không tải được từ Turso: {0}",
        "Synced · {0} ({1} changes, {2} deleted)" => {
            "Đã đồng bộ · {0} ({1} thay đổi, {2} xoá)"
        }
        "Sync error: {0}" => "Lỗi đồng bộ: {0}",
        "Saving changes…" => "Đang lưu thay đổi…",
        "Saving changes… (long)" => "Đang lưu thay đổi…",

        // ---- Auth gate ----
        "Kanban, Bookmarks," => "Kanban, Dấu trang,",
        "Notes & Calendar." => "Ghi chú & Lịch biểu.",
        "All in one beautiful, fast native workspace."
        | "Kanban, bookmarks, notes & calendar — all in one beautiful, fast native workspace." => {
            "Tất cả trong một không gian làm việc native, đẹp và nhanh."
        }
        "Welcome back" => "Chào mừng trở lại",
        "Sign in to continue to your workspace." => {
            "Đăng nhập để tiếp tục không gian làm việc của bạn."
        }
        "Display name" => "Tên hiển thị",
        "Enter your name..." => "Nhập tên của bạn...",
        "Enter workspace" => "Vào không gian làm việc",
        "Data is stored locally and synced via Turso." => {
            "Dữ liệu được lưu cục bộ và đồng bộ qua Turso."
        }

        // ---- Kanban board ----
        "Kanban board" => "Bảng Kanban",
        "Search cards..." => "Tìm thẻ...",
        "Board" => "Bảng",
        "Customize" => "Tùy chỉnh",
        "{0} open cards" => "{0} thẻ đang mở",
        "Card title..." => "Nhập tiêu đề thẻ...",
        "Add card" => "Thêm thẻ",
        "Cancel" => "Hủy",
        "List name..." => "Tên danh sách...",
        "Add list" => "Thêm danh sách",
        "Edit list" => "Sửa danh sách",
        "List name" => "Tên danh sách",
        "List not found" => "Không tìm thấy danh sách",
        "Delete list" => "Xóa danh sách",
        "WIP limit (0 = no limit)" => "Giới hạn WIP (0 = không giới hạn)",
        "Archived lists" => "Danh sách đã lưu trữ",
        "No archived items." => "Chưa có mục nào được lưu trữ.",

        // ---- Priority ----
        "Urgent" => "Khẩn cấp",
        "High" => "Cao",
        "Medium" => "Trung bình",
        "Low" => "Thấp",

        // ---- Labels ----
        "Design" => "Thiết kế",
        "Engineering" => "Kỹ thuật",
        "Product" => "Sản phẩm",
        "Content" => "Nội dung",
        "Customer" => "Khách hàng",
        "QA" => "Kiểm thử",
        "Research" => "Nghiên cứu",
        "Launch" => "Ra mắt",

        // ---- Cover colors ----
        "No cover" => "Không màu bìa",
        "Cobalt blue" => "Xanh coban",
        "Teal" => "Xanh mòng két",
        "Forest green" => "Xanh lục bảo",
        "Amber" => "Vàng hổ phách",
        "Crimson" => "Đỏ hồng trầm",
        "Slate gray" => "Xám đá phiến",

        // ---- Backgrounds ----
        "Mountain mist" => "Sương núi",
        "Sea horizon" => "Chân trời biển",
        "Stone geometry" => "Đá kiến trúc",
        "Sage shadow" => "Bóng lá xô thơm",
        "Deep ink" => "Xanh mực trầm",
        "Ocean blue" => "Xanh đại dương",
        "Pine forest" => "Rừng thông",
        "Minimal paper" => "Giấy sáng tối giản",
        "Cool steel" => "Xám thép lạnh",
        "Custom image…" => "Ảnh tùy chỉnh…",
        "Custom image" => "Ảnh tùy chỉnh",

        // ---- Bookmarks ----
        "Search bookmarks, URLs, tags..." => "Tìm kiếm dấu trang, URL, thẻ...",
        "Newest" => "Mới nhất",
        "Oldest" => "Cũ nhất",
        "Title A-Z" => "Tên A-Z",
        "Domain" => "Tên miền",
        "Save bookmark" => "Lưu dấu trang",
        "No bookmarks in this section." => "Chưa có dấu trang nào trong mục này.",
        "Collections & filters" => "Bộ sưu tập & mục lọc",
        "All" => "Tất cả",
        "Favorites" => "Yêu thích",
        "Unsorted" => "Chưa phân loại",
        "Archived" => "Lưu trữ",
        "Collections" => "Bộ sưu tập",
        "Open link" => "Mở liên kết",
        "Edit" => "Sửa",
        "Preview" => "Xem trước",
        "Archive" => "Lưu trữ",
        "Restore" => "Khôi phục",
        "Tool / Web" => "Công cụ / Web",
        "Article" => "Bài viết",
        "Video" => "Video",
        "Image" => "Hình ảnh",
        "Document" => "Tài liệu",
        "Just now" => "Vừa xong",

        // ---- Notes ----
        "Note title..." => "Tiêu đề ghi chú...",
        "Pinned" => "Đã ghim",
        "Pin" => "Ghim",
        "Updated: {0}" => "Cập nhật: {0}",
        "Write your note here..." => "Viết nội dung ghi chú của bạn tại đây...",
        "Select a note or create a new one" => "Chọn một ghi chú hoặc tạo ghi chú mới",
        "New note" => "Tạo ghi chú mới",
        "New" => "Mới",
        "Search notes..." => "Tìm ghi chú...",
        "Untitled note" => "Ghi chú không tiêu đề",
        "New note title" => "Ghi chú mới",
        "No content" => "Không có nội dung",

        // ---- Projects ----
        "Attach projects to cards to organize work" => {
            "Gắn dự án vào thẻ để phân loại công việc"
        }
        "Import Trello" => "Import Trello",
        "New project" => "Tạo dự án",
        "{0} cards" => "{0} thẻ",
        "Show {0} more" => "Hiện thêm {0}",
        "No projects yet." => "Chưa có dự án nào.",
        "Create a project to attach to your Kanban cards." => {
            "Tạo dự án để gắn vào các thẻ Kanban của bạn."
        }
        "Create first project" => "Tạo dự án đầu tiên",

        // ---- Calendar ----
        "Calendar" => "Lịch biểu",
        "Month {0} / {1}" => "Tháng {0} / {1}",
        "Prev" => "‹ Trước",
        "Today" => "Hôm nay",
        "Next" => "Sau ›",
        "Back to board" => "Quay lại bảng",

        // ---- Modals: common ----
        "⏎ save · esc close" => "⏎ lưu · esc đóng",
        "Close" => "Đóng",
        "Save" => "Lưu",
        "Save changes" => "Lưu thay đổi",
        "Delete" => "Xóa",
        "Title" => "Tiêu đề",
        "Description" => "Mô tả",
        "Color" => "Màu sắc",

        // ---- Card detail modal ----
        "Card not found" => "Không tìm thấy thẻ",
        "Card details" => "Chi tiết thẻ",
        "Done" => "Đã xong",
        "Mark done" => "Đánh dấu xong",
        "Add a detailed description..." => "Thêm mô tả chi tiết...",
        "Due date (YYYY-MM-DD)" => "Hạn chót (YYYY-MM-DD)",
        "Assignee" => "Người phụ trách",
        "Name..." => "Tên...",
        "Project" => "Dự án",
        "Priority" => "Độ ưu tiên",
        "Labels" => "Nhãn",
        "Manage tags" => "Quản lý nhãn",
        "Tags" => "Nhãn",
        "Tag name" => "Tên nhãn",
        "e.g. Design, Marketing..." => "vd: Thiết kế, Marketing...",
        "Add label" => "Thêm nhãn",
        "Edit label" => "Sửa nhãn",
        "No labels yet." => "Chưa có nhãn nào.",
        "Cover color" => "Màu bìa",
        "Move to list" => "Chuyển sang cột",
        "Move card" => "Chuyển thẻ",
        "No project" => "Không dự án",
        "No results" => "Không có kết quả",
        "Search..." => "Tìm kiếm...",
        "Checklist" => "Danh sách kiểm tra",
        "Add checklist item..." => "Thêm mục kiểm tra...",
        "Add" => "Thêm",
        "Comments" => "Bình luận",
        "Write a comment..." => "Viết bình luận...",
        "Send" => "Gửi",
        "Delete card" => "Xóa thẻ",
        "Archived cards" => "Thẻ đã lưu trữ",
        "No archived cards." => "Chưa có thẻ nào được lưu trữ.",
        "Open details" => "Mở chi tiết",
        "Reopen" => "Mở lại",
        "Open" => "Mở",
        "Favorite" => "Yêu thích",
        "Unfavorite" => "Bỏ yêu thích",
        "Unpin" => "Bỏ ghim",
        "Delete note" => "Xóa ghi chú",
        "Not found" => "Không tìm thấy",

        // ---- Board settings modal ----
        "Board settings" => "Tùy chỉnh bảng",
        "Board name" => "Tên bảng",
        "Board name..." => "Tên bảng...",
        "Board description" => "Mô tả",
        "Board description..." => "Mô tả bảng...",
        "Background" => "Hình nền",

        // ---- Bookmark form modal ----
        "Edit bookmark" => "Chỉnh sửa dấu trang",
        "New bookmark" => "Lưu dấu trang mới",
        "Content type" => "Loại nội dung",
        "Collection" => "Bộ sưu tập",
        "URL (e.g. https://iced.rs)" => "URL (ví dụ: https://iced.rs)",
        "Title..." => "Tiêu đề...",
        "Note / short description..." => "Ghi chú / mô tả ngắn...",
        "Tags (comma separated, e.g. rust, ui)" => {
            "Thẻ (cách nhau bằng dấu phẩy, vd: rust, ui)"
        }

        // ---- Collection modal ----
        "Edit collection" => "Sửa bộ sưu tập",
        "New collection" => "Tạo bộ sưu tập",
        "Collection name" => "Tên bộ sưu tập",
        "Collection name..." => "Tên bộ sưu tập...",
        "Create collection" => "Tạo bộ sưu tập",

        // ---- Project modal ----
        "Edit project" => "Chỉnh sửa dự án",
        "Project name" => "Tên dự án",
        "Project name..." => "Tên dự án...",
        "Project description..." => "Mô tả...",

        // ---- Contacts ----
        "Contacts" => "Danh bạ",
        "Contact" => "Liên hệ",
        "New contact" => "Thêm liên hệ",
        "Edit contact" => "Sửa liên hệ",
        "Save contact" => "Lưu liên hệ",
        "Contact: {0}" => "Liên hệ: {0}",
        "Search contacts..." => "Tìm liên hệ...",
        "No contacts yet." => "Chưa có liên hệ nào.",
        "No contacts match your search." => "Không có liên hệ nào khớp tìm kiếm.",
        "Create first contact" => "Tạo liên hệ đầu tiên",
        "All the ways to reach someone, in one place" => {
            "Mọi cách liên lạc với một người, ở một nơi"
        }
        "Full name" => "Họ và tên",
        "Full name..." => "Họ và tên...",
        "Nickname" => "Biệt danh",
        "Nickname..." => "Biệt danh...",
        "Company" => "Công ty",
        "Company..." => "Tên công ty...",
        "Address" => "Địa chỉ",
        "Address..." => "Địa chỉ...",
        "Phone" => "Điện thoại",
        "Phone number..." => "Số điện thoại...",
        "Facebook" => "Facebook",
        "Facebook username or URL..." => "Username hoặc URL Facebook...",
        "Telegram" => "Telegram",
        "@username..." => "@username...",
        "Zalo" => "Zalo",
        "Phone or @username..." => "Số điện thoại hoặc @username...",
        "WhatsApp" => "WhatsApp",
        "Instagram" => "Instagram",
        "Twitter / X" => "Twitter / X",
        "No contact methods yet." => "Chưa có phương thức liên lạc nào.",
        "No checklist items yet." => "Chưa có mục nào.",
        "Tags (comma separated, e.g. personal, company)" => {
            "Thẻ (cách nhau bằng dấu phẩy, vd: cá nhân, công ty)"
        }
        "Group" => "Nhóm",
        "Family" => "Gia đình",
        "Partner" => "Đối tác",
        "Friend" => "Bạn bè",
        "Other" => "Khác",

        // ---- Accounts ----
        "Accounts" => "Tài khoản",
        "Account" => "Tài khoản",
        "New account" => "Thêm tài khoản",
        "Edit account" => "Sửa tài khoản",
        "Save account" => "Lưu tài khoản",
        "Account types" => "Loại tài khoản",
        "New account type" => "Loại tài khoản mới",
        "Edit account type" => "Sửa loại tài khoản",
        "Type name" => "Tên loại",
        "e.g. Bank, Work, Personal..." => "vd: Ngân hàng, Công việc, Cá nhân...",
        "Basic" => "Thông tin cơ bản",
        "Codes" => "Mã",
        "Security questions" => "Câu hỏi bảo mật",
        "Account name" => "Tên tài khoản",
        "e.g. Gmail, Facebook..." => "vd: Gmail, Facebook...",
        "Username / email" => "Username / email",
        "Login URL" => "URL đăng nhập",
        "App login" => "Ứng dụng đăng nhập",
        "App / extension / device..." => "App / extension / thiết bị...",
        "Password" => "Mật khẩu",
        "Password hint" => "Gợi ý mật khẩu",
        "Hint to remember..." => "Gợi ý để ghi nhớ...",
        "Question 1" => "Câu hỏi 1",
        "e.g. First pet's name" => "vd: Tên thú cưng đầu tiên",
        "Answer 1" => "Câu trả lời 1",
        "Answer..." => "Câu trả lời...",
        "Question 2" => "Câu hỏi 2",
        "e.g. City of birth" => "vd: Quê quán",
        "Answer 2" => "Câu trả lời 2",
        "Question 3" => "Câu hỏi 3",
        "e.g. Mother's maiden name" => "vd: Họ thời con gái của mẹ",
        "Answer 3" => "Câu trả lời 3",
        "Backup codes" => "Mã dự phòng",
        "code1, code2, ..." => "code1, code2, ...",
        "Login code (2FA)" => "Mã đăng nhập (2FA)",
        "TOTP secret or current code" => "TOTP secret hoặc mã hiện tại",
        "Extra notes..." => "Ghi chú thêm...",
        "Type" => "Loại",
        "Manage types" => "Quản lý loại",
        "New type" => "Loại mới",
        "{0} accounts" => "{0} tài khoản",
        "{0} security questions" => "{0} câu hỏi bảo mật",
        "Uncategorized" => "Chưa phân loại",
        "Search accounts..." => "Tìm tài khoản...",
        "No accounts yet." => "Chưa có tài khoản nào.",
        "No accounts match your search." => "Không có tài khoản nào khớp tìm kiếm.",
        "Create first account" => "Tạo tài khoản đầu tiên",
        "All your logins, codes and backup codes in one place" => {
            "Mọi thông tin đăng nhập, mã và backup codes ở một nơi"
        }
        "Copied to clipboard" => "Đã sao chép",
        "Account: {0}" => "Tài khoản: {0}",

        // ---- Command palette ----
        "Quick search" => "Tìm kiếm nhanh",
        "Card: {0}" => "Thẻ: {0}",
        "Bookmark: {0} ({1})" => "Dấu trang: {0} ({1})",
        "Note: {0}" => "Ghi chú: {0}",
        "Project: {0}" => "Dự án: {0}",
        "Type to search cards, bookmarks, notes, projects, contacts, accounts..." => {
            "Gõ để tìm thẻ, dấu trang, ghi chú, dự án, liên hệ, tài khoản..."
        }

        // ---- Trello import ----
        "Import from Trello.com" => "Import từ Trello.com",
        "Lists and cards will be merged into the current Kanban board." => {
            "Danh sách và thẻ sẽ được gộp vào bảng Kanban hiện tại."
        }
        "In Trello, open your board, click Show menu, then Print and export → Export as JSON." => {
            "Trong Trello, mở board, bấm Show menu, rồi Print and export → Export as JSON."
        }
        "Choose JSON file..." => "Chọn file JSON...",

        // ---- Misc ----
        "You" => "Bạn",
        "Invalid URL (e.g. https://iced.rs)" => {
            "URL không hợp lệ (ví dụ: https://iced.rs)"
        }

        // ---- Attachments ----
        "Attachments" => "Tệp đính kèm",
        "Attach image" => "Đính kèm ảnh",
        "Attach URL" => "Đính kèm URL",
        "Add URL" => "Thêm URL",
        "URL (https://...)" => "URL (https://...)",
        "No attachments yet." => "Chưa có tệp đính kèm nào.",
        "Uploading…" => "Đang tải lên…",
        "Upload failed: {0}" => "Tải lên thất bại: {0}",
        "Loading…" => "Đang tải…",
        "Preview unavailable" => "Không xem trước được",
        "Open original" => "Mở ảnh gốc",
        "{0} attachments" => "{0} tệp đính kèm",

        _ => return None,
    })
}

// ---- Localized date / calendar helpers ----

const MONTHS_EN: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August",
    "September", "October", "November", "December",
];
const MONTHS_VI: [&str; 12] = [
    "Tháng 1", "Tháng 2", "Tháng 3", "Tháng 4", "Tháng 5", "Tháng 6",
    "Tháng 7", "Tháng 8", "Tháng 9", "Tháng 10", "Tháng 11", "Tháng 12",
];
const WEEKDAYS_EN: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
const WEEKDAYS_VI: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

pub fn month_name(lang: Lang, month: u32) -> &'static str {
    let idx = (month.saturating_sub(1).min(11)) as usize;
    match lang {
        Lang::En => MONTHS_EN[idx],
        Lang::Vi => MONTHS_VI[idx],
    }
}

pub fn weekday_short(lang: Lang, idx: usize) -> &'static str {
    match lang {
        Lang::En => WEEKDAYS_EN[idx % 7],
        Lang::Vi => WEEKDAYS_VI[idx % 7],
    }
}

/// "5 Jan" (en) / "5 thg 1" (vi)
pub fn format_short_date(lang: Lang, date_str: &str) -> String {
    if date_str.is_empty() {
        return String::new();
    }
    if let Ok(d) = chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        match lang {
            Lang::En => {
                let months = [
                    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                    "Nov", "Dec",
                ];
                format!("{} {}", d.day(), months[(d.month() - 1) as usize])
            }
            Lang::Vi => format!("{} thg {}", d.day(), d.month()),
        }
    } else {
        date_str.to_string()
    }
}

/// Bookmark/note timestamp: "5 Jan" (en) / "5 thg 1" (vi) / "Just now".
pub fn format_relative_date(lang: Lang, ts: i64) -> String {
    if ts <= 0 {
        return tr(lang, "Just now");
    }
    use chrono::{DateTime, Datelike, Local, TimeZone};
    if let Some(dt) = Local.timestamp_opt(ts, 0).single() {
        let dt: DateTime<Local> = dt;
        match lang {
            Lang::En => {
                let months = [
                    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                    "Nov", "Dec",
                ];
                format!("{} {}", dt.day(), months[(dt.month() - 1) as usize])
            }
            Lang::Vi => format!("{} thg {}", dt.day(), dt.month()),
        }
    } else {
        tr(lang, "Just now")
    }
}

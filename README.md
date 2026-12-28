# Boardmark (Rust + Iced)

Ứng dụng desktop quản lý công việc **Kanban**, **Dấu trang (Bookmarks)**, **Dự án** và **Lịch biểu**, được viết bằng **Rust** và thư viện giao diện **Iced**, sử dụng **Turso (libSQL)** theo mô hình **Local Embedded Replica** để đạt tốc độ phản hồi tức thì.

---

## 1. Yêu cầu hệ thống

- **Rust & Cargo** (khuyến nghị bản stable mới nhất):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **macOS / Linux / Windows** có hỗ trợ GPU (Metal / Vulkan / DX12) cho `iced`.

---

## 2. Khai báo Turso Database

Ứng dụng sử dụng **Turso** làm cơ sở dữ liệu chính (đọc/ghi trực tiếp) và lưu cache local trong `workspace.json` để dùng offline.

### Bước 1: Tạo database trên Turso
Nếu chưa có tài khoản/CLI, cài đặt Turso CLI và đăng nhập:
```bash
brew install tursodatabase/tap/turso
turso auth login
```

Tạo một database mới:
```bash
turso db create boardmark
```

Lấy **Database URL** và **Auth Token**:
```bash
turso db show boardmark --url
turso db tokens create boardmark
```

### Bước 2: Cấu hình biến môi trường (`.env`)
Sao chép file mẫu `.env.example` thành `.env` tại thư mục gốc dự án:
```bash
cp .env.example .env
```

Mở `.env` và điền thông tin vừa lấy từ Turso:
```env
TURSO_DATABASE_URL=libsql://<ten-db>-<user>.turso.io
TURSO_AUTH_TOKEN=<token-cua-ban>
```

> **Lưu ý:** Bảng `boardmark_workspace` sẽ được ứng dụng tự động khởi tạo trong lần chạy đầu tiên (`CREATE TABLE IF NOT EXISTS boardmark_workspace ...`). Không cần chạy migration thủ công.

---

## 3. Chạy & Build ứng dụng

Di chuyển vào thư mục dự án:
```bash
cd Boardmark
```

### Chạy ở chế độ phát triển (Development)
```bash
cargo run
```

### Build bản tối ưu (Release)
```bash
cargo build --release
```
File thực thi sẽ nằm tại `target/release/boardmark`.

---

## 4. Dữ liệu cục bộ & Trạng thái cửa sổ

Ứng dụng lưu các file cục bộ trong thư mục dữ liệu chuẩn của hệ điều hành (ví dụ trên macOS là `~/Library/Application Support/app.Boardmark.Boardmark/`):
- `workspace.json`: Cache local của toàn bộ workspace, cập nhật mỗi lần thay đổi và dùng khi chưa kết nối được Turso.
- `workspace_synced.json`: Snapshot của lần đồng bộ thành công gần nhất, dùng để chỉ gửi các mục thay đổi (delta) lên Turso thay vì cả workspace.
- `window_state.json`: Lưu kích thước (tối thiểu `600×400`) và vị trí cửa sổ để khôi phục khi mở lại app.

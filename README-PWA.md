# Boardmark PWA (Cloudflare + Turso)

Progressive Web App cho Boardmark: chạy trên iPad / tablet / mobile / trình duyệt máy tính, dùng chung database Turso với bản desktop và giữ đầy đủ tính năng như desktop.

- Domain production: **https://boardmark.pages.dev** (Cloudflare Pages project `boardmark`).
- Đăng nhập thật bằng **PASETO v4.public** (Ed25519), tài khoản chủ workspace (email + mật khẩu băm PBKDF2-SHA256).

## Kiến trúc

| Thành phần | Vai trò |
| --- | --- |
| `web/` | Ứng dụng React 19 + Vite + TypeScript, PWA (vite-plugin-pwa), cache local bằng IndexedDB. |
| `functions/api/[[path]].ts` | Cloudflare Pages Function — chuyển mọi request `/api/*` vào Hono app. |
| `worker/src/` | Hono API (dùng chung cho Pages Function và Worker độc lập). |
| Turso | Database dùng chung với desktop (`boardmark_items`, đồng bộ delta y hệt `src/storage.rs`). |
| Cloudflare KV (`KV`) | Metadata file R2, chống dò mật khẩu khi login (đếm lần sai theo IP) và cache hash index của AI Search. Session PASETO không lưu trong KV. |
| Cloudflare R2 (`FILES`) | File quan trọng (nút **Important file** trong mục Attachments, tối đa 25 MB, phục vụ tại `/api/files/f/<uuid>`). |
| Catbox.moe | Ảnh thông thường (nút **Attach image**), proxy qua Worker để giữ `BOARDMARK_CATBOX_USERHASH` ở server. |
| Cloudflare AI Search (tùy chọn) | Binding `AI_SEARCH`: index toàn bộ workspace, trả thêm kết quả keyword cho Command Palette qua `/api/search/ai`. Tìm kiếm local (bỏ dấu tiếng Việt, giống desktop) luôn chạy sẵn. |

## Tính năng (tương thích desktop)

- Kanban: nhiều list, kéo thả (chuột kéo cả thẻ; cảm ứng kéo bằng tay nắm), WIP limit, ưu tiên, nhãn, hạn, checklist, comment, ảnh bìa, archive/restore list & thẻ, tìm kiếm, calendar view, import Trello JSON, tùy chỉnh board (tên, mô tả, nền preset, ảnh nền tùy chỉnh lưu R2).
- Bookmarks: collections, yêu thích, unsorted, archived, sắp xếp, tìm kiếm, lightbox ảnh.
- Notes: danh sách + editor, pin, checklist, attachments.
- Projects: màu, tags, liên kết thẻ, import Trello.
- Contacts: nhóm, kênh liên hệ (Facebook, Telegram, Zalo, WhatsApp, Instagram, Twitter/X, phone), link mở trực tiếp.
- Accounts: mã hóa AES-256-GCM (`v1.<nonce>.<ct>`, key = SHA-256 của `BOARDMARK_SECRET_SALT` — **cùng salt với desktop**), giải mã qua `/api/crypto/decrypt` để salt không lộ ra client, ẩn/hiện mật khẩu, copy username/password/backup codes/login code, quản lý loại tài khoản.
- Đăng nhập: email + mật khẩu của chủ workspace, phiên là PASETO v4.public (Ed25519) đặt trong cookie `HttpOnly` 30 ngày; không có đăng ký công khai, không có profile gate.
- Command Palette (`⌘K` / `Ctrl+K`), phím tắt `⌘1…⌘6`, `Esc`.
- Sáng/tối, Tiếng Việt/English: lưu theo thiết bị (`localStorage`), giống desktop.
- Đồng bộ Turso: load/pull/push delta 2 chiều, polling 30 giây, debounce 400 ms khi sửa, nút **Sync now**, tự chuyển sang ghi local khi offline.

## Chạy local

1. `npm install`
2. Tạo `.dev.vars` (đã được `.gitignore`), lấy các biến Turso/crypto từ `.env` của desktop và thêm tài khoản login:

   ```bash
   node scripts/auth-setup.mjs local@boardmark.app boardmark
   ```

   Chép các dòng `OWNER_EMAIL`, `OWNER_PASSWORD_HASH`, `PASETO_SECRET_KEY` vào `.dev.vars` cùng với:

   ```
   TURSO_DATABASE_URL=...
   TURSO_AUTH_TOKEN=...
   BOARDMARK_SECRET_SALT=...
   BOARDMARK_CATBOX_USERHASH=...
   ```

   (Tài khoản local trong `.dev.vars` hiện tại: `local@boardmark.app` / `boardmark` — chỉ dùng để thử ở máy.)

3. `npm run build` (typecheck Worker + web và build PWA vào `web/dist`).
4. `npm run dev:api` → mở http://127.0.0.1:8788 (Wrangler Pages dev, KV/R2 giả lập local, đọc/ghi Turso thật).

Chế độ phát triển giao diện nhanh: chạy `npm run dev:api` (cổng 8788) và `npm run dev` (Vite cổng 5173, proxy `/api` sang 8788).

> Cảnh báo: khi trỏ vào Turso thật, mọi thay đổi trên giao diện sẽ được đồng bộ lên database dùng chung với desktop.

## Triển khai Cloudflare

Cần đăng nhập Wrangler trước: `wrangler login`.

1. KV namespace `BOARDMARK_KV` (id đã điền sẵn trong `wrangler.toml` và `worker/wrangler.toml`). Nếu tạo mới:

   ```bash
   wrangler kv namespace create BOARDMARK_KV
   ```

   Dán `id` vào `wrangler.toml` (và `worker/wrangler.toml` nếu dùng Worker độc lập), thay `REPLACE_WITH_KV_NAMESPACE_ID`.

2. R2 bucket `boardmark-files` (đã tạo trên tài khoản production). Nếu tạo mới:

   ```bash
   wrangler r2 bucket create boardmark-files
   ```

3. Build và tạo/chọn Pages project (tên `boardmark` → URL `https://boardmark.pages.dev`):

   ```bash
   npm run build
   wrangler pages project create boardmark --production-branch main
   wrangler pages deploy
   ```

   (Cấu hình `pages_build_output_dir = "web/dist"` và `name = "boardmark"` đã có trong `wrangler.toml`; `npm run deploy` chạy build + deploy.)

4. Tạo thông tin đăng nhập production và đặt secrets (nhập giá trị khi được hỏi):

   ```bash
   node scripts/auth-setup.mjs ban@example.com 'mat-khau-manh-cta-ban'
   ```

   Lệnh in ra `OWNER_EMAIL`, `OWNER_PASSWORD_HASH`, `PASETO_SECRET_KEY` (khóa ký Ed25519, base64url 32 byte). Mật khẩu gốc không được lưu ở đâu cả. Sau đó:

   ```bash
   wrangler pages secret put TURSO_DATABASE_URL
   wrangler pages secret put TURSO_AUTH_TOKEN
   wrangler pages secret put BOARDMARK_SECRET_SALT
   wrangler pages secret put BOARDMARK_CATBOX_USERHASH
   wrangler pages secret put OWNER_EMAIL
   wrangler pages secret put OWNER_PASSWORD_HASH
   wrangler pages secret put PASETO_SECRET_KEY
   ```

   `BOARDMARK_SECRET_SALT` phải **giống hệt** desktop để giải mã được mật khẩu tài khoản cũ.

### Đổi email / mật khẩu đăng nhập

- Trong ứng dụng: bấm vào tên người dùng ở góc phải (trên mobile: menu → **Cài đặt tài khoản**) → mục **Account settings**.
- **Đổi email**: nhập email mới và mật khẩu hiện tại → `POST /api/auth/change-email`. Phiên được cấp lại cho email mới; token cũ (email cũ) hết hiệu lực.
- **Đổi mật khẩu**: nhập mật khẩu hiện tại, mật khẩu mới (ít nhất 8 ký tự) và xác nhận → `POST /api/auth/change-password`. Mật khẩu băm lại bằng PBKDF2-SHA256; mọi token cấp trước đó bị từ chối (đăng xuất các thiết bị khác), phiên hiện tại được cấp lại.
- Giá trị mới lưu trong Cloudflare KV (khóa `auth:owner:v1`), **ưu tiên hơn** secret `OWNER_EMAIL` / `OWNER_PASSWORD_HASH`. Nếu xóa khóa này trong KV, ứng dụng quay về dùng secret ban đầu. Mật khẩu gốc không bao giờ được lưu.

### Đăng nhập PASETO (v4.public)

- `POST /api/auth/login` nhận `{ email, password }`, so email không phân biệt hoa thường và kiểm mật khẩu bằng PBKDF2-SHA256 (100.000 vòng — giới hạn tối đa của Cloudflare Workers, salt ngẫu nhiên 16 byte; lưu dạng `pbkdf2-sha256$<iterations>$<salt>$<hash>`).
- Thành công: ký PASETO v4.public (Ed25519, claims `iss=boardmark`, `sub=<email>`, `iat`, `exp`, `jti` theo RFC 3339, hạn 30 ngày) và đặt cookie `bm_session` (`HttpOnly`, `SameSite=Lax`, `Secure` trên HTTPS, `Path=/`, `Max-Age=30 ngày`).
- Các API cần đăng nhập kiểm chữ ký PASETO mỗi request, không tra KV (stateless). Token sai/hết hạn/sai `iss` trả 401; client tự quay về màn hình đăng nhập.
- `POST /api/auth/logout` xóa cookie. Muốn thu hồi **tất cả** token ngay lập tức: tạo `PASETO_SECRET_KEY` mới (`node scripts/auth-setup.mjs --key`) và cập nhật secret.
- Chống dò mật khẩu: quá 10 lần sai trong 15 phút từ cùng IP sẽ bị trả 429 (đếm trong KV).
- Thiếu secret cấu hình → `/api/auth/login` trả 503 kèm tên secret cần đặt.

5. (Tùy chọn) Bật Cloudflare AI Search: trong dashboard Cloudflare tạo AI Search namespace (mặc định `default`), sau đó bỏ comment trong `wrangler.toml`:

   ```toml
   [[ai_search_namespaces]]
   binding = "AI_SEARCH"
   namespace = "default"
   ```

   deploy lại. Khi binding có, API tự index workspace (sau mỗi lần sync) và Command Palette hiển thị thêm mục **Cloudflare AI Search** (kết quả keyword BM25, gộp với kết quả local).

6. (Tùy chọn) Dùng Worker độc lập: `wrangler deploy -c worker/wrangler.toml`, đặt secrets bằng `wrangler secret put` trong `worker/`, rồi trỏ Vite/proxy hoặc Pages route tới Worker đó.

## Cài PWA lên iPad / iPhone / Android

- Mở URL `https://boardmark.pages.dev` bằng Safari (iOS/iPadOS) hoặc Chrome (Android).
- iOS/iPadOS: **Chia sẻ → Thêm vào MH chính** (Add to Home Screen). Android: **Cài đặt ứng dụng**.
- PWA chạy toàn màn hình (`display: standalone`), có service worker cache vỏ ứng dụng + ảnh đính kèm (Catbox, `/api/files/*`). Dữ liệu cần mạng cho lần tải đầu, sau đó đọc/ghi local và tự đồng bộ khi có mạng.

## Ghi chú kỹ thuật

- Mã nguồn desktop (`src-tauri`, `src/`) không bị thay đổi.
- API: `/api/health`, `/api/auth/{me,login,logout}` (PASETO v4.public), `/api/sync/{load,save}`, `/api/crypto/{encrypt,decrypt}`, `/api/attachments/catbox`, `/api/files` (POST, DELETE) + `/api/files/f/<uuid>` (GET/HEAD công khai), `/api/search/ai?q=`.
- Mã nguồn PASETO: `worker/src/paseto.ts` (Ed25519 bằng `@noble/ed25519`, PAE đúng spec v4; đã đối chiếu hai chiều với thư viện `paseto` của panva). Băm mật khẩu: `worker/src/auth.ts`. Script tạo tài khoản: `scripts/auth-setup.mjs`.
- File R2 có URL công khai theo UUID khó đoán để thẻ `<img>`/link tải được mà không cần cookie; xóa file qua nút xóa attachment sẽ gọi `DELETE /api/files/f/<uuid>` (best-effort).
- `dark_mode` và `language` là thiết lập theo thiết bị, không ghi vào Turso (giống desktop).

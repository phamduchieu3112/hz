# Tính năng & giới hạn

Trang này cho biết **cái gì đang chạy, cái gì chạy một phần, cái gì chưa có** — để bạn không mất thời gian báo lại những lỗi đã biết.

> **Kiểm chứng trên nhánh `main` (v0.1.9).** Bảng này được cập nhật mỗi lần release.
> Nếu bạn đang dùng bản build cũ hơn, một số dòng có thể đã khác.

## Cách đọc

| Ký hiệu | Nghĩa |
|---|---|
| ✅ | Hoạt động bình thường |
| 🟡 | Hoạt động một phần — có giới hạn được ghi rõ |
| 🐞 | Đã biết lỗi — đang có issue theo dõi |
| ⛔ | Chưa hỗ trợ |
| 🚫 | Không nằm trong kế hoạch |

Cột **Issue** trỏ tới nơi đang theo dõi. Nếu issue đã đóng, tính năng đã được sửa.

---

## Đăng nhập & phiên làm việc

| Tính năng | Trạng thái | Ghi chú | Issue |
|---|---|---|---|
| Đăng nhập bằng mã QR | ✅ | Quét bằng app Zalo trên điện thoại | |
| Đăng nhập bằng số điện thoại + mật khẩu | ✅ | `--phone`, `--pass` | |
| Tự khôi phục phiên từ `session.json` | ✅ | Giữ nguyên phiên khi gặp lỗi mạng / HTTP 404 tạm thời; tự failover qua nhiều host ứng viên | |
| Đăng xuất | ✅ | Chỉ xoá phiên xác thực, giữ nguyên lịch sử cục bộ `zalo_history.db` | |
| Nhiều tài khoản / thư mục dữ liệu riêng | ✅ | Hỗ trợ chuyển đổi đa tài khoản trong GUI, `--data-dir <PATH>`, `--profile <NAME>` hoặc `HZ_DATA_DIR` | |
| Khóa ứng dụng PIN 4 số (App Lock) | ✅ | Khóa nhanh `Ctrl+L`, modal thiết lập nhanh, tự khóa idle/sleep, ẩn thông báo & cách ly cuộc gọi khi khóa | |
| Chặn mở trùng cửa sổ (Single-Instance) | ✅ | Đã hỗ trợ theo thư mục dữ liệu trên Linux/macOS (`PR #182`); Windows (khóa file + sự kiện hiển thị cửa sổ) mới bổ sung, ít được kiểm thử thực tế | |

---

## Nhắn tin & Hẹn giờ

| Tính năng | Trạng thái | Ghi chú | Issue |
|---|---|---|---|
| Gửi/nhận tin nhắn văn bản (1-1 và nhóm) | ✅ | | |
| Trả lời trích dẫn | ✅ | Chuột phải vào bong bóng tin nhắn | |
| Chuyển tiếp tin nhắn | ✅ | | |
| Thả cảm xúc (reaction) | ✅ | Nút thả tim nhanh `❤️` trực tiếp trên thanh hover + bảng emoji đầy đủ | |
| Nhắc tên (`@mention`) chính xác theo UTF-16 | ✅ | Đọc `pos`/`len` UTF-16 từ metadata + kiểm tra ranh giới từ (`@An` != `@Anh`), giữ fallback 5 từ tiếng Việt | |
| Bình chọn nhóm (Group Polls) | ✅ | Hiển thị thẻ bình chọn và bầu chọn trực tiếp trong nhóm | |
| Thu hồi tin nhắn | ✅ | Thu hồi với mọi người & chống thu hồi cục bộ (Anti-Recall) | |
| Xoá tin nhắn phía tôi & Tin nhắn tự xóa | ✅ | Gia cố `VANISH_TOMBSTONE_JSON` không để lộ lại media/text đã hết hạn | |
| Ghim / đánh dấu sao | ✅ | Lưu trữ bền vững trong SQLite, sắp xếp mới nhất trước | |
| Hẹn giờ gửi tin nhắn & Nhắc hẹn | ✅ | Bấm nút `🕒` cạnh ô nhập tin nhắn; hỗ trợ mốc nhanh (`+15m`, `+1h`, `18:00`, `08:00 mai`) và giờ tùy chỉnh | |
| Gửi nhiều ảnh / Album lưới & Giữ tỷ lệ khi tải | ✅ | Gom album 2–3 cột; lưu `media_size` vào SQLite giữ khung đúng tỷ lệ tránh nhảy cuộn | |
| Xem trước tài liệu & In ảnh / Lưu media | ✅ | Xem trước PDF/SVG/DOCX/XLSX/PPTX/CSV (`hayro`, `resvg`, `doc_preview.rs`), in ảnh trực tiếp (`image_print.rs`) & lưu vào thư mục tải tùy chỉnh | |
| Gửi sticker, Twemoji & Open Sans | ✅ | Có kho sticker + `custom_stickers.json` + emoji màu Twemoji (`twemoji72.pack`) & font Open Sans | |
| Dán ảnh trực tiếp (`Ctrl+V` / `Cmd+V`) | ✅ | Đã hỗ trợ trên Windows, macOS và Linux (Clipboard DIB / `vendor/egui-winit`) | |
| Xem trước liên kết (OpenGraph) | ✅ | | |
| Tin nhắn thoại | ⛔ | Chưa ghi âm và gửi được tin nhắn thoại | |
| Chỉnh sửa tin nhắn đã gửi | ⛔ | | |

---

## Hội thoại & lịch sử

| Tính năng | Trạng thái | Ghi chú | Issue |
|---|---|---|---|
| Danh sách hội thoại (bạn bè, nhóm, Cloud của tôi) | ✅ | Tự động thử qua danh sách host dự phòng khi một domain trả 404/lỗi mạng | |
| Tên nhóm và ảnh đại diện nhóm | ✅ | Đồng bộ đầy đủ qua `getAllGroups` + `getGroupInfo` | |
| Quản lý hội thoại (Ghim / Tắt thông báo / Ẩn / Xoá lịch sử) | ✅ | Chuột phải vào hội thoại ở danh sách bên trái | |
| Nhận tin nhắn mới theo thời gian thực | ✅ | Polling trong worker + WebSocket | |
| Tìm kiếm hội thoại & nội dung tin nhắn | ✅ | Tìm không dấu theo tên hội thoại và nội dung tin nhắn trong `zalo_history.db` | |
| Lưu lịch sử cục bộ (SQLite WAL v9) & Quản lý bộ nhớ 3 tầng | ✅ | `accounts/<uin>_history.db` (hợp nhất ID nhóm chuẩn ở schema v9 + sao lưu `.bak-v<old>` trước migrate) + dọn RAM (`mem_compact.rs`) & `storage_manager.rs` | |
| Đồng bộ lịch sử cũ (Dual Sync V2/V1) | ✅ | Sync V2 thuần Rust (`sync_v2_crypto.rs` mặc định, tùy chọn `wasm-zproto`) hỗ trợ khôi phục WS + fallback Android Sync V1 | |
| Nút "Làm mới hội thoại" | ✅ | Làm mới danh sách bạn bè, nhóm, tin nhắn mới và hiển thị rõ trạng thái / lỗi nếu có | |
| Nhập (Migrate) lịch sử từ máy/thư mục khác | ✅ | **Cài đặt → Đồng bộ tin nhắn → Chọn file hoặc thư mục để nhập** (hỗ trợ `.db`/`.sqlite` và `.json`/`.jsonl`) | |

---

## Tự động hoá, REST API & MCP

| Tính năng | Trạng thái | Ghi chú | Issue |
|---|---|---|---|
| Авто-Reply (Tự động trả lời theo từ khóa) | ✅ | Cấu hình trong **Cài đặt → Tiện ích (`autoreply_rules.json`)** | |
| Local HTTP REST API (`127.0.0.1`) | ✅ | Chạy với `--api-port <PORT>` hoặc `HZ_API_PORT`. Từ v0.1.5, cần đặt `HZ_API_TOKEN` và gửi token Bearer. | |
| Model Context Protocol (MCP Server) | ✅ | Chạy `--mcp` (stdio JSON-RPC 2.0) hoặc gọi `POST /api/v1/mcp` để tích hợp Claude Desktop / Cursor / AI Agent | |
| Kịch bản tự động Rhai (`ThreadScript`) & LLM Agent | ✅ | Chạy script Rhai theo từng hội thoại (`src/thread_script.rs`) & TUI LLM Agent loop (`src/agent.rs`, `src/llm.rs`) | |
| Cầu nối 2 chiều Telegram ↔ Zalo | ✅ | Đồng bộ tin nhắn hai chiều giữa Telegram bot và Zalo kèm LRU echo-guard (`src/tg_bridge.rs`) | |

---

## Bạn bè

| Tính năng | Trạng thái | Ghi chú | Issue |
|---|---|---|---|
| Tìm người dùng bằng số điện thoại | ✅ | | |
| Gửi lời mời kết bạn | ✅ | | |
| Chấp nhận / từ chối lời mời | ✅ | | |
| Huỷ lời mời đã gửi | ✅ | | |

---

## Gọi thoại & video

| Tính năng | Trạng thái | Ghi chú | Issue |
|---|---|---|---|
| Gọi thoại 1-1 | 🟡 | Đã có luồng gọi; chất lượng phụ thuộc mạng | |
| Gọi video | 🟡 | Cần `ffmpeg` trong `PATH` để thu và giải mã hình | |
| Gọi nhóm | 🟡 | | |

---

## Giao diện & nền tảng

| Tính năng | Trạng thái | Ghi chú | Issue |
|---|---|---|---|
| Giao diện đồ họa (GUI) | ✅ | `--gui`, mặc định; hỗ trợ kéo co giãn xuống `480×360` và Info Overlay `< 880px` | |
| Giao diện terminal (TUI) | ✅ | `--tui`; tương thích terminal `80×24`, tìm kiếm cho phép nhập `j`/`k`, cuộn Help | |
| Hiệu ứng chuyển động (Animations) | ✅ | Bật/tắt và chỉnh tốc độ (`0.5x–2.0x`) trong **Cài đặt → Giao diện → Hiệu ứng chuyển động** | |
| Chủ đề sáng / tối & Theme JSON tùy chỉnh | ✅ | Chuẩn tương phản WCAG 2.1 AA; hỗ trợ ghi đè bảng màu qua `theme.json` (**Cài đặt → Giao diện**) | |
| Nhập mật khẩu CLI ẩn ký tự (`*`) | ✅ | Ẩn ký tự khi nhập mật khẩu trực tiếp trên terminal (hỗ trợ `--pass-stdin`) | |
| Hiển thị tiếng Việt và tiếng Trung (CJK) | ✅ | Tự nạp font hệ thống đa ngôn ngữ + fallback Noto Sans CJK | |
| Khay hệ thống (System Tray & Close-to-Tray) | 🟡 | Đầy đủ trên Windows (`PR #213`) & Linux X11 (`ksni`, Wayland tự thoát khi đóng `PR #207`); macOS chưa có icon menu bar riêng | |
| Thông báo hệ điều hành & Corner Popup | ✅ | Corner popup tùy chỉnh chỉ bật trên Windows (`PR #208`); Linux/macOS dùng thông báo gốc OS, ẩn nội dung khi khóa PIN4 | |
| Tự động kiểm tra & cập nhật phiên bản mới | ✅ | Kiểm tra qua GitHub Releases & `latest.json` kèm xác thực SHA-256 trước khi cài đặt | |
| Đóng gói đa nền tảng Desktop (Windows / macOS / Linux) | ✅ | `.exe` (setup + portable), `.dmg` (Apple Silicon + Intel + Universal), `.deb`/`.rpm`/`.AppImage`/`.tar.gz` + Legacy `glibc 2.31` | |
| iOS (Sắp có) | 🟡 | Hoạt động dưới dạng phiên phụ (`zpw_type=30`), sẽ phát hành gói `.ipa` trong bản cập nhật tới | |

---

## Báo một lỗi mới

Trước khi mở issue, kiểm tra [trang Đã biết](DA_BIET.md). Nếu chưa có, mở issue kèm:

1. Hệ điều hành và phiên bản (Windows 11, macOS 15, Fedora 41…).
2. Phiên bản app (góc trên bên trái, `Native v…`).
3. Chế độ đang chạy: GUI hay TUI.
4. Bước tái hiện, càng ngắn càng tốt.
5. Log: chạy lại với `--dev` và dán phần lỗi.

Xem [Hướng dẫn sử dụng](HUONG_DAN_SU_DUNG.md) để biết chi tiết các tham số.

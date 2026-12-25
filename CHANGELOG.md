# Changelog

Mọi thay đổi đáng chú ý của Gia Lô được ghi nhận tại tệp này theo chuẩn [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/) và [Semantic Versioning](https://semver.org/).
Xem thêm quy ước tại [ADR 0003 — Chính sách Changelog & Release Notes](docs/adr/0003-changelog-policy.md).

## [Unreleased]

## [0.1.11] - 2026-12-25

### Tính năng mới

- Định dạng từng đoạn tin nhắn bằng thanh Aa (Ctrl+Shift+X), gợi ý emoji, xem danh sách tin ghim và hoàn tác trong 5 giây trước khi xóa hoặc thu hồi.
- Tìm tin nhắn theo từ không dấu bằng FTS5. Tệp tải dở có thể tiếp tục hoặc hủy. Khi lưu tệp, bạn có thể chọn tên và thư mục đích.
- Thêm chủ đề, mẫu trả lời và tiện ích theo tài khoản. Chương trình mở rộng chạy với quyền của người dùng máy tính. Chỉ bật khi bạn tin tưởng nguồn cung cấp.
- Windows có tùy chọn thông báo gốc, trả lời nhanh và huy hiệu chưa đọc. macOS hiển thị số tin chưa đọc trên Dock.
- MCP bổ sung truy vấn tin chưa đọc, đánh dấu đã đọc và gửi tệp trong các thư mục cho phép.

### Cải tiến và sửa lỗi

- Nâng giao diện lên egui 0.38, cải thiện bộ gõ tiếng Việt, xử lý kết nối WebSocket bị treo và dùng proxy HTTP hoặc SOCKS5 của tài khoản.
- Chuyển thu hình sang camera gốc, tránh hiển thị cuộc gọi đi từ thiết bị khác như cuộc gọi đến và giảm trùng thẻ cuộc gọi.
- Linux chọn gói cập nhật theo cách cài đặt. Windows tiếp tục dùng Setup cho bản đã cài và tệp chạy trực tiếp cho bản portable.
- Nâng các thư viện đọc bảng tính, xử lý URL và đồng bộ. Giữ nguyên lịch gửi tin khi nâng cấp.
- Hủy lịch chỉ khi tin còn chờ hoặc đã gửi lỗi. Nút “Gửi ngay” dùng chung hàng đợi để tránh gửi trùng. MCP có thể xem và hủy lịch trong phạm vi hội thoại được cấp.

### Dữ liệu và khôi phục

- Khi mở lần đầu, Gia Lô sao lưu cơ sở dữ liệu phiên bản 9 thành tệp cùng tên có đuôi `.bak-v9` rồi nâng lên phiên bản 10 để tin đã xóa không xuất hiện lại khi đồng bộ.
- Nếu cần quay về 0.1.10, hãy đóng ứng dụng, giữ riêng bộ dữ liệu phiên bản 10 cùng các tệp WAL/SHM, rồi dùng bản sao của tệp `.bak-v9` với tên cơ sở dữ liệu ban đầu. Bản sao chỉ chứa dữ liệu đến thời điểm nâng cấp.

## [0.1.10] - 2026-12-20

### Tính năng mới

- **Tin nhắn thoại (Voice) native (`#285`)**: Hỗ trợ ghi âm kèm thanh mức âm thanh trực tiếp, gửi tin nhắn thoại Off-UI qua `SendVoicePcm`, phát lại có thanh tiến độ, chọn tốc độ (`1x` / `1.5x` / `2x`), và tự động phân loại/phục hồi các bản ghi thoại `f2-voice-aac-dl` bị lưu nhầm là `"Video"` trong SQLite.
- **Lưới album ảnh (Photo Album Mosaic) & chống giật trình xem ảnh (`#280`)**: Gom nhóm album gửi liên tiếp thành lưới 4 cột thu gọn sau ô `+N`, hỗ trợ nút **Tải tất cả** vào thư mục con theo tên hội thoại & thời gian, cuộn nhảy chính xác tới từng ảnh trong album khi mở trích dẫn và bảo vệ texture mới nạp khỏi bị LRU loại sớm (`ResourceLru::insert_until_painted`).
- **Sao chép trực tiếp hình ảnh vào clipboard (`#306`)**: Bổ sung mục **"Sao chép hình ảnh"** và phím tắt **`Ctrl+C`** trong trình xem ảnh, giải mã off-UI và ghi PNG + 32-bit DIB (Windows) / PNG (macOS, Linux).
- **Chuyển đổi ngôn ngữ Tiếng Việt / English (`#261`)**: Bổ sung `src/gui/i18n.rs` lưu lựa chọn ngôn ngữ trong `app_settings.json` và bản địa hóa giao diện chính, Cài đặt, tìm kiếm/bộ lọc, popover đồng bộ và khung soạn tin.
- **Tích hợp desktop Linux & chủ đề hệ thống (`#311`, `#312`, `#313`, `#316`, `#317`, `#323`, `#324`)**: Gửi thông báo D-Bus trực tiếp từ tiến trình ứng dụng để GNOME nhóm đúng theo `hieu.hz.desktop`, hiển thị avatar đã cache trên thông báo Linux, bật `wayland`/`x11` cho `eframe` để gửi đúng `app_id` & `WM_CLASS`, kích hoạt cửa sổ bằng `xdg_activation_v1` từ khay hệ thống, theo dõi sáng/tối hệ thống qua `os_theme`, tắt EGL swap-wait trên Wayland để tránh treo khi thoát, và thoát nhanh khi mất kết nối X server.
- **Video native (capture & ingress fanout/receiver)**: Thêm crate nội bộ `hz-native-video-capture` (đọc chế độ camera native) và mở rộng `hz-native-video-ingress` với `fanout`, `receiver`, `recovery` kèm luồng CI đa nền tảng (`native-video-codec.yml`).

### Sửa lỗi & Cải tiến

- **Zoom trình xem ảnh chuẩn `±25%` mỗi nấc cuộn (`#282`)**: Dùng `raw_scroll_delta.y` kèm bộ tích lũy cho trackpad và reset phần dư tại biên `25%`–`800%`.
- **Hiển thị thông báo khay Windows (`#301`), trạng thái mic cuộc gọi (`#302`), khử nháy Win11 frameless (`#303`) & đồng bộ đã đọc thời gian thực (`#304`)**: Giữ tên/nội dung/avatar trên popup khay Windows (tuân thủ chế độ ẩn khi khóa), sửa cực tính mic `12006`/`12098` (cập nhật `re-notes/08_video_call.md`), chặn `WM_ERASEBKGND`/`WM_NCACTIVATE` và xử lý sự kiện `502`/`504`/`522`/`524` cùng `seenv2`.
- **Thẻ OA & tên người gửi nhóm (`#309`)**: Cố định căn lề thẻ OA/banner hẹp, chặn hiển thị `globalNoisedId` thô và bổ sung `repair_global_sender_identities` trong SQLite.
- **Chẩn đoán lỗi khởi chạy OpenGL & Win32 SEH (`#314`)**: Bổ sung hộp thoại hướng dẫn tiếng Việt khi thiếu OpenGL 2.0+ (`hz.exe` / `hz --tui`), ghi mã ngoại lệ Win32 SEH vào `crash.log` và tăng kích thước stack Windows lên `8 MB`.
- **Kiểm tra bất biến `R13` & hồi quy Win32 DWM (`#293`)**: Bổ sung `R13` giữ feature `wayland`/`x11` cho `eframe` qua `cargo metadata`, thêm `tests/check_invariants_rules.py` và bộ kiểm thử `tests/win32_dwm_regressions.rs`.

## [0.1.9] - 2026-12-16

### Tính năng mới

- **Đồng bộ Sync V2 thuần Rust & Vault phiên đăng nhập**: Thay thế phụ thuộc `wasmtime` mặc định bằng `sync_v2_crypto.rs` thuần Rust (Curve25519 / HKDF / ChaCha20-Poly1305) — giữ tùy chọn `--features wasm-zproto`; thêm `session_vault.rs` mã hóa `session.json` kèm kiểm tra ghi-đọc xác minh khi nâng cấp phiên cũ.
- **In ảnh trực tiếp (`image_print.rs`)**: Hỗ trợ in ảnh từ trình xem ảnh/hội thoại qua hộp thoại cài đặt giấy, hướng, tỷ lệ, lề, ghép lưới trên Windows (XPS/GDI Print), CUPS (`lp`/`lpstat`) trên Linux và macOS.
- **Cuộc gọi video OpenH264 & RTCP NACK/TWCC**: Thêm hai crate nội bộ `hz-native-video-codec` và `hz-native-video-ingress` cùng tái truyền NACK/TWCC, điều chỉnh nhịp âm thanh/video và khung xem nhỏ.
- **Xem trước PDF/SVG thuần Rust (`doc_preview.rs`)**: Tích hợp `hayro` và `resvg` hiển thị trước tài liệu PDF/SVG, giới hạn bộ nhớ cache và dọn RAM (`mem_compact.rs`).
- **Tái thiết kế Cài đặt, Popover Nhãn dán & Composer (v0.1.9-beta UI)**: Giao diện Cài đặt phân nhóm thẻ gọn gàng, cửa sổ chọn nhãn dán/emoji nổi tự căn mép tránh tràn màn hình, tính lại kích thước `chat_scroll_host` / `compute_composer_layout`, đồng thời làm mới thanh nhập PIN App Lock và bảng màu.
- **Kênh cập nhật thử nghiệm tùy chọn & Thư mục tải xuống**: Bổ sung tùy chọn nhận bản thử nghiệm (beta/prerelease) trong Cài đặt → Cập nhật (tắt theo mặc định) và cấu hình `download_dir` tùy chỉnh.

### Sửa lỗi & Cải tiến

- **Chuẩn hóa ID nhóm (`SCHEMA_VERSION = 9`)**: Hợp nhất bản ghi trùng `g<gid>` / `group_<gid>` / `group/<gid>` về ID số chuẩn `<gid>` trên toàn bộ bảng SQLite trong một giao dịch nguyên tử; tự động tạo bản sao lưu nhất quán `<db>.bak-v<old>` qua `VACUUM INTO` trước khi nâng cấp lược đồ trên tệp đĩa.
- **Khôi phục kết nối WebSocket Sync V2 & Lịch sử**: Sửa lỗi ngắt kết nối Sync V2 WS, khử trùng thông báo lỗi `502`, hiển thị lại lịch sử nhóm đã lưu sau khi khởi động lại, giữ vị trí cuộn khi chèn tin nhắn, giữ ngắt dòng tin nhắn văn bản thuần và chuyển hộp chọn thư mục sang luồng nền không chặn giao diện.
- **Đồng bộ trạng thái tắt thông báo & Tiện ích**: Đồng bộ trạng thái tắt thông báo hội thoại (`#269`), hỗ trợ `Cmd+V` trên macOS, cô lập đường dẫn API/MCP theo tài khoản, cải thiện cổng bất biến `check_invariants.py` (auto-discovery + `R9`/`R10`/`R12`).

## [0.1.8] - 2026-12-08

### Bảo trì

- Chuẩn hóa định dạng mã nguồn Rust bằng rustfmt để thống nhất cách trình bày mã và đưa kiểm tra định dạng của dự án về trạng thái đạt.

## [0.1.7] - 2026-12-08

### Sửa lỗi

- Bản cài Windows được nhận diện theo thông tin cài đặt của Inno Setup. Trình cập nhật chọn bộ cài Setup để chuyển thư mục chương trình khi cần và cập nhật phiên bản trong danh sách ứng dụng Windows.
- Gia Lô lưu thiết lập rồi thoát sau khi mở bộ cài, giúp tránh khóa tệp trong lúc nâng cấp. Bản portable tiếp tục cập nhật bằng cách thay thế tệp chương trình tại chỗ.

### Lưu ý khi nâng cấp

- Trình cập nhật trong v0.1.6 và các bản cũ có thể vẫn chọn tệp portable. Bộ cài Setup v0.1.7 hỗ trợ nâng cấp trực tiếp các bản cài đó.

## [0.1.6] - 2026-12-08

### Thay đổi

- Làm mới bộ cài Windows theo phong cách PDH Studio với giao diện tiếng Việt, nhận diện Gia Lô và thanh tiến trình hiển thị tốc độ giải nén, dung lượng và thời gian ước tính còn lại.
- Hiển thị dung lượng còn trống trên các ổ đĩa cố định và mặc định chọn ổ ngoài C: có dung lượng trống lớn nhất mà người dùng có thể ghi.

### Sửa lỗi

- Chặn cài đặt vào ổ C: trong trình hướng dẫn và khi chạy bộ cài ở chế độ im lặng.
- Giữ thư mục dữ liệu của bản cài đặt theo người dùng trước đây trên ổ C: khi nâng cấp chương trình sang ổ khác.

## [0.1.5] - 2026-12-01

### Thay đổi

- Đổi tên ứng dụng thành Gia Lô và cập nhật biểu tượng trên các nền tảng.
- Tái cấu trúc phần lớn ứng dụng. Các mô-đun GUI, TUI, xử lý tin nhắn, worker, đồng bộ lịch sử, tài khoản và lưu trữ đều được chỉnh sửa đáng kể.
- Sync V2 tái sử dụng module WASM đã biên dịch giữa các batch. Sync V1 phân biệt trạng thái điện thoại với lỗi đồng bộ. App giữ thêm URL ảnh gốc khi dữ liệu đồng bộ cung cấp.
- Trên Windows, mở lại cửa sổ đang chạy khi dùng cùng thư mục dữ liệu và ẩn thanh cửa sổ bị sót khi thu xuống khay.

### Sửa lỗi

- Bắt buộc SHA-256 hợp lệ và khớp trước khi cài cập nhật.
- REST/MCP qua HTTP yêu cầu `HZ_API_TOKEN` khi khởi động. Client gửi token qua header `Authorization: Bearer <token>`.
- Báo lỗi nếu xóa tài khoản lưu không hoàn tất, giữ dữ liệu nguồn khi sao chép thư mục lưu trữ thất bại và tránh ghi đè khi tải file đính kèm trùng tên.
- Khôi phục tin hẹn giờ bị kẹt ở trạng thái đang gửi để người dùng kiểm tra. REST/MCP động chọn cơ sở dữ liệu theo tài khoản của phiên hiện tại.

### Giới hạn còn lại

- Ảnh cũ có thể không hiển thị nếu các URL đã lưu trả HTTP `404`. Chưa xác nhận phục hồi ảnh đầy đủ như Zalo PC.
- Chờ các lượt tải đang chạy kết thúc trước khi đổi thư mục lưu trữ. Tải file đính kèm lớn vẫn có thể dùng nhiều RAM.


## [0.1.4] - 2026-11-28

### Added (Tính năng mới)
- **Khóa ứng dụng bằng mã PIN 4 số (App Lock) (`src/app_lock.rs`, `src/gui/app_lock_ui.rs`):** Bổ sung màn hình khóa PIN 4 số, modal thiết lập nhanh, nút khóa nhanh trên thanh tiêu đề (`Ctrl+L`), tự khóa khi rảnh/ngủ máy, ẩn nội dung thông báo khi khóa, cách ly cuộc gọi đến và sửa con trỏ nhập nhanh 4 ô PIN.
- **Trình quản lý bộ nhớ 3 tầng (Storage Manager) (`src/storage_manager.rs`, `src/gui/modals.rs`):** Quét và phân tách dung lượng dữ liệu gốc, media, bộ đệm và tệp hệ thống; hỗ trợ dọn dẹp an toàn và di chuyển thư mục lưu trữ (`relocate_storage_root`), đồng thời chuyển toàn bộ bộ kiểm thử ra khỏi `src/` vào thư mục `tests/`.
- **Chế độ thu gọn xuống khay hệ thống Windows (Close-to-Tray):** Cho phép đóng cửa sổ thu gọn xuống khay hệ thống Windows kèm thông báo tray tuân thủ chế độ ẩn nội dung, đồng thời sửa lỗi lưu `app_settings.json` trước khi đăng nhập.
- **Nút thả tim nhanh (`❤️`) & Tô sáng `@mention` chính xác theo UTF-16:** Thêm nút thả tim nhanh trực tiếp trên thanh hover tin nhắn; đọc chính xác vị trí `pos`/`len` UTF-16 từ metadata kèm kiểm tra ranh giới từ (`@An` không tô nhầm `@Anh`) và giữ fallback 5 từ tiếng Việt.
- **Chặn mở trùng cửa sổ theo thư mục dữ liệu:** Đảm bảo mỗi thư mục dữ liệu chỉ chạy một tiến trình GUI duy nhất trên Linux/macOS và tự bật lại cửa sổ đang mở.

### Fixed (Sửa lỗi & Ổn định giao diện / đa nền tảng)
- **Giữ nguyên kích thước & tỷ lệ media khi đang tải + Vanish Tombstone:** Lưu `media_size` vào SQLite, giữ chỗ đúng tỷ lệ cho ảnh/video/sticker/link để triệt tiêu nhảy thanh cuộn khi tải ảnh, và gia cố `VANISH_TOMBSTONE_JSON` cho tin nhắn tự xóa.
- **Sửa lỗi đa nền tảng Linux/macOS:** Thoát ứng dụng sạch khi đóng cửa sổ trên Linux Wayland thay vì ẩn mất cửa sổ; chỉ hiển thị corner popup tùy chỉnh trên Windows để Linux/macOS dùng thông báo gốc hệ điều hành.
- **Triệt tiêu treo/giật giao diện & sửa lỗi hiển thị:** Khắc phục deadlock khi double-click trả lời tin nhắn, lỗi menu chuột phải, nhấp nháy cuộn khung chat & texture thrashing; giữ đúng tỷ lệ ảnh và tên tác giả ở Nhật ký/Feed; hiển thị rõ nhãn trích dẫn ảnh/media; chuẩn hóa ID tắt thông báo nhóm; sửa tìm FFmpeg Windows & bảo vệ texture video cuộc gọi.

## [0.1.3] - 2026-11-23

### Added (Tính năng mới)
- **Dual Sync di động iOS V2 + tự động chuyển Android V1 (`src/history_sync.rs`, `src/socket.rs`, `src/chat.rs`):** Thử Sync V2 (`cmd 590`) trước và thăm dò 5,5 giây; nếu điện thoại Android không phản hồi sẽ tự động dọn phiên V2 (`cmd 591`) và kích hoạt Sync V1 (`pull_mobile_msg` `cmd 12000`). Đệm tối đa 32 khung WebSocket gửi đi trước khi `authed` hoàn tất (khắc phục lỗi vừa mở app bấm Đồng bộ bị rơi mất gói `cmd 590` và kẹt ở 10%), đồng thời loại bỏ lời gọi HTTP `12888` cũ không còn dùng ở Zalo PC.
- **Cải tiến đa nền tảng:**
  - **Linux XDG Data Dir & Tray Icon:** Lưu dữ liệu nhất quán tại `$XDG_DATA_HOME/hz` kèm di trú tự động; thêm biểu tượng khay hệ thống (StatusNotifierItem via `ksni`) hiển thị chấm đỏ chưa đọc và đóng xuống khay nền.
  - **Bình chọn nhóm (Group Polls):** Hiển thị thẻ bình chọn nhóm trực tiếp và cho phép bầu chọn ngay trong ứng dụng.
  - **Emoji màu Twemoji & Font Open Sans:** Nhúng gói Twemoji (`twemoji72.pack`), `NotoEmoji` và tùy chọn font `Open Sans`.
  - **Lưu ảnh/video về thư mục Downloads & Trình duyệt ảnh hội thoại:** Tải trực tiếp ảnh/video vào thư mục `Downloads` hệ điều hành và xem duyệt toàn bộ ảnh trong cuộc trò chuyện qua `ImageViewerModal`.
  - **Dán ảnh `Ctrl+V` (`vendor/egui-winit`)**, **Khử răng cưa avatar tròn & emoticon `/-code`**, **Menu chuột phải không viền & danh sách hội thoại gọn**, **Báo trạng thái đồng bộ chưa đầy đủ**, **Gửi ID thật khi thả cảm xúc/trả lời trích dẫn**, **Phân loại tệp âm thanh theo phần mở rộng**, **Tô sáng mention chính xác**, **Giới hạn nội dung popup thông báo** và **Chặn phát lại banner reaction cũ khi mở app**.

### Fixed (Sửa lỗi, Tối ưu RAM & CI/CD)
- **Tối ưu RAM, CPU & giảm luồng hệ thống:** Bảo vệ các texture đang hiển thị trên khung hình (`ResourceLru::insert_protecting` ngân sách 64 MB kết hợp `FRAME_TOUCHED_TEXTURES`), giới hạn kích thước giải mã ảnh (`target_decode_max_dim`: avatar `128px`, ảnh thường `720px`, HD `2048px`) và số tác vụ tải sticker đồng thời (`Semaphore(4)`), loại bỏ Tokio runtime thừa ở chế độ GUI (giảm ~39% số thread), đồng thời ghi `UNEXPECTED_EXIT` & stacktrace vào `crash.log`.
- **Mở Cài đặt tức thì không khựng (`src/media.rs`, `src/gui/modals.rs`, `src/gui/workspace.rs`):** Dò thiết bị micro/camera chạy nền không chặn UI (`list_media_devices_nonblocking`), loại bỏ thao tác chụp màn hình + làm mờ CPU đồng bộ khi mở Cài đặt, và sửa lỗi không mở được Cài đặt khi đang ở tab Danh bạ.
- **Sửa lỗi người dùng báo cáo & ổn định dữ liệu (`src/account_manager.rs`, `src/chat.rs`, `src/gui/worker.rs`):** Sửa lỗi bật/tắt thông báo hội thoại, gửi ảnh trong Mini App, thu hồi tin nhắn gửi đi, và cô lập snapshot đa tài khoản theo UIN.
- **Sửa lỗi Windows CI test & tối ưu pipeline CI/CD (`src/data_dir.rs`, `scripts/check_invariants.py`, `.github/workflows/ci-release.yml`):** Xử lý đúng đường dẫn POSIX `/data/xdg` trong unit test `data_dir` trên Windows, bổ sung cổng kiểm tra invariant `scripts/check_invariants.py`, thêm `concurrency` và gác cổng `needs: [prepare, test]` trước các job đóng gói đa nền tảng.

## [0.1.2] - 2026-11-16

### Added (Tính năng mới & Cập nhật)
- **Đồng bộ tin nhắn Sync V2 di động tối ưu (`src/chat.rs`, `src/gui/modals.rs`):** Truyền `tempKey` quét mã QR vào gói `cmd 590` và kích hoạt song song phiên HTTP `cmd 12888`; thanh tiến trình đồng bộ hiển thị trực quan phần trăm `%`, trạng thái giải mã gói tin từ điện thoại và văn bản hướng dẫn rõ ràng.
- **Thẻ cuộc gọi chuyên nghiệp (Call Cards) (`src/history.rs`, `src/gui/messages.rs`):** Chuẩn hóa toàn bộ tin nhắn cuộc gọi thoại/video thành thẻ cuộc gọi có icon trực quan, phân biệt chiều cuộc gọi (đến, đi, nhỡ, đã hủy), thời lượng hiển thị chi tiết (ví dụ: `0 phút 20 giây`) và nút "Gọi lại".
- **Căn lề Album ảnh chuẩn xác (`src/gui/messages.rs`):** Khắc phục triệt để lỗi bong bóng lưới album ảnh gửi đi bị lệch giữa, tự động tính toán chính xác bề rộng hiển thị (`album_rendered_width`) và bám sát mép phải (flush right) đồng bộ với giao diện chung.
- **Gửi nhiều tệp và album ảnh dạng lưới:** Hỗ trợ đính kèm nhiều tệp/thư mục, gom ảnh gửi đi thành album `groupLayoutId` và hiển thị lưới 2–3 cột gọn gàng trong bong bóng chat.
- **Tải Sync V2 WASM trực tiếp từ Zalo PC app.asar:** Tự động phát hiện và trích xuất `libzproto_wasm` từ Zalo PC cài sẵn trên máy mà không cần tải thêm bên ngoài.
- **Console TUI Workspace & LLM Agent Loop:** Mở rộng giao diện dòng lệnh TUI, tích hợp nhà cung cấp LLM, vòng lặp Agent tự động, khóa luồng MCP và cổng bảo mật riêng tư.
- **Cầu nối 2 chiều Telegram ↔ Zalo:** Hỗ trợ relay tin nhắn văn bản giữa Telegram bot và Zalo hội thoại kèm bộ đệm hạn ngạch LRU và cơ chế chống dội tin (echo-guard).
- **Trình chuyển đổi đa tài khoản nhanh (Multi-Account Switcher):** Cho phép xem danh sách, chuyển đổi tức thì và quản lý phiên của nhiều tài khoản Zalo lưu trên máy.
- **Thiết kế lại Card tệp đính kèm & Tối ưu phát video:** Giao diện thẻ tệp hiện đại, xử lý mượt mà luồng phát video và tinh chỉnh trải nghiệm xem trước tệp.
- **Xem trước tài liệu trong ứng dụng (`src/doc_preview.rs`):** Hỗ trợ đọc nhanh nội dung docx, xlsx, pptx, pdf, txt, csv, md ngay trong bong bóng chat.
- **Thư mục dữ liệu chuẩn macOS & Hoàn thiện CI/CD Cross-Platform (`tests/data_directory_cli.rs`, `.github/workflows/ci-release.yml`):** Tuân thủ đường dẫn dữ liệu chuẩn `Application Support/hz` trên macOS, đảm bảo toàn bộ pipeline build và kiểm thử đa nền tảng (Linux, Windows, macOS) chạy hoàn toàn 100% xanh.

### Fixed (Sửa lỗi & Tối ưu hiệu năng)
- **Sửa lỗi hiển thị chuỗi thời lượng số trần trên tin nhắn cuộc gọi cũ:** Nâng cấp migration cơ sở dữ liệu SQLite cục bộ để chuẩn hóa các tin nhắn lưu dạng chuỗi thô (`0:18`, `0:28`,...) về định dạng tin nhắn cuộc gọi chuẩn kèm metadata.
- **Giảm tải CPU 100% khi chạy nền:** Khống chế chu kỳ vẽ lại poll-driven layout, lưu bộ đệm lọc/sắp xếp danh sách sidebar giúp ứng dụng hoạt động êm ái, tiết kiệm pin.
- **Bảo toàn URL khi chuyển tiếp liên kết Rich Link:** Đảm bảo giữ nguyên fallback văn bản chứa liên kết gốc khi chuyển tiếp tin nhắn preview sang người nhận khác.
- **Cải tiến dán nhiều tệp từ clipboard:** Dán cộng dồn tệp vào hàng chờ thay vì ghi đè, hỗ trợ trọn vẹn danh sách tệp từ File Explorer, macOS Finder và Linux file manager.

## [0.1.0] - 2026-11-09

### Added (Tính năng mới & Cập nhật)
- **Đồng bộ tin nhắn Sync v2 di động bằng Wasmtime (`src/zproto_host.rs`, `src/history_sync.rs`):** Nhúng trực tiếp engine WASM `libzproto_wasm` của Zalo PC thông qua runtime Wasmtime thuần Rust, loại bỏ hoàn toàn việc phụ thuộc vào Node.js bên ngoài khi thực hiện đồng bộ tin nhắn từ thiết bị di động (hỗ trợ bắt tay Curve25519/X25519, giải mã session key và streaming gói tin).
- **Giao thức ghim và bỏ ghim tin nhắn qua API máy chủ (`src/chat.rs`, `src/endpoints.rs`):** Tích hợp reverse-engineering các endpoint bảng tin Zalo (`friendboard-wpa` cho chat 1-1 và `groupboard-wpa` cho nhóm), cấu trúc hóa dữ liệu `MSG_TOPIC` với đầy đủ định danh tin nhắn (`global_msg_id`, `client_msg_id`).

### Fixed (Sửa lỗi & Tinh chỉnh giao diện)
- **Sửa lỗi gửi lại thông báo và đếm lại tin nhắn chưa đọc khi mở lại ứng dụng:** Khi khởi động ứng dụng, nạp trực tiếp điểm đọc từ đúng cơ sở dữ liệu tài khoản (`accounts/<uin>_history.db`) thay vì file mặc định. Bổ sung bộ lọc so sánh `last_seen_id` khi đồng bộ nền để không bao giờ đếm lại các tin nhắn đã đọc thành tin chưa đọc.
- **Tối ưu hóa layout Responsive & ngăn vỡ khung chat trên màn hình nhỏ:** Khôi phục các điểm ngắt responsive (`is_compact_w`, `is_narrow_w`), tự động ẩn thanh thông tin drawer bên phải khi cửa sổ quá hẹp. Cho phép co giãn sidebar hội thoại linh hoạt theo tỷ lệ (tối đa 42% chiều rộng màn hình). Thêm cơ chế `.truncate()` ở tiêu đề chat để ngăn tràn chữ đè lên cụm nút gọi điện/video.
- **Ẩn các liên hệ chưa có tin nhắn trong danh sách chat chính:** Chỉ hiển thị những người dùng đã có phát sinh tin nhắn qua lại trong danh sách hội thoại bên trái (chuẩn hành vi Zalo gốc), ẩn các tài khoản danh bạ trống giúp sidebar gọn gàng hơn.
- **Sửa lỗi ký tự ô vuông (Tofu) và thiết kế lại popup thông báo:** Thay thế toàn bộ ký tự Unicode checkmark `✓` và dấu đóng `✕` không được font hỗ trợ bằng icon vector Lucide (`lucide::CHECK`, `lucide::X`). Mở rộng kích thước, padding và chiều cao thanh nhập liệu trong popup thông báo nổi góc màn hình.
- **Hợp nhất cảm xúc tin nhắn (Reaction):** Gộp các phản ứng cùng loại emoji thành một biểu tượng duy nhất kèm số lượng tổng, bổ sung hộp thoại chi tiết xem danh sách người thả cảm xúc.

## [0.0.9] - 2026-11-08

### Added (Tính năng mới & Cập nhật)
- **Họp nhóm Zavi trực tiếp (`src/call.rs`, `src/gui/workspace.rs`):** Tích hợp nút gọi nhóm "Họp Zavi" trên header thanh công cụ nhóm, hỗ trợ báo hiệu và kết nối luồng hội nghị đa điểm Zavi.
- **Popup thông báo nổi góc màn hình (Corner Notification) & Âm thanh báo (`src/gui/modals.rs`, `src/media.rs`):** Hiển thị thẻ thông báo tin nhắn mới ngoài desktop kèm nút mở chat nhanh, trả lời trực tiếp từ thông báo và phát âm thanh chuông báo tin nhắn (`play_notification_chime`).
- **Nút cuộn nhanh xuống tin nhắn mới nhất (`src/gui/workspace.rs`):** Tự động hiển thị nút mũi tên trôi ở góc dưới bên phải khung chat khi cuộn lên xem tin nhắn cũ, bấm để nhảy tức thì về tin nhắn mới nhất và triệt tiêu hiện tượng giật hình (flicker).
- **Hỗ trợ ghim tin nhắn cá nhân và đánh dấu sao cục bộ:** Bổ sung trường `is_pinned`, `is_starred` trong bong bóng tin nhắn và thanh thông báo tin ghim ở đầu cuộc trò chuyện.

### Fixed (Sửa lỗi)
- **Sửa lỗi đơ cuộc gọi video (Video call freeze):** Tinh chỉnh tiến trình bắt tay ZRTP và bộ đệm RTP/RTCP của luồng webcam/video, tự động đóng màn hình gọi khi đối phương đã nghe máy ở thiết bị khác.
- **Bảo mật & Tránh lộ tên file tạm:** Sửa lỗi đặt tên ảnh dán từ clipboard (`clip_preview_*`), ngăn ngừa rủi ro SSRF và loại trừ tệp lưu khóa riêng tư `sync_v2_keys.json` khỏi kho Git.
- **Tập tin đính kèm bất đồng bộ:** Đợi tín hiệu `file_done` trước khi hoàn tất gửi tệp đính kèm lớn, khắc phục lỗi HTTP 405 trên nút kẹp giấy.

## [0.0.8] - 2026-11-04

### Added (Tính năng mới & Cập nhật)
- **Hoàn thiện đồng bộ dữ liệu di động Android (`src/history_sync.rs`):** Hỗ trợ giải nén và giải mã toàn diện các tệp container `.db.crypt` (RSA 2048 + AES-256-CBC + LZMA2) từ bản sao lưu Zalo Android.
- **Nghiên cứu & Bắt tay Sync v2 iOS (Curve25519 / X25519 Double-Ratchet):** Triển khai giao thức bắt tay trao đổi khóa phiên cho việc đồng bộ từ thiết bị Apple iOS.
- **Quản lý đa tài khoản (Multi-Profile) (`src/account_manager.rs`):** Cho phép lưu trữ và chuyển đổi nhanh giữa nhiều tài khoản Zalo trên cùng một máy, lưu cơ sở dữ liệu tách biệt theo định danh (`accounts/<uin>_history.db`).
- **Xem Nhật ký mạng xã hội Zalo (`src/feed.rs`, `src/bin/view_feed.rs`):** Hỗ trợ nạp và đọc bảng tin nhật ký bạn bè từ cache SQLite cục bộ.

### Fixed (Sửa lỗi)
- **Khóa ô nhập liệu khi bị chặn chat trong nhóm:** Nhận diện cờ `posting_restricted` từ cấu hình nhóm Zalo và vô hiệu hóa thanh soạn thảo đối với thành viên không có quyền nhắn tin.
- **Tối ưu hóa khởi động với lịch sử chat lớn:** Tăng tốc mở ứng dụng bằng cơ chế nạp lịch sử phân trang `PRELOAD_MSGS` thay vì nạp toàn bộ tin nhắn vào RAM.

## [0.0.7] - 2026-11-03

### Fixed (Sửa lỗi & Tinh chỉnh giao diện)
- **Sửa lỗi gõ tiếng Việt Telex trên macOS bị nuốt dấu cách & lỗi phím Enter:** Bảo toàn ký tự khoảng trắng (`" "`) trong sự kiện `Event::Ime(ImeEvent::Commit(" "))` của macOS NSTextInputClient/egui trước đây bị lọc nhầm bởi `.is_empty()`, đồng thời gắn cờ `ime_Preedit_active` để phím `Enter` chỉ xác nhận từ đang gõ dấu thay vì gửi tin nhắn sớm.
- **Hiển thị trực tiếp ảnh trong hội thoại & Trình xem ảnh tích hợp:** Phóng to khung hiển thị ảnh trực tiếp trong bong bóng chat lên tối đa `340x320`, tự động ẩn chuỗi URL CDN thô (`https://...zdn.vn/...`) khi đã có ảnh đính kèm, và chuyển toàn bộ thao tác bấm vào ảnh hoặc liên kết ảnh sang mở `ImageViewerModal` ngay trong ứng dụng (hỗ trợ phóng to/thu nhỏ, sao chép ảnh vào clipboard và lưu về máy).
- **Tự động kích hoạt đồng bộ tin nhắn từ điện thoại ngay khi đăng nhập:** Tự động khởi chạy đồng bộ lịch sử đám mây kèm gửi gói yêu cầu WebSocket `cmd 12000` & `cmd 12888` tới điện thoại ngay sau khi đăng nhập QR/Mật khẩu hoặc khôi phục phiên mà không cần bấm nút thủ công.
- **Tải tệp đính kèm trực tiếp & giữ nguyên tên file gốc của người gửi:** Sửa thứ tự trích xuất tên tệp trong `parse_chat_message` (`src/chat.rs`) ưu tiên trường `title` trước `href` để không bao giờ lấy nhầm đường dẫn endpoint `renewMedia.doc` của Zalo CDN, đồng thời tải trực tiếp tệp về thư mục `Downloads` với đúng tên gốc của người gửi thay vì mở trình duyệt ngoài.

## [0.0.6] - 2026-11-02

### Added (Tính năng mới & Cập nhật)
- **Trang Danh bạ chuẩn Zalo PC (`src/gui/modals.rs`, `src/gui/workspace.rs`):** Hợp nhất hai nút Cá nhân và Nhóm chat trên thanh điều hướng trái thành mục **Danh bạ** duy nhất với 4 phân mục chuẩn Zalo Desktop (*Danh sách bạn bè*, *Danh sách nhóm và cộng đồng*, *Lời mời kết bạn*, *Lời mời vào nhóm và cộng đồng*), hỗ trợ gom nhóm theo chữ cái đầu (`A–Z`), tìm kiếm và lọc nhanh.
- **Khôi phục gói nhãn dán động "Mèo Ami Bụng Bự (GIF)" (`src/gui/stickers.rs`, `src/assets/ami_fat_cat/`):** Tích hợp bộ 15 sticker GIF động trong bảng chọn nhãn dán và hỗ trợ gửi/hiển thị trực tiếp dưới dạng ảnh động mượt mà.
- **Hiển thị văn bản định dạng giàu (Markdown & Zalo RTF `textProperties`) (`src/chat.rs`, `src/gui/messages.rs`):** Giải mã định dạng `styles` trong `params.textProperties` của Zalo PC/Mobile và hỗ trợ hiển thị trực tiếp **in đậm**, *in nghiêng*, ~~gạch ngang~~, `inline code`, khối mã (`code block`), trích dẫn (`blockquote`), tiêu đề và danh sách ngay trong bong bóng tin nhắn.
- **Đồng bộ trạng thái tắt thông báo (Mute) hai chiều, Đồng bộ tin nhắn từ điện thoại & Hỗ trợ Đa tài khoản / Proxy.**

### Fixed (Sửa lỗi & Tinh chỉnh giao diện)
- **Cải tiến khung nhập tin nhắn đa dòng (`src/gui/workspace.rs`):** Tự động mở rộng chiều cao từ 1 lên tối đa 5 dòng (`34px` → `114px`) khi nhấn `Shift + Enter`, từ dòng thứ 6 trở đi tự cuộn dọc bên trong và khóa cứng chiều ngang để không bao giờ đẩy lệch cụm nút `🕒` và `Gửi`.
- **Thiết kế lại hộp thoại Hẹn giờ gửi tin nhắn & Nhắc hẹn (`src/gui/modals.rs`):** Chuyển sang thẻ nổi bo góc hiện đại có màn mờ nền (`backdrop`), lưới 4 nút chọn nhanh cân đối và băng thông báo vàng hổ phách độ tương phản cao.

## [0.0.5] - 2026-11-02

### Fixed (Sửa lỗi)
- **Sửa triệt để lỗi gộp nhầm/nhảy sai hội thoại khi tên Zalo trùng nhau:** Tách biệt hoàn toàn định danh theo `thread_id` thực tế trong `threads_represent_same_contact` (`src/chat.rs`), khôi phục lựa chọn hội thoại theo `t.id == prev.id` (`src/gui.rs`), giới hạn ánh xạ tên trong SQLite `hydrate_threads` (`src/store.rs`) chỉ cho `"Cloud của tôi"`, và ưu tiên `partner_id` khi tra cứu avatar cuộc gọi.
- **Sửa lỗi khởi tạo & kiểm tra gói cài đặt macOS native helpers:** Xác thực kiến trúc `arm64`/`x86_64`/Universal và chữ ký ad-hoc cho `Gia Lô.app` trước khi đóng gói `.dmg`.
- **Mạng & Failover đa máy chủ tự động:** Tự động chuyển tiếp qua danh sách máy chủ dự phòng cho từng dịch vụ (`friend`, `group`, `group_poll`, `chat`, `msg`, `conversation`, `profile`) khi gặp lỗi kết nối hoặc HTTP 404/5xx.
- **Làm mới hội thoại minh bạch:** Đổi nhãn nút "Đã đồng bộ đám mây" trong hồ sơ thành "Làm mới hội thoại" và hiển thị chính xác số hội thoại/tin nhắn mới hoặc thông báo lỗi mạng thực tế.

### Added (Tính năng mới & Cập nhật)
- **Tự động kiểm tra, thông báo & cập nhật trực tiếp qua GitHub Releases API:** Tự động truy vấn `https://api.github.com/repos/phamduchieu3112/hz/releases/latest` khi khởi động và định kỳ mỗi 30 phút, gửi thông báo hệ điều hành (macOS Notification Center / Linux `notify-send` / Windows PowerShell toast), hiển thị thanh thông báo nổi và hộp thoại chi tiết danh sách sửa lỗi/cập nhật kèm nút **Cập nhật tự động ngay** (xác thực `SHA256SUMS.txt` + chữ ký số).
- **Hẹn giờ gửi tin nhắn & Nhắc hẹn:** Bổ sung bảng `scheduled_messages` trong SQLite, bộ điều phối nền kiểm tra mỗi 2 giây trong worker, nút `🕒` cạnh ô nhập tin nhắn và hộp thoại quản lý tin nhắn hẹn giờ (`+15m`, `+1h`, `18:00 hôm nay`, `08:00 ngày mai` hoặc `YYYY-MM-DD HH:MM`).
- **REST API, MCP Server & Auto-Reply:**
  - Máy chủ MCP chuẩn JSON-RPC 2.0 qua `--mcp` (stdio) và `POST /api/v1/mcp` (`list_threads`, `get_messages`, `search_messages`, `send_message`, `schedule_message`, `list_scheduled`, `cancel_scheduled`, `list_autoreply_rules`).
  - Máy chủ HTTP REST API cục bộ (`127.0.0.1`) qua `--api-port <PORT>` hoặc `HZ_API_PORT`.
  - Bộ quy tắc tự động trả lời (`autoreply_rules.json`) quản lý trực tiếp trong **Cài đặt → Tiện ích**.
- **Nhập (Migrate) lịch sử tin nhắn từ thư mục/máy khác:** Hỗ trợ gộp dữ liệu lịch sử từ file `.db`/`.sqlite`, `.json`/`.jsonl` hoặc toàn bộ thư mục vào `zalo_history.db` một cách idempotent.
- **Tùy biến Theme & Sticker Pack bằng JSON:** Hỗ trợ xuất/nạp bảng màu `theme.json` và bộ nhãn dán `custom_stickers.json` ngay trong **Cài đặt → Giao diện**.
- **Menu chuột phải quản lý hội thoại:** Hỗ trợ Ghim/Bỏ ghim, Tắt/Bật thông báo, Ẩn/Hiện hội thoại, Hẹn giờ gửi tin nhắn và Xoá lịch sử cuộc trò chuyện.
- **Đóng gói cục bộ, Phân loại Release Notes & Tối ưu CI:** Thêm `packaging/package-local.sh`, `packaging/package-local.ps1`, `.github/release.yml`, manifest `latest.json` kèm SHA-256 và bộ test giao thức giải mã (`#19`, `#16`).

## [0.0.3] - 2026-04-19

### Added
- Đồng bộ lịch sử phân trang có lưu trạng thái (`src/history_sync.rs`) và giải mã gói sao lưu lịch sử Zalo PC (`src/history_backup.rs`).
- Trình tự cập nhật an toàn có kiểm tra mã băm SHA-256 và chữ ký tệp thực thi (`src/updater.rs`).
- Hỗ trợ tùy chọn `--data-dir` và biến môi trường `HZ_DATA_DIR` (`src/paths.rs`).

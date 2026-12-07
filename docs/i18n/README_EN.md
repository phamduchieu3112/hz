# Gia Lô

**[Tiếng Việt](../../README.md)** · **[English](README_EN.md)** · **[한국어](README_KO.md)** · **[日本語](README_JA.md)** · **[简体中文](README_ZH.md)**

A lightweight, pure **Rust** Zalo Desktop client (`eframe`/`egui` + `ratatui`) communicating directly with Zalo Web/PC APIs and WebSockets — **zero Electron, zero Chromium, zero Node.js**.

- **Quick Links:** [Website](https://phamduchieu.site/) · [GitHub Releases](https://github.com/phamduchieu3112/hz/releases) · [Install Guide](../CAI_DAT.md)
- **Before Opening an Issue:** [Features & Limits](../TINH_NANG.md) · [Known Issues](../DA_BIET.md) · [Troubleshooting](../KHAC_PHUC_SU_CO.md)

![Important Legal Disclaimer & IP Notice](../assets/warning-en.svg)

> [!CAUTION]
> **Disclaimer:** Developed strictly for educational and protocol-interoperability research. **100% non-commercial** (no fees, ads, or telemetry) and **not affiliated with VNG Corporation or Zalo**.

![Gia Lô](../assets/app_icon_512.png)

---

## ⚡ Performance Snapshot (`v0.1.4`)

| Metric (Windows 11, `--release`) | Official Electron Client | Gia Lô (Rust Native) |
| :--- | :--- | :--- |
| **Idle RAM (Working Set)** | 1,800 – 1,975 MB | **~156 MB** *(Private: ~62 – 80 MB, >91% less RAM)* |
| **Background Processes** | 7 processes | **1 single native process** |
| **Cold Window Startup** | 2.5 – 4.0 s | **~0.04 – 0.15 s** |
| **Runtime Dependencies** | Chromium + Node.js | **Pure native binary** (optional `ffmpeg` for video calls) |

---

## ✨ Key Highlights

- **Real-Time Messaging & Rich Media:** 1-on-1, Groups, My Cloud, quote-replies, forwarding, reactions (`❤️` hover bar), Group Polls, UTF-16 `@mention`, `Ctrl+V` clipboard images, Vietnamese sticker auto-suggest, and built-in PDF/Office/CSV preview.
- **Dual Mobile History Sync:** Wasmtime-powered iOS Sync V2 (`libzproto_wasm`) with automatic fallback to Android Sync V1 (RSA-2048 + AES-256 + LZMA2).
- **3-Tier Storage Manager & Multi-Account:** Per-account SQLite WAL (`accounts/<uin>_history.db`), separated **Media / Cache / System** storage breakdown, one-click cache cleanup, and storage folder relocation.
- **4-Digit PIN App Lock & System Tray:** Quick lock (`Ctrl+L`), idle/sleep auto-lock, redacted notifications, and native Windows/Linux system tray support.
- **Pure Rust 1-on-1 VoIP:** Native signaling, ZRTP handshake, `cpal` + `opus` audio, and H.264 RTP/RTCP video calls.
- **GUI + TUI + Automation:** Desktop `egui` (Dark/Light) or terminal `ratatui` UI, local REST/MCP JSON-RPC 2.0 server, Rhai scripts, scheduled messages, and 2-way Telegram ↔ Zalo bridge.

---

## 📥 Installation & Quick Start

Download prebuilt packages from **[GitHub Releases](https://github.com/phamduchieu3112/hz/releases)**:

| OS | Package | Quick Start |
| :--- | :--- | :--- |
| **Windows** | `.exe` Setup / Portable `.exe` | Run installer or launch `hz.exe` directly |
| **macOS** | `.dmg` (`arm64`, `x86_64`, Universal) | Mount `.dmg` and drag `Gia Lô.app` to `/Applications` |
| **Linux** | `.deb`, `.rpm`, `.AppImage`, `.tar.gz` | Install via `apt`/`dnf` or `chmod +x` and run `.AppImage` |

| CLI Command | Description |
| :--- | :--- |
| `hz --gui` | Launch desktop GUI *(default)* |
| `hz --tui --qr` | Launch Terminal UI and request login QR immediately |
| `hz --data-dir <PATH> --gui` | Use a custom folder for session, DB, media, and cache |
| `hz --logout` | Clear saved local session and exit |

<details>
<summary><b>🛠️ Build from Source (Rust stable & CMake 3.15+)</b></summary>

```bash
git clone https://github.com/phamduchieu3112/hz.git
cd hz
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin hz
```
</details>

---

## 🔒 Security & Data Privacy

![Security Warning — Session Credentials & Privacy](../assets/security-en.svg)

> [!CAUTION]
> - **Protect [`SESSION_SECURITY.md`](../../SESSION_SECURITY.md):** `session.json` stores live tokens (`zpw_sek`, `zpw_enk`, IMEI) granting immediate session access. **Never share, attach to Issues, or commit** `session.json`, `*.db`, `app_settings.json`, or `*.log`. If exposed, revoke the session immediately from Zalo Mobile (*Settings → Account & Security → Login History*).
> - **Local-First Privacy:** By default, Gia Lô connects only to official Zalo endpoints. Chat content is sent externally **only** if you explicitly enable the **AI Assistant** or **Telegram Bridge**.

---

## 📜 License

Dual-licensed under **[MIT](../../LICENSE-MIT) OR [Apache-2.0](../../LICENSE-APACHE)** for educational and systems-engineering research.

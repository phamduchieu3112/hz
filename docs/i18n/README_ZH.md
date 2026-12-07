# Gia Lô

**[Tiếng Việt](../../README.md)** · **[English](README_EN.md)** · **[한국어](README_KO.md)** · **[日本語](README_JA.md)** · **[简体中文](README_ZH.md)**

纯 **Rust**（`eframe`/`egui` + `ratatui`）编写的超轻量 Zalo 桌面客户端，直接连接 Zalo Web/PC API 与 WebSocket —— **无 Electron、无 Chromium、无 Node.js**。

- **快捷入口：** [项目官网](https://phamduchieu.site/) · [GitHub Releases](https://github.com/phamduchieu3112/hz/releases) · [安装指南](../CAI_DAT.md)
- **提交 Issue 前请查阅：** [功能与限制](../TINH_NANG.md) · [已知问题](../DA_BIET.md) · [故障排除](../KHAC_PHUC_SU_CO.md)

![重要声明 —— 免责条款与知识产权说明](../assets/warning-zh.svg)

> [!CAUTION]
> **免责声明：** 本项目仅用于技术学习与协议互操作性研究，**100% 非商业开源**（无收费、无广告、无遥测），且**与 VNG Corporation 或 Zalo 无任何关联**。

![Gia Lô](../assets/app_icon_512.png)

---

## ⚡ 实测性能对比 (`v0.1.4`)

| 指标 (Windows 11, `--release`) | 官方 Electron 客户端 | Gia Lô (Rust 原生) |
| :--- | :--- | :--- |
| **待机内存 (Working Set)** | 1,800 – 1,975 MB | **~156 MB** *(私有内存 ~62–80 MB，节省 >91%)* |
| **后台进程数** | 7 个进程 | **单一原生进程 (1 个)** |
| **窗口冷启动耗时** | 2.5 – 4.0 秒 | **~0.04 – 0.15 秒** |
| **运行时依赖** | Chromium + Node.js | **纯原生二进制**（仅视频通话可选依赖 `ffmpeg`） |

---

## ✨ 核心功能亮点

- **实时聊天与富媒体：** 单聊、群聊、我的云盘、引用回复、转发、表情回应、群投票（Polls）、UTF-16 `@提及`、`Ctrl+V` 粘贴截图、越南语贴纸联想，以及内置 PDF/Office/CSV 文档预览。
- **双端历史消息同步：** 内嵌 Wasmtime 运行 iOS Sync V2（`libzproto_wasm`），超时自动回退至 Android Sync V1（RSA-2048 + AES-256 + LZMA2）。
- **三层存储管理与多账号：** 按账号隔离 SQLite WAL（`accounts/<uin>_history.db`），清晰拆分 **媒体 / 缓存 / 系统数据** 占用，支持一键清理缓存与迁移存储目录。
- **4 位 PIN 应用锁与系统托盘：** 快捷锁定（`Ctrl+L`）、空闲/休眠自动上锁、锁屏隐藏通知内容，支持 Windows 与 Linux 原生托盘。
- **纯 Rust 音视频通话与双界面：** 原生 ZRTP、Opus 音频与 H.264 视频通话；同时提供 `egui` 桌面界面与 `ratatui` 终端界面、本地 REST/MCP 服务、Rhai 脚本及 Telegram 双向桥接。

---

## 📥 下载安装与常用命令

前往 **[GitHub Releases](https://github.com/phamduchieu3112/hz/releases)** 下载对应系统的预编译包：

| 操作系统 | 安装包类型 | 使用方式 |
| :--- | :--- | :--- |
| **Windows** | `.exe` 安装版 / 便携版 `.exe` | 运行安装程序或直接打开 `hz.exe` |
| **macOS** | `.dmg` (`arm64`, `x86_64`, Universal) | 打开 `.dmg`，将 `Gia Lô.app` 拖入 `/Applications` |
| **Linux** | `.deb`, `.rpm`, `.AppImage`, `.tar.gz` | 使用包管理器安装，或 `chmod +x` 后直接运行 `.AppImage` |

| 常用 CLI 参数 | 说明 |
| :--- | :--- |
| `hz --gui` | 启动桌面图形界面 *(默认)* |
| `hz --tui --qr` | 启动终端界面 (TUI) 并立即生成登录二维码 |
| `hz --data-dir <PATH> --gui` | 自定义会话、数据库、媒体与缓存目录 |
| `hz --logout` | 清除本地登录会话并退出 |

<details>
<summary><b>🛠️ 从源码编译 (Rust stable & CMake 3.15+)</b></summary>

```bash
git clone https://github.com/phamduchieu3112/hz.git
cd hz
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin hz
```
</details>

---

## 🔒 安全与数据隐私

![安全警告 —— 会话密钥保护与本地数据隐私](../assets/security-zh.svg)

> [!CAUTION]
> - **保护会话凭证 ([`SESSION_SECURITY.md`](../../SESSION_SECURITY.md))：** `session.json` 含有免密访问账号的 `zpw_sek`、`zpw_enk` 密钥。**严禁分享、附带至 Issue 或向 Git 提交** `session.json`、`*.db`、`app_settings.json`、`*.log`。若意外泄露，请立即在手机端 Zalo 远程退出登录。
> - **本地优先隐私：** 默认仅连接 Zalo 官方服务器；仅当您主动启用 **AI 助手** 或 **Telegram 桥接** 时，对应数据才会发往您自行配置的服务。

---

## 📜 开源许可证

基于 **[MIT](../../LICENSE-MIT) OR [Apache-2.0](../../LICENSE-APACHE)** 双重许可证分发，仅供学术交流与系统工程研究。

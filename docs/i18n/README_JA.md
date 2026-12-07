# Gia Lô

**[Tiếng Việt](../../README.md)** · **[English](README_EN.md)** · **[한국어](README_KO.md)** · **[日本語](README_JA.md)** · **[简体中文](README_ZH.md)**

ElectronやChromiumを一切使わず、純**Rust**（`eframe`/`egui` + `ratatui`）でZalo Web/PC APIおよびWebSocketと直接通信する超軽量デスクトップクライアントです。

- **クイックリンク:** [公式サイト](https://phamduchieu.site/) · [GitHub Releases](https://github.com/phamduchieu3112/hz/releases) · [導入ガイド](../CAI_DAT.md)
- **Issue作成前の確認:** [機能と制限](../TINH_NANG.md) · [既知の問題](../DA_BIET.md) · [トラブルシューティング](../KHAC_PHUC_SU_CO.md)

![重要なお知らせ — 免責事項および知的財産権](../assets/warning-ja.svg)

> [!CAUTION]
> **免責事項:** 本プロジェクトは学習およびプロトコル互換性研究のみを目的とした**完全非営利のオープンソース**であり、**VNG Corporation および Zalo とは一切関係ありません**。

![Gia Lô](../assets/app_icon_512.png)

---

## ⚡ パフォーマンス比較 (`v0.1.4`)

| 指標 (Windows 11, `--release`) | 公式 Electron 版 | Gia Lô (Rust Native) |
| :--- | :--- | :--- |
| **待機時 RAM (Working Set)** | 1,800 – 1,975 MB | **約 156 MB** *(Private: 約 62–80 MB、91%以上削減)* |
| **常駐プロセス数** | 7 プロセス | **単一ネイティブプロセス (1個)** |
| **ウィンドウ起動時間** | 2.5 – 4.0 秒 | **約 0.04 – 0.15 秒** |
| **ランタイム依存** | Chromium + Node.js | **純ネイティブバイナリ**（ビデオ通話のみ `ffmpeg` 任意） |

---

## ✨ 主な特徴

- **リアルタイムチャット＆メディア:** 1対1・グループ・My Cloud、引用返信、転送、リアクション、グループ投票（Polls）、UTF-16 `@メンション`、`Ctrl+V` 画像貼り付け、スタンプ候補表示、PDF/Office/CSV 内蔵プレビュー。
- **デュアル履歴同期 (Sync V2 / V1):** Wasmtime による iOS Sync V2（`libzproto_wasm`）と Android Sync V1（RSA-2048 + AES-256 + LZMA2）の自動フォールバック。
- **3層ストレージ管理＆マルチアカウント:** アカウント別 SQLite WAL（`accounts/<uin>_history.db`）、**メディア / キャッシュ / システム**容量の可視化・一括削除・保存先フォルダ移動。
- **4桁PINロック＆システムトレイ:** クイックロック（`Ctrl+L`）、アイドル/スリープ時の自動ロック、通知内容の秘匿、Windows/Linux トレイ常駐。
- **純Rust製 VoIP ＆ デュアルUI:** ZRTP・Opus音声・H.264映像通話、GUI（`egui`）/ TUI（`ratatui`）、ローカル REST/MCP サーバー、Rhai スクリプト、Telegram 双方向ブリッジ。

---

## 📥 インストールと使い方

**[GitHub Releases](https://github.com/phamduchieu3112/hz/releases)** から各OS向けのビルド済みパッケージを入手できます:

| OS | パッケージ | 導入手順 |
| :--- | :--- | :--- |
| **Windows** | `.exe` インストーラー / ポータブル `.exe` | インストーラー実行、または `hz.exe` を直接起動 |
| **macOS** | `.dmg` (`arm64`, `x86_64`, Universal) | `.dmg` を開き `Gia Lô.app` を `/Applications` へコピー |
| **Linux** | `.deb`, `.rpm`, `.AppImage`, `.tar.gz` | パッケージ導入、または `chmod +x` 後に `.AppImage` を実行 |

| 主な CLI オプション | 説明 |
| :--- | :--- |
| `hz --gui` | デスクトップ GUI で起動 *(デフォルト)* |
| `hz --tui --qr` | ターミナル UI で起動しログイン QR を表示 |
| `hz --data-dir <PATH> --gui` | セッション・DB・メディア・キャッシュの保存先を指定 |
| `hz --logout` | 保存済みセッションを削除して終了 |

<details>
<summary><b>🛠️ ソースコードからビルド (Rust stable & CMake 3.15+)</b></summary>

```bash
git clone https://github.com/phamduchieu3112/hz.git
cd hz
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin hz
```
</details>

---

## 🔒 セキュリティとプライバシー

![セキュリティ警告 — セッション鍵とローカルデータ保護](../assets/security-ja.svg)

> [!CAUTION]
> - **セッション鍵の厳重管理 ([`SESSION_SECURITY.md`](../../SESSION_SECURITY.md)):** `session.json` には再認証なしでアカウントへアクセスできる `zpw_sek` / `zpw_enk` が含まれます。`session.json`、`*.db`、`app_settings.json`、`*.log` を**絶対に共有・Issue添付・Gitコミットしないでください**。漏洩時はスマホ版 Zalo から直ちにセッションを解除してください。
> - **ローカルファースト設計:** デフォルトの通信先は公式 Zalo サーバーのみです。**AIアシスタント**や **Telegram ブリッジ**をご自身で有効化した場合に限り、指定先へデータが送信されます。

---

## 📜 ライセンス

学習およびシステムエンジニアリング研究目的のもと、**[MIT](../../LICENSE-MIT) OR [Apache-2.0](../../LICENSE-APACHE)** のデュアルライセンスで配布されています。

# Gia Lô

**[Tiếng Việt](../../README.md)** · **[English](README_EN.md)** · **[한국어](README_KO.md)** · **[日本語](README_JA.md)** · **[简体中文](README_ZH.md)**

Electron이나 Chromium 없이 순수 **Rust**(`eframe`/`egui` + `ratatui`)로 구현되어 Zalo Web/PC API 및 WebSocket과 직접 통신하는 초경량 데스크톱 클라이언트입니다.

- **빠른 링크:** [공식 웹사이트](https://phamduchieu.site/) · [GitHub Releases](https://github.com/phamduchieu3112/hz/releases) · [설치 가이드](../CAI_DAT.md)
- **이슈 등록 전 확인:** [기능 및 제한 사항](../TINH_NANG.md) · [알려진 문제](../DA_BIET.md) · [문제 해결](../KHAC_PHUC_SU_CO.md)

![중요 법적 면책 조항 및 지식재산권 안내](../assets/warning-ko.svg)

> [!CAUTION]
> **면책 조항:** 본 프로젝트는 순수 교육 및 프로토콜 상호운용성 연구 목적으로 제작된 **100% 비상업적 오픈소스**이며, **VNG Corporation 및 Zalo와 어떠한 제휴 관계도 없습니다**.

![Gia Lô](../assets/app_icon_512.png)

---

## ⚡ 성능 요약 (`v0.1.4`)

| 항목 (Windows 11, `--release`) | 공식 Electron 앱 | Gia Lô (Rust Native) |
| :--- | :--- | :--- |
| **대기 RAM (Working Set)** | 1,800 – 1,975 MB | **~156 MB** *(Private: ~62 – 80 MB, 91% 이상 절감)* |
| **백그라운드 프로세스** | 7개 프로세스 | **단일 네이티브 프로세스 (1개)** |
| **창 초기 구동 시간** | 2.5 – 4.0초 | **~0.04 – 0.15초** |
| **런타임 의존성** | Chromium + Node.js | **순수 네이티브 바이너리** (영상 통화 시 `ffmpeg` 선택) |

---

## ✨ 주요 기능

- **실시간 메시징 및 미디어:** 1:1 및 그룹 채팅, 마이 클라우드, 답장/전달, 리액션, 그룹 투표(Polls), `@멘션`, 클립보드 이미지 붙여넣기(`Ctrl+V`), 베트남어 스티커 추천, PDF/Office 문서 미리보기.
- **듀얼 모바일 대화 동기화:** Wasmtime 기반 iOS Sync V2(`libzproto_wasm`) 및 Android Sync V1(RSA-2048 + AES-256 + LZMA2) 자동 전환.
- **3단계 스토리지 매니저 및 다중 계정:** 계정별 분리된 SQLite WAL(`accounts/<uin>_history.db`), **미디어 / 캐시 / 시스템** 용량 분리 관리, 원클릭 캐시 정리 및 저장 폴더 이동.
- **4자리 PIN 앱 잠금 및 시스템 트레이:** 빠른 잠금(`Ctrl+L`), 유휴/절전 시 자동 잠금, 알림 내용 숨김, Windows/Linux 트레이 지원.
- **순수 Rust 1:1 VoIP & 듀얼 UI:** ZRTP, Opus 오디오, H.264 영상 통화 및 데스크톱 GUI(`egui`) / 터미널 TUI(`ratatui`), 로컬 REST/MCP 서버, Rhai 스크립트, 텔레그램 양방향 브리지 지원.

---

## 📥 다운로드 및 빠른 실행

**[GitHub Releases](https://github.com/phamduchieu3112/hz/releases)**에서 운영체제별 패키지를 다운로드할 수 있습니다:

| 운영체제 | 패키지 | 실행 방법 |
| :--- | :--- | :--- |
| **Windows** | `.exe` 설치형 / 포터블 `.exe` | 설치 프로그램 실행 또는 `hz.exe` 바로 실행 |
| **macOS** | `.dmg` (`arm64`, `x86_64`, Universal) | `.dmg` 마운트 후 `Gia Lô.app`을 `/Applications`로 이동 |
| **Linux** | `.deb`, `.rpm`, `.AppImage`, `.tar.gz` | 패키지 매니저 설치 또는 `chmod +x` 후 `.AppImage` 실행 |

| 주요 CLI 옵션 | 설명 |
| :--- | :--- |
| `hz --gui` | 데스크톱 GUI 모드 실행 *(기본값)* |
| `hz --tui --qr` | 터미널(TUI) 모드 실행 및 즉시 로그인 QR 생성 |
| `hz --data-dir <PATH> --gui` | 세션, DB, 미디어, 캐시 저장 경로 직접 지정 |
| `hz --logout` | 저장된 로컬 세션 삭제 후 종료 |

<details>
<summary><b>🛠️ 소스 코드에서 빌드하기 (Rust stable & CMake 3.15+)</b></summary>

```bash
git clone https://github.com/phamduchieu3112/hz.git
cd hz
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release --locked --bin hz
```
</details>

---

## 🔒 보안 및 개인정보 보호

![보안 경고 — 세션 인증키 및 개인정보 보호](../assets/security-ko.svg)

> [!CAUTION]
> - **세션 파일 유출 주의 ([`SESSION_SECURITY.md`](../../SESSION_SECURITY.md)):** `session.json`에는 재로그인 없이 계정에 접근할 수 있는 `zpw_sek`, `zpw_enk` 키가 포함되어 있습니다. `session.json`, `*.db`, `app_settings.json`, `*.log` 파일을 **절대 공유하거나 이슈에 첨부·Git에 커밋하지 마십시오**. 유출 시 즉시 모바일 Zalo 앱에서 원격 로그아웃하십시오.
> - **로컬 우선 프라이버시:** 기본적으로 공식 Zalo 서버에만 연결되며, 사용자가 **AI 어시스턴트** 또는 **텔레그램 브리지**를 직접 활성화한 경우에만 지정한 서비스로 데이터가 전달됩니다.

---

## 📜 라이선스

교육 및 시스템 엔지니어링 연구 목적으로 **[MIT](../../LICENSE-MIT) OR [Apache-2.0](../../LICENSE-APACHE)** 듀얼 라이선스 하에 배포됩니다.

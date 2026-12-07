#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if [ "$(id -u)" -eq 0 ]; then
    BIN_DIR="/usr/local/bin"
    APP_DIR="/usr/local/share/applications"
    ICON_DIR="/usr/local/share/icons/hicolor/256x256/apps"
elif command -v sudo >/dev/null 2>&1; then
    echo "Cài đặt Gia Lô vào /usr/local/bin (yêu cầu quyền sudo)..."
    exec sudo bash "$0" "$@"
else
    BIN_DIR="$HOME/.local/bin"
    APP_DIR="$HOME/.local/share/applications"
    ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
fi

DOC_DIR="$(dirname "$APP_DIR")/doc/hz"
mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR" "$DOC_DIR"

install -m 755 "$SCRIPT_DIR/hz" "$BIN_DIR/hz"
install -m 644 "$SCRIPT_DIR/hieu.hz.desktop" "$APP_DIR/hieu.hz.desktop"
install -m 644 "$SCRIPT_DIR/hz.png" "$ICON_DIR/hz.png"
install -m 644 "$SCRIPT_DIR/LICENSE-MIT" "$SCRIPT_DIR/LICENSE-APACHE" "$DOC_DIR/"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi

echo "Đã cài đặt thành công Gia Lô tại $BIN_DIR/hz"
echo "Chạy ứng dụng bằng lệnh: hz (hoặc mở từ menu ứng dụng)."

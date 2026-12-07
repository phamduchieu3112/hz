#!/usr/bin/env bash
set -euo pipefail

if [ "$(id -u)" -ne 0 ] && [ -f "/usr/local/bin/hz" ] && command -v sudo >/dev/null 2>&1; then
    exec sudo bash "$0" "$@"
fi

rm -f /usr/local/bin/hz \
      /usr/local/share/applications/hieu.hz.desktop \
      /usr/local/share/icons/hicolor/256x256/apps/hz.png \
      "$HOME/.local/bin/hz" \
      "$HOME/.local/share/applications/hieu.hz.desktop" \
      "$HOME/.local/share/icons/hicolor/256x256/apps/hz.png" \
      /usr/local/share/doc/hz/LICENSE-MIT /usr/local/share/doc/hz/LICENSE-APACHE \
      "$HOME/.local/share/doc/hz/LICENSE-MIT" "$HOME/.local/share/doc/hz/LICENSE-APACHE"

echo "Đã gỡ cài đặt Gia Lô."

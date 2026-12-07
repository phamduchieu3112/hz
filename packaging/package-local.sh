#!/usr/bin/env bash
# Build and package Gia Lô locally on macOS (.dmg) or Linux (.tar.gz)
# without mutating tracked packaging templates (which keep the 0.0.0 sentinel).
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VER="$(cargo metadata --locked --no-deps --format-version 1 \
  | python3 -c 'import json,sys; d=json.load(sys.stdin); print(next(p["version"] for p in d["packages"] if p["name"]=="hz"))')"

echo "=== Building Gia Lô v${VER} ==="
mkdir -p dist

OS_NAME="$(uname -s)"
if [[ "$OS_NAME" == "Darwin" ]]; then
  ARCH="$(uname -m)"
  if [[ "$ARCH" == "arm64" ]]; then
    TARGET="aarch64-apple-darwin"
    TOOLCHAIN="$ROOT_DIR/packaging/macos/toolchain-arm64.cmake"
    SWIFT_TARGETS="arm64-apple-macosx11.0"
    DMG_OUT="dist/hz-${VER}-macos-arm64.dmg"
  else
    TARGET="x86_64-apple-darwin"
    TOOLCHAIN="$ROOT_DIR/packaging/macos/toolchain-x86_64.cmake"
    SWIFT_TARGETS="x86_64-apple-macosx11.0"
    DMG_OUT="dist/hz-${VER}-macos-x86_64.dmg"
  fi

  MACOSX_DEPLOYMENT_TARGET="11.0" \
  LIBOPUS_STATIC="1" LIBOPUS_NO_PKG="1" OPUS_STATIC="1" OPUS_NO_PKG="1" \
  CMAKE_TOOLCHAIN_FILE="$TOOLCHAIN" \
    cargo build --release --locked --target "$TARGET" --bin hz

  STAGE_DIR="$(mktemp -d)"
  trap 'rm -rf "$STAGE_DIR"' EXIT

  mkdir -p "$STAGE_DIR/Gia Lô.app/Contents/MacOS" "$STAGE_DIR/Gia Lô.app/Contents/Resources"
  cp "target/${TARGET}/release/hz" "$STAGE_DIR/Gia Lô.app/Contents/MacOS/hz"
  chmod +x "$STAGE_DIR/Gia Lô.app/Contents/MacOS/hz"

  env -u HISTORY_CODEC_ASSETS SWIFT_TARGETS="$SWIFT_TARGETS" \
    bash native/macos/build-native-helpers.sh "$STAGE_DIR/Gia Lô.app"

  cp packaging/macos/Info.plist "$STAGE_DIR/Gia Lô.app/Contents/Info.plist"
  plutil -replace CFBundleShortVersionString -string "$VER" "$STAGE_DIR/Gia Lô.app/Contents/Info.plist"
  plutil -replace CFBundleVersion -string "$VER" "$STAGE_DIR/Gia Lô.app/Contents/Info.plist"
  printf 'APPL????' > "$STAGE_DIR/Gia Lô.app/Contents/PkgInfo"

  cp packaging/macos/AppIcon.icns LICENSE-MIT LICENSE-APACHE "$STAGE_DIR/Gia Lô.app/Contents/Resources/"
  xattr -cr "$STAGE_DIR/Gia Lô.app" || true
  codesign --force --sign - "$STAGE_DIR/Gia Lô.app/Contents/Helpers/DailyNotifier.app"
  codesign --force --deep --sign - "$STAGE_DIR/Gia Lô.app"
  ln -s /Applications "$STAGE_DIR/Applications"

  hdiutil create -volname "Gia Lô" -srcfolder "$STAGE_DIR" -ov -fs HFS+ -format UDZO "$DMG_OUT"
  echo "=== Built $DMG_OUT ==="
else
  cargo build --release --locked --bin hz
  strip target/release/hz || true
  STAGE="hz-${VER}-linux-x86_64"
  STAGE_DIR="$(mktemp -d)"
  trap 'rm -rf "$STAGE_DIR"' EXIT
  mkdir -p "$STAGE_DIR/$STAGE"
  cp target/release/hz "$STAGE_DIR/$STAGE/hz"
  cp packaging/linux/install.sh "$STAGE_DIR/$STAGE/install.sh"
  cp packaging/linux/uninstall.sh "$STAGE_DIR/$STAGE/uninstall.sh"
  cp packaging/linux/hieu.hz.desktop "$STAGE_DIR/$STAGE/hieu.hz.desktop"
  cp src/assets/app_icon.png "$STAGE_DIR/$STAGE/hz.png"
  cp README.md LICENSE-MIT LICENSE-APACHE "$STAGE_DIR/$STAGE/"
  install -d "$STAGE_DIR/$STAGE/docs/assets"
  install -m 644 docs/assets/{app_icon_512.png,security-vi.svg,warning-vi.svg} "$STAGE_DIR/$STAGE/docs/assets/"
  chmod +x "$STAGE_DIR/$STAGE/hz" "$STAGE_DIR/$STAGE/install.sh" "$STAGE_DIR/$STAGE/uninstall.sh"
  tar -C "$STAGE_DIR" -czf "dist/${STAGE}.tar.gz" "$STAGE"
  echo "=== Built dist/${STAGE}.tar.gz ==="
fi

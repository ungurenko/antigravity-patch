#!/bin/bash
# Graviton: build the macOS app bundle from this fork.
# Usage: bash build_macos_app.sh   (result lands in ~/Applications/Гравитон.app)
set -eu

cd "$(dirname "$0")"
cargo build --release

APP="$HOME/Applications/Гравитон.app"
STAGE=$(mktemp -d "$HOME/Applications/.graviton.XXXXXX")
NEW="$STAGE/Гравитон.app"

mkdir -p "$NEW/Contents/MacOS" "$NEW/Contents/Resources"
install -m 0755 target/release/ag_unlocker "$NEW/Contents/MacOS/ag_unlocker"
install -m 0644 assets/AppIcon.icns "$NEW/Contents/Resources/AppIcon.icns"
cat > "$NEW/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDisplayName</key><string>Гравитон</string>
    <key>CFBundleName</key><string>Гравитон</string>
    <key>CFBundleExecutable</key><string>ag_unlocker</string>
    <key>CFBundleIdentifier</key><string>com.ungurenko.graviton</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleIconFile</key><string>AppIcon</string>
    <key>CFBundleShortVersionString</key><string>2.36.0</string>
    <key>CFBundleVersion</key><string>2.36.0</string>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

codesign -f -s - "$NEW" >/dev/null 2>&1 || true
xattr -dr com.apple.quarantine "$NEW" 2>/dev/null || true

# Replace the running app if it is open, then relaunch fresh.
pkill -f "Гравитон.app/Contents/MacOS/ag_unlocker" 2>/dev/null || true
sleep 1
rm -rf "$APP"
mv "$NEW" "$APP"
rm -rf "$STAGE"
echo "Установлено: $APP"
open "$APP"

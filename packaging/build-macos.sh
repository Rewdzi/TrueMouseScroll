#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "$ROOT_DIR/Cargo.toml")"
DIST_DIR="$ROOT_DIR/dist"
mkdir -p "$DIST_DIR"

# Run full unit + CoreGraphics + ObjC tests natively on macOS runner
cargo test --locked --manifest-path "$ROOT_DIR/Cargo.toml" --bin TrueMouseScroll

# Build Universal 2 binary (Apple Silicon arm64 + Intel x86_64)
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --locked --release --manifest-path "$ROOT_DIR/Cargo.toml" --bin TrueMouseScroll --target aarch64-apple-darwin
cargo build --locked --release --manifest-path "$ROOT_DIR/Cargo.toml" --bin TrueMouseScroll --target x86_64-apple-darwin

APP_DIR="$DIST_DIR/TrueMouseScroll.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

lipo -create \
  "$ROOT_DIR/target/aarch64-apple-darwin/release/TrueMouseScroll" \
  "$ROOT_DIR/target/x86_64-apple-darwin/release/TrueMouseScroll" \
  -output "$APP_DIR/Contents/MacOS/TrueMouseScroll"
chmod +x "$APP_DIR/Contents/MacOS/TrueMouseScroll"
"$APP_DIR/Contents/MacOS/TrueMouseScroll" --version

# Build macOS .icns icon from assets/TrueMouseScroll.ico (extract largest PNG frame)
ICONSET="$DIST_DIR/AppIcon.iconset"
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
python3 - "$ROOT_DIR/assets/TrueMouseScroll.ico" "$DIST_DIR/icon_base.png" <<'PYEOF'
import struct, sys
ico_path, out_png = sys.argv[1], sys.argv[2]
data = open(ico_path, "rb").read()
_, kind, count = struct.unpack_from("<HHH", data, 0)
best = None
for i in range(count):
    w, h, _, _, _, _, size, offset = struct.unpack_from("<BBBBHHII", data, 6 + i * 16)
    chunk = data[offset:offset + size]
    if chunk.startswith(b"\x89PNG\r\n\x1a\n"):
        dim = (256 if w == 0 else w) * (256 if h == 0 else h)
        if best is None or dim > best[0]:
            best = (dim, chunk)
if best:
    open(out_png, "wb").write(best[1])
PYEOF

if [[ -f "$DIST_DIR/icon_base.png" ]]; then
  for sz in 16 32 128 256; do
    sips -z "$sz" "$sz" "$DIST_DIR/icon_base.png" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
    sz2=$((sz * 2))
    sips -z "$sz2" "$sz2" "$DIST_DIR/icon_base.png" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$APP_DIR/Contents/Resources/AppIcon.icns" || true
  rm -rf "$ICONSET" "$DIST_DIR/icon_base.png"
fi

cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>True Mouse Scroll</string>
  <key>CFBundleDisplayName</key>
  <string>True Mouse Scroll</string>
  <key>CFBundleIdentifier</key>
  <string>com.rewdzi.TrueMouseScroll</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>TrueMouseScroll</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>LSUIElement</key>
  <true/>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

codesign --force --deep --sign - "$APP_DIR"

# Create drag-to-Applications DMG installer
DMG_STAGE="$DIST_DIR/dmg-stage"
rm -rf "$DMG_STAGE" "$DIST_DIR/TrueMouseScroll-macos.dmg"
mkdir -p "$DMG_STAGE"
cp -R "$APP_DIR" "$DMG_STAGE/"
ln -s /Applications "$DMG_STAGE/Applications"
hdiutil create -volname "True Mouse Scroll" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DIST_DIR/TrueMouseScroll-macos.dmg"
rm -rf "$DMG_STAGE"

ls -lh "$DIST_DIR/TrueMouseScroll-macos.dmg"

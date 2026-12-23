#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "$ROOT_DIR/Cargo.toml")"
DIST_DIR="$ROOT_DIR/dist"
mkdir -p "$DIST_DIR"

cargo test --locked --manifest-path "$ROOT_DIR/Cargo.toml" --bin TrueMouseScroll
cargo build --locked --release --manifest-path "$ROOT_DIR/Cargo.toml" --bin TrueMouseScroll

BIN_OUT="$ROOT_DIR/target/release/TrueMouseScroll"
chmod +x "$BIN_OUT"
"$BIN_OUT" --version

# 1) Universal Linux tarball installer archive (.tar.gz)
STAGE="$DIST_DIR/linux-pkg"
PKG_DIR="$STAGE/TrueMouseScroll-linux-x86_64"
rm -rf "$STAGE"
mkdir -p "$PKG_DIR"
cp "$BIN_OUT" "$PKG_DIR/true-mouse-scroll"
cp "$ROOT_DIR/README.md" "$PKG_DIR/README.md"
cp "$ROOT_DIR/LICENSE" "$PKG_DIR/LICENSE"

cat > "$PKG_DIR/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_SRC="$SCRIPT_DIR/true-mouse-scroll"
BIN_DST="/usr/local/bin/true-mouse-scroll"
UDEV_RULE="/etc/udev/rules.d/99-true-mouse-scroll.rules"
SERVICE_DST="/etc/systemd/system/true-mouse-scroll.service"

if [[ ! -f "$BIN_SRC" ]]; then
  echo "Error: true-mouse-scroll binary not found next to install.sh." >&2
  exit 1
fi

echo "Installing True Mouse Scroll for Linux..."
sudo install -Dm755 "$BIN_SRC" "$BIN_DST"

sudo tee "$UDEV_RULE" >/dev/null <<'RULE'
KERNEL=="uinput", MODE="0660", GROUP="input", OPTIONS+="static_node=uinput"
RULE

sudo modprobe uinput 2>/dev/null || true
sudo udevadm control --reload-rules 2>/dev/null || true
sudo udevadm trigger 2>/dev/null || true

if command -v systemctl >/dev/null 2>&1 && [[ -d /run/systemd/system ]]; then
  sudo tee "$SERVICE_DST" >/dev/null <<'UNIT'
[Unit]
Description=True Mouse Scroll - fixes faulty mouse wheel wrong-way glitches
After=multi-user.target

[Service]
Type=simple
ExecStart=/usr/local/bin/true-mouse-scroll
Restart=always
RestartSec=2

[Install]
WantedBy=multi-user.target
UNIT
  sudo systemctl daemon-reload
  sudo systemctl enable --now true-mouse-scroll.service
  echo "True Mouse Scroll installed and running as a systemd service."
  echo "Pause/stop anytime: sudo systemctl stop true-mouse-scroll"
else
  echo "Installed to $BIN_DST (systemd not active; run 'sudo true-mouse-scroll' to start)."
fi
EOF

cat > "$PKG_DIR/uninstall.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

echo "Uninstalling True Mouse Scroll..."
if command -v systemctl >/dev/null 2>&1 && [[ -d /run/systemd/system ]]; then
  sudo systemctl disable --now true-mouse-scroll.service 2>/dev/null || true
  sudo rm -f /etc/systemd/system/true-mouse-scroll.service
  sudo systemctl daemon-reload
fi

sudo rm -f /usr/local/bin/true-mouse-scroll
sudo rm -f /etc/udev/rules.d/99-true-mouse-scroll.rules
sudo udevadm control --reload-rules 2>/dev/null || true

echo "True Mouse Scroll uninstalled."
EOF

chmod +x "$PKG_DIR/true-mouse-scroll" "$PKG_DIR/install.sh" "$PKG_DIR/uninstall.sh"
TARBALL="$DIST_DIR/TrueMouseScroll-linux-x86_64.tar.gz"
tar -C "$STAGE" -czf "$TARBALL" TrueMouseScroll-linux-x86_64
rm -rf "$STAGE"

# 2) Debian/Ubuntu/Mint .deb package
if command -v dpkg-deb >/dev/null 2>&1; then
  DEB_ROOT="$DIST_DIR/deb-pkg"
  rm -rf "$DEB_ROOT"
  mkdir -p "$DEB_ROOT/DEBIAN" "$DEB_ROOT/usr/local/bin" "$DEB_ROOT/etc/systemd/system" "$DEB_ROOT/etc/udev/rules.d"
  install -Dm755 "$BIN_OUT" "$DEB_ROOT/usr/local/bin/true-mouse-scroll"
  cat > "$DEB_ROOT/etc/udev/rules.d/99-true-mouse-scroll.rules" <<'EOF'
KERNEL=="uinput", MODE="0660", GROUP="input", OPTIONS+="static_node=uinput"
EOF
  cat > "$DEB_ROOT/etc/systemd/system/true-mouse-scroll.service" <<'EOF'
[Unit]
Description=True Mouse Scroll - fixes faulty mouse wheel wrong-way glitches
After=multi-user.target

[Service]
Type=simple
ExecStart=/usr/local/bin/true-mouse-scroll
Restart=always
RestartSec=2

[Install]
WantedBy=multi-user.target
EOF
  cat > "$DEB_ROOT/DEBIAN/control" <<EOF
Package: true-mouse-scroll
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: amd64
Maintainer: Rewdzi <66337861+Rewdzi@users.noreply.github.com>
Description: Stops a faulty mouse wheel from randomly scrolling the wrong direction
 Reverses wrong-way mouse wheel glitches forward into the intended scroll
 direction using Linux evdev and uinput (works on Wayland and X11).
EOF
  cat > "$DEB_ROOT/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
modprobe uinput 2>/dev/null || true
udevadm control --reload-rules 2>/dev/null || true
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload
  systemctl enable --now true-mouse-scroll.service || true
fi
EOF
  cat > "$DEB_ROOT/DEBIAN/prerm" <<'EOF'
#!/bin/sh
set -e
if [ -d /run/systemd/system ]; then
  systemctl disable --now true-mouse-scroll.service 2>/dev/null || true
fi
EOF
  chmod 755 "$DEB_ROOT/DEBIAN/postinst" "$DEB_ROOT/DEBIAN/prerm"
  dpkg-deb --build "$DEB_ROOT" "$DIST_DIR/TrueMouseScroll-linux-x86_64.deb"
  rm -rf "$DEB_ROOT"
fi

ls -lh "$DIST_DIR"/TrueMouseScroll-linux-*

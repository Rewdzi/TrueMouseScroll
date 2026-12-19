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

sudo tee "$UDEV_RULE" >/dev/null <<'EOF'
KERNEL=="uinput", MODE="0660", GROUP="input", OPTIONS+="static_node=uinput"
EOF

sudo modprobe uinput 2>/dev/null || true
sudo udevadm control --reload-rules 2>/dev/null || true
sudo udevadm trigger 2>/dev/null || true

if command -v systemctl >/dev/null 2>&1 && [[ -d /run/systemd/system ]]; then
  sudo tee "$SERVICE_DST" >/dev/null <<'EOF'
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
  sudo systemctl daemon-reload
  sudo systemctl enable --now true-mouse-scroll.service
  echo "True Mouse Scroll installed and running as a systemd service."
  echo "Pause/stop anytime: sudo systemctl stop true-mouse-scroll"
else
  echo "Installed to $BIN_DST (systemd not active; run 'sudo true-mouse-scroll' to start)."
fi

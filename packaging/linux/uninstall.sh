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

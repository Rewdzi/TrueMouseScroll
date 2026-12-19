# True Mouse Scroll

<p align="center">
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Rewdzi/TrueMouseScroll"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest"><img alt="Downloads" src="https://img.shields.io/github/downloads/Rewdzi/TrueMouseScroll/total"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml/badge.svg"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe"><img alt="Download for Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-macos.dmg"><img alt="Download for macOS" src="https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-000000?logo=apple"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-linux-x86_64.tar.gz"><img alt="Download for Linux" src="https://img.shields.io/badge/Linux-Wayland%20%7C%20X11-FCC624?logo=linux&logoColor=black"></a>
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-green.svg"></a>
</p>

**Stops a faulty mouse wheel from randomly scrolling the wrong direction.**

<p align="center">
  <img src="assets/demo.gif" width="880" alt="Before and after comparison showing a worn mouse wheel jumping up on the left versus True Mouse Scroll keeping downward scrolling smooth on the right">
</p>

Fixes faulty scroll wheels caused by worn rotary encoders on Windows, macOS, and Linux (common on Logitech, Razer, Corsair, SteelSeries, and other mice). Reverses wrong-way glitches back into your intended scroll direction instead of stopping your scroll.

## Features & Fixes

- **Reverses glitches forward:** Flips glitches back into the intended scroll direction instead of stopping the scroll, so scrolling never freezes or stutters compared to other solutions.
- **Keeps scroll distance consistent:** When a faulty scroll wheel glitches or stops mid-scroll, your natural scroll distance can feel inconsistent. This fixes that by remembering the distance of your 3 previous scrolls.
- **Fast direction changes with no error lockups:** Switches smoothly when you deliberately scroll the other way instead of trapping you in the old wrong direction.
- **Built-in visual scroll tester and live log:** Test your wheel in real time and see how many glitches were fixed right from the taskbar icon.
- **Native Rust (~300 KB space, ~2 MB RAM).**
- **Proven on my own faulty scroll wheel (OFF vs. ON across 17 real recordings, 2,901 finger swipes):**
  - **OFF (raw mouse):** 81.3% glitch-free finger swipes (542 glitched — nearly 1 in 5 went the wrong way) and 93.41% notch accuracy (902 wrong-way individual scroll notches).
  - **ON (True Mouse Scroll):** **98.1% glitch-free finger swipes** (2,847 / 2,901) and **99.26% notch accuracy** (110 wrong-way individual scroll notches) — **90% fewer glitched finger swipes** and **88% fewer wrong-way notches**.

## Download

- **Windows:** [**Installer (`TrueMouseScrollSetup.exe`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe) (starts with Windows and includes an uninstaller) or [**Portable ZIP (`TrueMouseScroll-portable.zip`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-portable.zip). *Windows SmartScreen may warn because releases are unsigned.*
- **macOS (Beta):** [**Universal Installer (`TrueMouseScroll-macos.dmg`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-macos.dmg) (Apple Silicon & Intel) — drag to **Applications**, allow once in **System Settings > Privacy & Security**, and enable **Accessibility** permission on first launch. *(Built and verified in macOS CI; feedback welcome on real Mac hardware.)*
- **Linux (Wayland & X11):** [**Universal Installer (`TrueMouseScroll-linux-x86_64.tar.gz`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-linux-x86_64.tar.gz) (extract and run `./install.sh` — installs binary, udev rule, systemd auto-start, and `uninstall.sh`) or [**Debian/Ubuntu `.deb` (`TrueMouseScroll-linux-x86_64.deb`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-linux-x86_64.deb).

## Usage

- **Windows / macOS:** Click the taskbar or menu-bar icon to pause or resume anytime (for example, while gaming), open the visual scroll tester (Windows), view the live scroll log, or check for updates.
- **Windows admin apps:** Won't work inside apps running as Administrator unless you also run this as admin (right-click `TrueMouseScroll.exe`, **Properties**, **Compatibility**, check **Run this program as an administrator**).
- **Linux:** Runs automatically in the background via `systemd`. Pause or stop anytime with `sudo systemctl stop true-mouse-scroll`, or uninstall with `./uninstall.sh`.

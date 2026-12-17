# True Mouse Scroll

<p align="center">
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Rewdzi/TrueMouseScroll"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml/badge.svg"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-green.svg"></a>
</p>

**Stops a worn mouse wheel from randomly scrolling the wrong way.**

Fixes jumpy, bouncing, or erratic scroll wheels caused by worn rotary encoders (common on Logitech, Razer, and other mice). Flips wrong-direction jumps back into the way you are scrolling, with one-click pause from the taskbar.

<p align="center">
  <img src="assets/demo.gif" width="880" alt="Before and after comparison showing a worn mouse wheel jumping up on the left versus True Mouse Scroll keeping downward scrolling smooth on the right">
</p>

## Download

- [**Installer (`TrueMouseScrollSetup.exe`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe) — starts with Windows and includes an uninstaller.
- [**Portable ZIP (`TrueMouseScroll-portable.zip`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-portable.zip) — extract and run `TrueMouseScroll.exe`.

*(Windows SmartScreen may warn because releases are unsigned. Native Rust, ~2 MB RAM. To build from source, install Rust, open PowerShell in the project folder, and run `powershell -ExecutionPolicy Bypass -File build.ps1`.)*

## Usage

- **Click the taskbar icon** (left or right click) to pause/resume for games, change the reverse wait time (`0.5`–`1.5` sec), or view the live scroll log.
- **Admin apps:** Windows blocks non-admin tools from affecting admin windows. Right-click `TrueMouseScroll.exe`, open **Properties**, **Compatibility**, and check **Run this program as an administrator** if needed.

# True Mouse Scroll

<p align="center">
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Rewdzi/TrueMouseScroll"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml/badge.svg"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-green.svg"></a>
</p>

**Stops a worn Windows mouse wheel from randomly scrolling the wrong way.**

Instead of freezing when a worn wheel jumps backwards, True Mouse Scroll flips wrong-direction jumps back into the direction you are scrolling. Easy one-click pause from the taskbar button.

<p align="center">
  <img src="assets/demo.gif" width="880" alt="Before and after comparison showing a worn mouse wheel jumping up on the left versus True Mouse Scroll keeping downward scrolling smooth on the right">
</p>

## Download

- [**Installer (`TrueMouseScrollSetup.exe`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe) — installs for your account, starts with Windows, and includes a normal uninstaller.
- [**Portable ZIP (`TrueMouseScroll-portable.zip`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-portable.zip) — extract and run `TrueMouseScroll.exe` directly.

*(Windows SmartScreen may warn because releases are unsigned. Built in native Rust — runs at ~2 MB RAM with no runtime required. To build from source, install Rust and run `./build.ps1`.)*

## How it works

- **Flips wrong jumps instead of freezing:** Any accidental reverse scroll while you are scrolling is flipped 1-for-1 into your current direction.
- **Natural direction changes:** Pause for ~1.2 seconds (adjustable) to reverse with a single click, or flick 3+ clicks the other way to reverse immediately.
- **Left-click or right-click the taskbar icon:** Pause/resume for games, toggle auto-fix, change the reverse wait time (`0.5`–`1.5` sec), or view the live scroll log.

## Notes

- **Apps running as Administrator:** Windows blocks non-admin tools from affecting admin windows. If you need it inside an admin app, right-click `TrueMouseScroll.exe`, open **Properties -> Compatibility**, and check **Run this program as an administrator**.
- **Anti-cheat games:** Use **Exit** from the taskbar menu before launching games with strict kernel anti-cheat.

## License

MIT License — see [LICENSE](LICENSE). Created and maintained by **Rewdzi** (originally based on MIT-licensed ScrollRevive).

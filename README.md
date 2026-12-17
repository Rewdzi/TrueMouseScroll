# True Mouse Scroll

<p align="center">
  <img src="assets/TrueMouseScroll.png" width="150" alt="True Mouse Scroll icon">
</p>

<p align="center">
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Rewdzi/TrueMouseScroll"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml/badge.svg"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-green.svg"></a>
</p>

**Stops a worn Windows mouse wheel from randomly scrolling the wrong way.**

When a mouse wheel wears out, scrolling down occasionally jumps up (and vice versa). Most fixes just block those bad jumps, which makes pages stutter or freeze. **True Mouse Scroll** flips wrong-direction jumps back into the direction you are actually scrolling so everything stays smooth.

**No AutoHotkey. No admin rights. No telemetry. Easy one-click pause for games.**

<p align="center">
  <img src="assets/before-after.gif" width="880" alt="Before and after comparison showing a worn mouse wheel jumping up on the left versus True Mouse Scroll keeping downward scrolling smooth on the right">
</p>

## What it does

- **Fixes wrong jumps instead of freezing:** While you are scrolling, any wrong-direction jump is flipped straight into the direction you are scrolling (1-for-1, no extra scrolling added).
- **Handles double-jumps and pauses:** Requires 3 clicks in the opposite direction to reverse mid-scroll, and briefly checks the first scroll after a pause so worn wheels do not jump backwards when you start scrolling again.
- **Natural direction changes:** Stop scrolling for about a second (1.2s default, adjustable) to reverse with a single click, or flick 3+ clicks the other way to reverse immediately.
- **Stays active reliably:** Runs the Windows mouse hook on its own dedicated thread and automatically recovers after sleep, lock screen, or tray usage.

## Download & Install

[**Download Installer (`TrueMouseScrollSetup.exe`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe)
·
[**Download Portable ZIP**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-portable.zip)
·
[All releases](https://github.com/Rewdzi/TrueMouseScroll/releases)

Run `TrueMouseScrollSetup.exe`:
- Installs only for your Windows user account (no administrator rights needed).
- Optionally starts automatically at sign-in (with a 5-second delay so mouse utilities load first).
- Registers in Windows **Installed apps** for clean uninstallation.

*Releases are unsigned, so Windows SmartScreen may show a warning. You can also build directly from source in two seconds using Windows' built-in .NET compiler.*

## Tray Menu

Right-click the True Mouse Scroll icon in the system tray to:

- **Enabled (uncheck for games)** — pause or resume instantly anytime.
- **Auto-fix wrong ticks (keep scrolling)** — flips glitch ticks into your current direction (uncheck to block/drop them instead).
- **Wait time before reversing** — choose how long to wait after stopping before a single opposite click reverses direction (`0.5` to `1.5` sec, default `1.2` sec).
- **Auto-adjust wait time** — optional adaptive timing mode.
- **Show live scroll log** — inspect the last 100 scroll events in real time (double-click the tray icon to open directly).

<p align="center">
  <img src="assets/diagnostics.png" width="820" alt="True Mouse Scroll live scroll log window">
</p>

## Privacy

- Zero network connections and zero telemetry.
- Does not log keystrokes, clicks, cursor coordinates, window titles, or app names.
- The 100-event scroll log lives only in RAM and disappears on exit.

## Build & Test from Source

Zero external SDKs or package managers required. Uses the .NET Framework compiler already included with Windows 10 and 11:

```powershell
./build.ps1
```

This compiles `TrueMouseScroll.exe`, runs the automated test suite, builds `TrueMouseScrollSetup.exe` and `TrueMouseScroll-portable.zip`, and writes `SHA256SUMS.txt` into `dist/`.

## Notes & Limitations

- Windows 10 and Windows 11 (vertical wheel and `Ctrl+Scroll` zoom).
- Because it runs without administrator rights, Windows prevents it from filtering inside apps explicitly launched **Run as Administrator**.
- For games with strict kernel anti-cheat, use **Exit** from the tray menu before launching.

## License

MIT License — see [LICENSE](LICENSE). Created and maintained by **Rewdzi** (originally based on MIT-licensed ScrollRevive).

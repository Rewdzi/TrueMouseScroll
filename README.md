# True Mouse Scroll

<p align="center">
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Rewdzi/TrueMouseScroll"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/Rewdzi/TrueMouseScroll/total"></a>
  <a href="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/Rewdzi/TrueMouseScroll/actions/workflows/build.yml/badge.svg"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-green.svg"></a>
</p>

**Stops a worn mouse wheel from randomly scrolling the wrong way.**

<p align="center">
  <img src="assets/demo.gif" width="880" alt="Before and after comparison showing a worn mouse wheel jumping up on the left versus True Mouse Scroll keeping downward scrolling smooth on the right">
</p>

Fixes faulty scroll wheels caused by worn rotary encoders on Windows 10 and 11 (common on Logitech, Razer, Corsair, SteelSeries, and other mice). Flips wrong-way glitches forward into the intended scroll direction instead of halting your scroll.

## Features & Fixes

- **Fixes wrong-way scrolls with `0 ms` delay:** Flips glitches into the intended scroll direction instead of halting the scroll, so pages never freeze or stutter.
- **Keeps scroll distance consistent:** When a faulty scroll wheel glitches mid-scroll, it fills in the missing distance automatically without overshooting tiny scrolls.
- **Stops repeated wrong-way glitches:** Catches several wrong-way glitches in a row — even right at the start of a scroll — without flipping your direction.
- **Fast direction changes with no lockups:** Switches smoothly when you deliberately scroll the other way instead of trapping you in the old direction.
- **Zero delay while reading slowly:** Adapts to slow reading so every scroll moves the page immediately instead of hesitating after short pauses.
- **Built-in visual scroll tester and live log:** Test your wheel in real time and see how many glitches were fixed right from the taskbar icon.
- **Native Rust (~300 KB, ~2 MB RAM):** Standalone Windows app with no AutoHotkey, Python, or .NET needed, no admin required for normal apps, zero tracking, and no update nags.
- **Proven on a real faulty scroll wheel (before vs. after):** Tested across 17 real recordings (2,901 finger swipes, 14,700+ individual scroll notches):
  - **Before:** 81.3% clean finger swipes (542 glitched — nearly 1 in 5 went the wrong way; 902 wrong-way notches).
  - **After:** **98.1% clean finger swipes** (2,847 / 2,901) and **99.26% accuracy** (110 wrong-way notches) — **90% fewer glitched finger swipes**.

## Compared to Other Windows Scroll Wheel Fixes

| Capability | True Mouse Scroll | Block-Only Tray Fixes *(e.g. ScrollRevive, scroll-fix)* | AutoHotkey Scripts *(e.g. scroll-wheel-debouncer)* | Python / Admin Hook Tools *(e.g. WheelScrollFixer)* |
| :--- | :--- | :--- | :--- | :--- |
| **Glitch handling** | **Flips glitches forward (`0 ms`)** | Halts/drops glitches (pages stall or stutter) | Drops glitches or uses a manual direction-lock toggle | Halts/drops glitches |
| **Keeps scroll distance consistent** | **Yes** (fills in missing distance automatically) | No | No | No |
| **Stops repeated wrong-way glitches** | **Yes** (even at the start of a scroll) | Basic 1–2 glitch handling | Phantom filter / 130 ms sleep | `< 50 ms` check / start check |
| **Zero delay while reading slowly** | **Yes** | No | No | No |
| **Visual scroll tester & live log** | **Both built into tray** | Log only or none | None | Settings UI only |
| **Runtime & footprint** | **Native Rust (~300 KB, ~2 MB RAM)** | .NET / compiled binary | Requires AutoHotkey v2 | Python / standalone bundle |
| **Admin rights required** | **No** (optional for admin apps) | No | No | Yes (UAC prompt) |

## Download

- [**Installer (`TrueMouseScrollSetup.exe`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe) — starts with Windows and includes an uninstaller.
- [**Portable ZIP (`TrueMouseScroll-portable.zip`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-portable.zip) — extract and run `TrueMouseScroll.exe`.

*Windows SmartScreen may warn because releases are unsigned.*

## Usage

- **Click the taskbar icon** to pause or resume anytime (for example, while gaming), open the visual scroll tester, view the live scroll log, or check for updates.
- **Admin apps:** Won't work inside apps running as Administrator unless you also run this as admin (right-click `TrueMouseScroll.exe`, **Properties**, **Compatibility**, check **Run this program as an administrator**).

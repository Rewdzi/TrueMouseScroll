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

Fixes faulty scroll wheels caused by worn rotary encoders on Windows 10 and 11 (common on Logitech, Razer, Corsair, SteelSeries, and other mice). Reverses wrong-way glitches back into your intended scroll direction instead of stopping your scroll.

## Features & Fixes

- **Reverses glitches forward:** Flips glitches back into the intended scroll direction instead of stopping the scroll, so scrolling never freezes or stutters compared to other solutions.
- **Keeps scroll distance consistent:** When a faulty scroll wheel glitches or stops mid-scroll, your natural scroll distance can feel inconsistent. This fixes that by remembering the distance of your 3 previous scrolls.
- **Fast direction changes with no error lockups:** Switches smoothly when you deliberately scroll the other way instead of trapping you in the old wrong direction.
- **Built-in visual scroll tester and live log:** Test your wheel in real time and see how many glitches were fixed right from the taskbar icon.
- **Native Rust (~300 KB space, ~2 MB RAM).**
- **Proven on my own faulty scroll wheel (OFF vs. ON across 17 real recordings, 2,901 finger swipes):**
  - **OFF (raw mouse):** 81.3% glitch-free finger swipes (542 glitched — nearly 1 in 5 went the wrong way) and 93.41% notch accuracy (902 wrong-way individual scroll notches).
  - **ON (True Mouse Scroll):** **98.1% glitch-free finger swipes** (2,847 / 2,901) and **99.26% notch accuracy** (110 wrong-way individual scroll notches) — **90% fewer glitched finger swipes** and **88% fewer wrong-way notches**.

## True Mouse Scroll vs. Other Fixes

| Feature | ![True Mouse Scroll](https://img.shields.io/badge/True_Mouse_Scroll-2ea043?style=flat-square) | Other Fixes |
| :--- | :--- | :--- |
| **Wrong-way glitches** | ✅ **Reverses glitches forward (`0 ms`)** | ❌ Stops or drops glitches (scroll freezes or stutters) |
| **Scroll distance** | ✅ **Keeps distance consistent** (matches last 3 scrolls) | ❌ Short or uneven scrolls when glitches happen |
| **Direction changes** | ✅ **Fast switching with no error lockups** | ⚠️ Fixed wait timers, false flips, or manual toggles |
| **Slow reading** | ✅ **Zero delay while reading slowly** | ❌ Pauses or hesitates after short breaks |
| **Built-in tools** | ✅ **Visual scroll tester & live log in tray** | ❌ None, or basic log only |
| **Size & runtime** | ✅ **Native Rust (~300 KB, ~2 MB RAM)** | ⚠️ Needs .NET, Python, or AutoHotkey installed |
| **Admin rights** | ✅ **Not required** (optional for admin apps) | ⚠️ Some require Admin / UAC prompt |

## Download

- [**Installer (`TrueMouseScrollSetup.exe`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe) — starts with Windows and includes an uninstaller.
- [**Portable ZIP (`TrueMouseScroll-portable.zip`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-portable.zip) — extract and run `TrueMouseScroll.exe`.

*Windows SmartScreen may warn because releases are unsigned.*

## Usage

- **Click the taskbar icon** to pause or resume anytime (for example, while gaming), open the visual scroll tester, view the live scroll log, or check for updates.
- **Admin apps:** Won't work inside apps running as Administrator unless you also run this as admin (right-click `TrueMouseScroll.exe`, **Properties**, **Compatibility**, check **Run this program as an administrator**).

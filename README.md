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

Fixes erratic scroll wheels caused by worn rotary encoders on Windows 10 and 11 (common on Logitech, Razer, Corsair, SteelSeries, and other mice). Instead of just deleting glitch ticks and making pages stall, True Mouse Scroll flips wrong-direction glitches forward into the direction you are actually scrolling.

## Features & Fixes

- **Flips wrong-direction glitches forward (`0 ms` delay):** Most scroll fixes simply drop reverse ticks, causing pauses and missed lines. True Mouse Scroll converts mid-scroll glitch ticks straight into your intended direction immediately (with an optional block-only mode).
- **Consistent swipe distance:** When a worn encoder drops notches or misfires mid-flick, True Mouse Scroll tracks your recent clean swipe distance and smoothly tops up short glitched swipes so every flick travels a natural distance — while automatically skipping tiny 1–2 notch reading nudges and cancelling the instant you scroll again.
- **Multi-tick glitch burst & phase-recovery protection:** Handles 2–4 tick reverse glitch bursts and worn-encoder startup/post-pause phase slips (where a wheel fires 1–2 wrong ticks before catching) without flipping your scroll direction backwards.
- **Fast direction switches with zero lockups:** Recognizes intentional direction changes immediately (crisp 3-tick, 4-tick, and 5-tick inline switches plus multi-swipe tracking), so reversing direction feels responsive instead of staying trapped in the old direction.
- **Smart Slow-Reading Mode:** Automatically detects steady slow reading and skips unnecessary mid-pause holds up to `700 ms`, keeping slow page reading instant (`0 ms` delay) while still guarding longer pauses.
- **Built-in Visual Scroll Tester & Live Scroll Log:** Test your wheel directly from the taskbar icon with an interactive visual scroll tester (F1/F2 intent tracking, wrong-way flash detection, and CSV recording) plus a real-time scroll event log.
- **Native Rust, ultra-lightweight, no dependencies:** Single ~300 KB native Windows executable using ~2 MB RAM — no AutoHotkey, Python, or .NET runtime required, no admin prompt needed for normal apps, zero telemetry, automatic hook recovery after sleep or lock screens, and manual-only update checks.
- **Verified on real failing hardware:** Tuned and regression-tested across 17 real-world worn-encoder recordings (2,901 swipes, 14,700+ ticks) with **99.26% intended-direction accuracy**, zero wrong-direction top-ups, and 100% up/down symmetry.

## Compared to Other Windows Scroll Wheel Fixes

| Capability | True Mouse Scroll | Block-Only Tray Fixes *(e.g. ScrollRevive, scroll-fix)* | AutoHotkey Scripts *(e.g. scroll-wheel-debouncer)* | Python / Admin Hook Tools *(e.g. WheelScrollFixer)* |
| :--- | :--- | :--- | :--- | :--- |
| **Glitch handling** | **Flips wrong ticks forward (`0 ms`)** or blocks | Drops/blocks ticks (pages stutter or stall) | Drops ticks or requires manual direction-lock toggle | Drops ticks (fixed/strict window) |
| **Restores lost swipe distance** | **Yes** (adaptive rolling pace top-ups) | No | No | No |
| **Multi-tick burst & phase-slip recovery** | **Yes** (2–4 tick bursts & leading-glitch recovery) | Basic single/2-tick reversal | Phantom burst filter / 130 ms sleep | `< 50 ms` check / start check |
| **Smart Slow-Reading Mode (`0 ms`)** | **Yes** | No | No | No |
| **Built-in Visual Scroll Tester & Live Log** | **Both built into tray** | Log only or none | None | Settings UI only |
| **Runtime & footprint** | **Native Rust (~300 KB, ~2 MB RAM)** | .NET / compiled binary | Requires AutoHotkey v2 | Python / standalone bundle |
| **Admin rights required** | **No** (optional for admin apps) | No | No | Yes (UAC prompt) |

## Download

- [**Installer (`TrueMouseScrollSetup.exe`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScrollSetup.exe) — starts with Windows and includes an uninstaller.
- [**Portable ZIP (`TrueMouseScroll-portable.zip`)**](https://github.com/Rewdzi/TrueMouseScroll/releases/latest/download/TrueMouseScroll-portable.zip) — extract and run `TrueMouseScroll.exe`.

*Windows SmartScreen may warn because releases are unsigned.*

## Usage

- **Click the taskbar icon** to pause or resume anytime (for example, while gaming), open the visual scroll tester, view the live scroll log, or check for updates.
- **Admin apps:** Won't work inside apps running as Administrator unless you also run this as admin (right-click `TrueMouseScroll.exe`, **Properties**, **Compatibility**, check **Run this program as an administrator**).

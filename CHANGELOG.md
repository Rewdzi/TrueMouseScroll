# Changelog

## 1.0.1 - 2026-12-18

- Left-clicking the taskbar tray icon now opens the menu (in addition to right-click).
- Simplified README and added tip for apps running as Administrator.

## 1.0.0 - 2026-12-18

- Initial release of **True Mouse Scroll**.
- Zero-delay 1-for-1 auto-correction that flips wrong-direction glitch ticks into your current scroll direction instead of freezing.
- 3-tick fast reversal rule during active scrolling to block double-tick reverse bursts without flipping scroll direction.
- 95 ms post-pause swipe-start guard so worn encoders do not jump backwards when re-engaging after a reading pause.
- Dedicated high-priority Windows `WH_MOUSE_LL` hook thread, separate `SendInput` worker thread, and self-healing cursor/sleep/unlock watchdog.
- Plain-English tray menu with one-click pause for games, configurable wait times (`0.5`–`1.5` sec), and live in-memory scroll log.
- Per-user no-admin installer, portable ZIP, SHA-256 checksums, and automated test suite.

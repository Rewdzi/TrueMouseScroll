# Changelog

## 2.2.3 - 2027-01-01

- **Fixed short 2-notch reading direction switches (`>= 450 ms`) in Discord and browsers:**
  - Allowed clean 2-notch opposite swipes after a `>= 450 ms` reading pause (`inter-tick <= 120 ms`) to release cleanly in the new direction instead of flipping backwards (`450–599 ms`) or freezing silently (`600–1,199 ms`), using low initial confidence (`2` ticks) so a lone post-pause glitch never locks out the next swipe.
  - Raised the post-`450 ms` switch-zone hold from `95 ms` to `115 ms` (`SWITCH_HOLD_CONFIRM_MS = 115`), keeping slower `~110 ms` reading ticks together cleanly without dropping the first notch.
  - Verified across all 22 real-world recordings (`3,885` swipes, `64` unit tests, `0` frozen swipes, `480 / 480` = `100.00%` fired top-up count accuracy, `100%` UP/DOWN symmetry).
- **Faster CI security audits:**
  - Switched the `Security Audit` workflow from compiling `cargo-audit` from source to installing the prebuilt RustSec `cargo-audit` binary, cutting PR audit time from ~3.5 minutes down to ~15 seconds and removing the Node 20 deprecation warning.

## 2.2.2 - 2027-01-01

- **Eliminated multi-swipe direction lockups on repeated encoder phase-recovery swipes:**
  - Added consecutive phase-recovery tracking (`W/WW -> [65–120 ms] -> R`): when two consecutive swipes produce leading old-direction glitches followed by a `65–120 ms` recovery notch in the opposite direction, the filter now flips immediately instead of wiping reversal debt and getting stuck for 4–5 swipes.
- **Fixed false backward inversions during slower reading direction switches (`>= 450 ms`):**
  - Raised the post-`450 ms` switch-zone hold window from `75 ms` to `95 ms` (`SWITCH_HOLD_CONFIRM_MS = 95`), stopping natural `~80 ms` reading inter-tick gaps from expiring mid-swipe and flipping real notches backwards.
- **Verified across all 21 real-world recordings (`3,697` swipes, `63` unit tests):**
  - Zero regressions across all 21 recordings (`99.32%` notch accuracy, `100.00%` fired top-up count accuracy across `452 / 452` swipes, `0` overshoots, `0` shorts, `0` wrong-direction top-ups, `100%` UP/DOWN symmetry).

## 2.2.1 - 2026-12-21

- **100% exact top-up distance accuracy (zero overshoots, zero partial shorts):**
  - Added per-swipe top-up credit accounting (`swipe_topup_credit`) so late raw wheel ticks arriving inside a swipe after distance top-ups already filled the target are absorbed instead of overshooting.
  - Resumed unfinished paced top-ups cleanly whenever mid-swipe wheel activity interrupts them, reaching `428 / 428` (`100.00%`) exact fired top-up count accuracy with `0` overshoots, `0` shorts, and `0` wrong-direction top-ups across all 19 real-world recordings.
  - Lowered single-swipe consistent-distance activation from 5 to 4 notches (`TOPUP_SINGLE_SWIPE_MIN = 4`) and allowed rapid `< 300 ms` `R -> [65–120 ms] -> W` glitches to top up cleanly without affecting switch guards.
- **Higher direction-switch accuracy (`99.39%` notch accuracy across all 19 recordings, `3,501 / 3,558` glitch-free swipes):**
  - Preserved cumulative opposite-tick counts when an expired swipe-start probe is released alongside pending opposite ticks, preventing backward flashes on follow-up direction-switch swipes.
  - Extended crisp `W -> [<= 35 ms] -> W -> [65–120 ms] -> R` phase-recovery detection down to `>= 320 ms` swipe gaps (`FAST_4_REVERSAL_MIN_GAP_MS`), catching dirty fast direction switches on the first swipe with zero added latency.
- **Documentation:**
  - Added the SignPath Foundation **Code signing policy** and updated README proof benchmarks to all 19 real recordings (`3,558` finger swipes).

## 2.2.0 - 2026-12-20

- **Added native Linux support (Wayland & X11):**
  - Built a native Rust `evdev` + `uinput` daemon sharing the exact `ScrollFilter` core, supporting automatic USB/Bluetooth mouse hot-plugging, paired `REL_WHEEL` + `REL_WHEEL_HI_RES` output, zero-copy cursor/button passthrough, and clean `SIGINT`/`SIGTERM` ungrab.
  - Added both a universal Linux installer archive (`TrueMouseScroll-linux-x86_64.tar.gz` with `install.sh` / `uninstall.sh`) and a Debian/Ubuntu `.deb` package (`TrueMouseScroll-linux-x86_64.deb`) with `udev` rules and `systemd` auto-start.
- **Added native macOS support (Apple Silicon & Intel Universal, Beta):**
  - Built a native Rust `CGEventTap` + `NSStatusBar` menu bar app sharing the exact `ScrollFilter` core, automatically passing continuous Trackpad/Magic Mouse scrolling through untouched while filtering discrete faulty mouse wheels.
  - Packaged as a Universal 2 `.app` bundle inside a drag-to-Applications DMG installer (`TrueMouseScroll-macos.dmg`) with zero extra dependencies or impact on Windows binary size/RAM.
- **Multi-OS GitHub Actions CI & clickable OS download badges:**
  - Upgraded Build and Release workflows to compile, test, and package native installers on Windows, Ubuntu Linux, and macOS runners automatically, and linked the Windows, macOS, and Linux README badges directly to each OS installer.

## 2.1.17 - 2026-12-20

- **Faster crisp 4-tick direction switches (`300–319 ms`)**:
  - Added immediate inline 4-tick reversal at `>= 300 ms` when all inter-tick gaps are crisp (`<= 30 ms`, `CRISP_4_INLINE_MIN_GAP_MS = 300 ms`, `CRISP_4_INLINE_MAX_TICK_MS = 30 ms`), catching fast 4-tick reversals cleanly on tick 4 without false-flipping slower glitch bursts.
- **Eliminated wrong-direction 1-tick rapid top-ups (`0` across all 17 real recordings)**:
  - Raised the 1-tick rapid top-up wait from `60 ms` to `80 ms` (`RAPID_1TICK_TOPUP_MIN_WAIT_MS = 80 ms`), preventing wrong-way distance top-ups from firing before a slow `~66 ms` second tick on an intentional direction switch.
  - Cuts wrong ticks on the latest website recording by `60%` (`10` down to `4`, `99.62%`) and raises 17-dataset accuracy to `99.26%` (`2,847 / 2,901` clean swipes, `0` wrong-direction top-ups, `0 ms` clean p90 filter lag).

## 2.1.16 - 2026-12-20

- **Fixed slow-reading wrong-direction flips and multi-swipe lockups**:
  - Narrowed post-pause second probe tick capture from `55 ms` to `35 ms` (`PROBE_POST_PAUSE_SECOND_TICK_MAX_GAP_MS = 35 ms`), preventing slow `~50 ms` reading ticks followed by a single glitch from triggering a false direction reversal.
  - Required crisp `<= 50 ms` inter-tick cadence on `R -> [65–120 ms] -> W -> W` expiry recovery (`RWW_EXPIRY_MAX_TICK_GAP_MS = 50 ms`), preventing slow `~63 ms` double-glitch bursts from flipping direction.
  - Preserved `swipe_start_gap_ms` when re-entering pending inside a post-pause opposite swipe (`pending_first_gap_ms = since_prev_raw.max(swipe_start_gap_ms)`), fixing slow `> 100 ms` second ticks on intentional switches.
- **Smart Slow-Reading Mode (`0 ms` lag on steady slow reading)**:
  - Tracks clean inter-tick cadence (`recent_tick_gaps`, 12-tick window); when steady slow reading is detected (median `>= 35 ms` across `>= 4` samples and `>= 8` same-direction ticks in a row), raises the pause-probe threshold from `380 ms` to `700 ms`.
  - Cuts slow-reading clean swipe median lag from `65 ms` down to `0 ms` (overall clean p90 from `29 ms` to `18 ms`, glitch median from `45 ms` to `0 ms`) while maintaining `99.20%` accuracy across all 16 real recordings (`2,713` swipes, `0` multi-swipe lockups, `0` wrong-direction top-ups).

## 2.1.15 - 2026-12-19

- **Eliminated remaining 3-swipe direction lockups with zero added delay**:
  - Extended the rapid hold from `45 ms` to `65 ms` strictly when `4` opposite ticks are already pending (`RAPID_4TICK_HOLD_CONFIRM_MS = 65 ms`) and allowed same-swipe continuity to flip on the 5th opposite tick even after an earlier split, preventing `~45 ms` final-tick slowdowns from flipping 5-tick reversals backwards.
  - Preserved cumulative opposite-tick counts on `W -> W -> [65–120 ms] -> R` phase-recovery swipes and `>= 280 ms` 2-tick opposite swipes, preventing 3-swipe consecutive lockups during fast switching.
  - Raised the post-`400 ms` 3-tick reversal inter-tick tolerance from `40 ms` to `45 ms` (`CRISP_TICK_MAX_GAP_MS = 45 ms`).
- **Eliminated wrong-direction consistent-distance top-ups (`0` across all 14 real recordings)**:
  - Suppressed distance top-ups on `3+` pure-opposite bursts, `W/WW -> [65–120 ms] -> R` recoveries, and consecutive opposite swipes (`cum_prior_at_swipe_start > 0`), cutting wrong ticks on the latest website recording by `62%` (`39` down to `15`) and reaching `99.13%` across all 14 real datasets (`2,456` swipes).

## 2.1.14 - 2026-12-19

- **Eliminated multi-swipe direction lockups when reversing quickly**:
  - Restored unconditional 5-tick reversals at any rapid cadence (`RAPID_CADENCE_REVERSAL_TICKS = 5`, removing the `< 290 ms` 6-tick threshold that blocked fast 5-tick direction switches).
  - Lowered the 4-tick fast-reversal threshold from `350 ms` to `320 ms` (`FAST_4_REVERSAL_MIN_GAP_MS = 320 ms`), catching fast `324–349 ms` 4-tick switches on the first swipe without splitting across `~48 ms` inter-tick gaps.
  - Preserved and restored cumulative multi-swipe reversal counts whenever a split opposite swipe reaches `3+` ticks (`swipe_rolled_back_cum`), preventing back-to-back opposite swipes from ever getting stuck in the previous direction.
- **Eliminated 1-tick backward nudges on `280–299 ms` direction switches**:
  - Narrowed `0 ms` instant forward conversion to `< 280 ms` (`INSTANT_RAPID_MAX_GAP_MS = 280 ms`), cutting wrong ticks on the latest real-website benchmark by two-thirds (`42` down to `14`, `98.88%`) and reaching `99.21%` across all 13 real recordings (`0` wrong-direction top-ups, faster `86 ms` p90 switch response).

## 2.1.13 - 2026-12-19

- **Higher intended-direction accuracy (`99.33%` across all 12 real datasets, `0` wrong-direction top-ups)**:
  - Raised the rapid continuous `< 290 ms` reversal threshold to `6` ticks (`RAPID_CONTINUOUS_REVERSAL_TICKS = 6`, `RAPID_CONTINUOUS_MAX_GAP_MS = 290 ms`), blocking 5-tick rapid mid-scroll glitches (`270 ms` cadence) without touching any real direction switch.
  - Added same-swipe opposite-tick continuity across early `45 ms` rapid hold expiries (`50–60 ms` mid-swipe tick gaps now still flip cleanly on the 5th tick instead of converting backwards).
  - Preserved cumulative opposite-tick state on ambiguous `W -> [65–120 ms] -> R` recoveries so the next swipe never fires a backward instant-convert, and prevented rapid `< 350 ms` reversals or `4+` opposite-tick bursts from arming or firing wrong-direction distance top-ups.
- **Lower direction-switch and glitch-hold input delay**:
  - Added immediate inline crisp 3-tick direction switching at `>= 350 ms` (`CRISP_INLINE_MIN_GAP_MS = 350 ms`, inter-tick `<= 35 ms`), cutting average switch lag by `~4–5 ms` (`p90: 98 ms -> 92 ms`).
  - Shortened `PROBE_GUARD_MS` (`115 -> 100 ms`), `POST_PAUSE_GUARD_MS` (`125 -> 105 ms`), post-pause 2nd probe tick capture (`75 -> 55 ms`), `TOPUP_IDLE_MS` (`40 -> 30 ms`), and `TOPUP_PACE_MS` (`5 -> 4 ms`).
- **More natural, consistent glitched scroll distance (`65.2% -> 78%` landing in the natural `4–6` tick range)**:
  - Fixed a bug where fresh mid-swipe wheel events could prematurely fire or permanently cancel unstarted idle top-ups, cutting both short `<= 3` tick stutters (`-30%`) and `>= 7` tick overshoots (`-57%`), while extending consistent-distance coverage cleanly up to `TOPUP_MAX_GAP_MS = 450 ms`.

## 2.1.12 - 2026-12-19

- Eliminated backward red-flash ticks on fast `310–346 ms` direction switches in browsers by narrowing rapid `0 ms` instant-convert to `< 300 ms` (`INSTANT_RAPID_MAX_GAP_MS = 300`).
- Cut direction-switch and glitch-hold latency even further: `SWITCH_ZONE_MS = 450 ms` (3-tick fast reversals start at `>= 450 ms`), `PROBE_TRIGGER_GAP_MS = 380 ms`, `RAPID_HOLD_CONFIRM_MS = 45 ms`, `HOLD_CONFIRM_MS = 75 ms`, `TOPUP_IDLE_MS = 40 ms`, and `TOPUP_PACE_MS = 5 ms`.
- Added immediate inline 3-tick `W -> [65–120 ms] -> R -> R -> R` switch reversal (`RWW_SWITCH_MIN_GAP_MS = 300 ms`), eliminating `~180 ms` stalls and backward flips on dirty fast direction switches.
- Prevented consistent-distance top-ups from firing on ambiguous `1 old-dir -> [65–120 ms] -> 1 new-dir` recovery swipes, cutting wrong-direction web ticks nearly in half (`53` down to `27` across 429 swipes).

## 2.1.11 - 2026-12-19

- Cut glitch correction latency by ~5x (`115 ms` median down to **`0 ms`** instant start, `22.7 ms` average across all 6 labeled benchmarks):
  - Instant `0 ms` forward conversion on the first opposite tick of a rapid continuous swipe (`< 350 ms` gap) when direction is locked.
  - Shortened rapid hold expiry from `115 ms` to `55 ms` (`85 ms` after slower pauses), top-up idle wait from `100 ms` to `50 ms`, and top-up pacing from `14 ms` to `6 ms` per notch.
  - Added scoped `1 ms` Windows timer resolution (`timeBeginPeriod(1)`) strictly while active holds or replay bursts are in flight (released immediately when idle for zero power overhead).

## 2.1.10 - 2026-12-19

- Restored the full Visual Scroll Diagnostic Page inside the taskbar **Visual scroll tester** window: exact 6 flat buttons (`UP (F1)`, `DOWN (F2)`, `Flag (F3)`, `Restart`, `Cancel / Discard`, `Start Recording` / `Stop & Save`) with full `RAW` / `INJ` / `PAGE_SCROLL` CSV recording saved to `scroll-diagnostic.csv` on `Stop & Save`.

## 2.1.9 - 2026-12-19

- Replaced classic Win32 gray buttons in the **Visual scroll tester** with custom rounded dark-mode buttons (`UP (F1)`, `DOWN (F2)`, `Reset`, `Close` — removed the redundant `Any (Esc)` button) with emerald/sky active states, hover feedback, hand cursor, and ClearType typography.

## 2.1.8 - 2026-12-19

- Added a built-in **Visual scroll tester** window toggled directly from the taskbar menu (checked when open, unchecked when closed), featuring a 166-item scrollable list with live direction indicator, `UP (F1)` / `DOWN (F2)` wrong-way flash, and live glitch-fix / top-up counters.
- Stopped rapid `< 350 ms` 1–2 tick glitches from accumulating multi-swipe reversal debt onto later swipes, eliminating back-to-back false flips during noisy continuous scrolling (`99.51%` on the latest 1,127-tick diagnostic trace, zero regressions across all recordings).
- Widened the 2-tick startup/post-pause swipe-start probe window from `65 ms` to `75 ms` (`PROBE_SECOND_TICK_MAX_GAP_MS = 75`) to catch slower `W -> W -> R` startup glitches.

## 2.1.7 - 2026-12-19

- Raised the continuous-scrolling 4-tick glitch guard from `280 ms` to `350 ms` (`FAST_4_REVERSAL_MIN_GAP_MS = 350`), preventing 4-tick mid-scroll encoder bursts from falsely flipping direction during steady `~300–350 ms` swiping while keeping instant 5-tick reversals at any speed and 4-tick reversals at `>= 350 ms`.
- Allowed **Keep scroll distance consistent** to arm immediately after a single clean `5+` tick swipe in a new direction (rather than waiting for 2 clean swipes), eliminating short glitched swipes right after a direction switch without risking wrong-direction top-ups.

## 2.1.6 - 2026-12-19

- Added **Keep scroll distance consistent** (enabled by default, toggleable in the taskbar menu): tracks the rolling median of the last 3 clean same-direction swipes (capped at 6 ticks) and smoothly paces extra ticks (14 ms apart) on short glitched swipes during continuous scrolling (`< 420 ms` gap), automatically skipping small 1–3 tick nudges, post-pause swipes, and cancelling immediately on any new scroll input.
- Required 5 opposite ticks to flip direction during rapid continuous scrolling (`< 280 ms` gap) while keeping 4-tick reversals at `>= 280 ms`, eliminating mid-scroll 4-tick glitch bursts without slowing intentional direction switches.

## 2.1.5 - 2026-12-18

- Restored unconditional 4-notch rapid reversals (`SUSTAINED_REVERSAL_TICKS = 4`) at any gap and tick cadence, eliminating false backward flips during fast 4-notch direction changes while keeping 3-notch glitch filtering, 2-tick `>= 420 ms` `WWR` phase-recovery probing, and `3 ms` replay burst spacing.

## 2.1.4 - 2026-12-18

- Spaced multi-tick `SendInput` replay bursts by `3 ms` (and after passing raw ticks) so Windows delivers every replayed `WM_MOUSEWHEEL` notch cleanly without dropping sub-millisecond overlapping events.
- Extended two-tick `W -> W -> [65-120 ms] -> R` swipe-start phase-recovery probing to all pauses `>= 420 ms` (previously only `>= 1000 ms`), catching dirty mid-pause direction switches before any wrong-direction ticks leak.
- Required at least `3` opposite ticks in the breaking swipe for multi-swipe cumulative lock breaks so consecutive 1–2 tick glitches during continuous scrolling no longer false-flip, and raised rapid stuttering `< 350 ms` bursts (`> 50 ms` gap) to `6` ticks.

## 2.1.3 - 2026-12-18

- Upgraded swipe-start probing at launch and after pauses (`>= 1000 ms`) to catch two-tick `W -> W -> [65-120 ms] -> R` phase recoveries before emitting any wrong-direction ticks, and fixed `R -> [65-120 ms] -> W -> W` expiry recovery when the second tick is slower than `35 ms`.
- Replaced blanket 4-tick reversal with cadence-aware crisp reversal detection (`4` crisp `<= 40 ms` notches after `>= 350 ms`, `3` crisp notches on expiry after `>= 400 ms`, `5` crisp notches across back-to-back swipes on expiry, and `5` notches at any gap/speed) while resetting cumulative glitch debt on confirmed in-flight bounces.
- Verified at `99.80%` overall intended direction across all 8 real-world recordings (`4,045` notches: `100.00%` on 7 of 8 datasets including `213/213` on mixed natural-break scrolling, `251/254` on the master dataset with `0` freezes).

## 2.1.2 - 2026-12-18

- Recognized sudden direction swaps earlier: lowered rapid reversal from 5 notches to 4, shortened the 3-notch switch window from `850 ms` to `600 ms`, shortened cumulative lock break from 7 notches to 6, and narrowed the backward reset zone to `500 ms`.

## 2.1.1 - 2026-12-18

- Lowered the swipe-start probe gap from `500 ms` to `420 ms` (with a `35 ms` tight recovery window) and added unconfirmed `R -> [65-120 ms] -> W -> W` switch recovery so natural 1-glitch direction switches never push backwards.
- Verified at `99.66%` notch accuracy (`211/213` clean swipes, `0` frozen) on natural-break mixed scrolling while preserving `100%` across all single-direction traces.

## 2.1.0 - 2026-12-18

- Added encoder phase-recovery detection (`65–120 ms` wrong-to-right recovery pattern) and a 1-frame swipe-start probe after pauses (`>= 500 ms`) to eliminate swipe-start glitches during direction switches.
- Tuned reset zone (`600 ms`), switch zone (`850 ms`), hold window (`115 ms`), and confirmed-bounce counter rollback (reaching 98.8% notch accuracy and 0 frozen swipes on the 1,164-notch real-world benchmark, and 100% across all 6 single-direction and mixed traces).
- Removed the experimental `Fill skipped notches on glitched swipes` option to keep scrolling strictly 1-for-1.

## 2.0.8 - 2026-12-18

- Eliminated frozen swipes during continuous scrolling by converting held opposite-direction glitch bursts forward within the 500 ms finger-lift reset zone.
- Allowed clean 3-notch direction reversals after a >= 500 ms pause and required 2 real same-direction notches in the current swipe before instant-converting mid-swipe bounces.

## 2.0.7 - 2026-12-18

- Hold the first opposite notch at the start of a new swipe (gap >= 150 ms) instead of instant-converting backwards, eliminating wrong-way jerks when intentionally reversing direction while keeping zero-delay mid-swipe glitch flipping.
- Tuned swipe confirmation thresholds (5 ticks mid-scroll, 3 ticks after pause, 7 cumulative, 85 ms hold window) against a 1,164-notch real-world benchmark dataset.

## 2.0.6 - 2026-12-18

- Fixed a bug where `Fill skipped notches on glitched swipes` could push backwards on a short opposite-direction swipe trying to reverse.
- Stopped converting opposite ticks backwards once 3 opposite ticks accumulate, and prevented a single stray tick from wiping reversal progress.

## 2.0.5 - 2026-12-18

- Added a manual `Check for updates...` option to the taskbar menu (stays 100% offline unless clicked).

## 2.0.4 - 2026-12-18

- Catch 2-tick post-pause glitch bursts and 3-tick mid-scroll glitch bursts by raising fast-reversal confirmation to 4 ticks (3 ticks after a pause, 6 cumulative across swipes).

## 2.0.3 - 2026-12-18

- Set executable `FileDescription` to `True Mouse Scroll` so Windows Task Manager displays the app name instead of the tagline.

## 2.0.2 - 2026-12-18

- Increased the post-pause guard window from 95 ms to 125 ms to catch slower swipe-start glitches after a pause.
- Added an optional taskbar toggle (`Fill skipped notches on glitched swipes`, off by default) that tops up short glitched swipes toward 6 notches once a swipe ends.
- Removed unused asset files and generator scripts from the repository.

## 2.0.1 - 2026-12-18

- Fixed a wrong-direction lock bug where a short glitch burst after a pause or consecutive short swipes in the opposite direction could keep getting flipped backwards.
- Direction now requires 3 confirmed ticks before locking, and 5 cumulative opposite ticks across swipes always break a lock.
- Fixed the uninstaller leaving an empty install folder behind when launched from inside the install directory.

## 2.0.0 - 2026-12-18

- Rewrote True Mouse Scroll and its installer in native Win32 Rust (`windows-sys`), cutting private memory usage from ~27 MB to ~2 MB.
- Added automatic tray-icon restoration if Windows Explorer restarts (`TaskbarCreated`).
- Preserved full 1-for-1 zero-delay glitch correction, 3-tick fast reversal, 95 ms post-pause guard, dedicated hook/injection threads, self-healing hook watchdog, and left-click/right-click taskbar menu.

## 1.0.1 - 2026-12-18

- Left-clicking the taskbar tray icon now opens the menu (in addition to right-click).
- Simplified README and added tip for apps running as Administrator.

## 1.0.0 - 2026-12-18

- Initial release of **True Mouse Scroll**.

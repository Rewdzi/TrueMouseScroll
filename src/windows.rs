use crate::filter::{ScrollFilter, DEFAULT_LOCK_MS};
use crate::tester;
use std::ffi::OsStr;
use std::fs;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, GetStockObject, COLOR_WINDOW, DEFAULT_CHARSET, DEFAULT_GUI_FONT,
    FIXED_PITCH, FW_NORMAL, HFONT,
};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
    THREAD_PRIORITY_HIGHEST,
};
use windows_sys::Win32::UI::Controls::EM_SETSEL;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_WHEEL, MOUSEINPUT,
};
use windows_sys::Win32::UI::Shell::{
    ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallNextHookEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos, GetMessageW, KillTimer,
    LoadCursorW, LoadIconW, MessageBoxW, MoveWindow, PeekMessageW, PostMessageW, PostQuitMessage,
    PostThreadMessageW, RegisterClassW, RegisterWindowMessageW, SendMessageW, SetForegroundWindow,
    SetTimer, SetWindowTextW, SetWindowsHookExW, ShowWindow, TrackPopupMenuEx, TranslateMessage,
    UnhookWindowsHookEx, CW_USEDEFAULT, ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_MULTILINE,
    ES_READONLY, HHOOK, HICON, IDC_ARROW, IDI_APPLICATION, IDYES, MB_ICONERROR, MB_ICONINFORMATION,
    MB_OK, MB_YESNO, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG,
    MSLLHOOKSTRUCT, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PM_NOREMOVE, SW_HIDE, SW_RESTORE,
    SW_SHOW, SW_SHOWNORMAL, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, WH_MOUSE_LL, WM_APP,
    WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_LBUTTONUP, WM_MOUSEWHEEL, WM_NULL, WM_POWERBROADCAST,
    WM_QUIT, WM_RBUTTONUP, WM_SETFONT, WM_SIZE, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSW,
    WS_CAPTION, WS_CHILD, WS_HSCROLL, WS_MINIMIZEBOX, WS_OVERLAPPEDWINDOW, WS_SYSMENU,
    WS_THICKFRAME, WS_VISIBLE, WS_VSCROLL, WTS_CONSOLE_CONNECT, WTS_SESSION_UNLOCK,
};

const WM_APP_TRAY: u32 = WM_APP + 1;
const WM_APP_REHOOK: u32 = WM_APP + 2;
const TIMER_WATCHDOG: usize = 1;
const TIMER_LOG_REFRESH: usize = 2;
const LLMHF_INJECTED: u32 = 0x0000_0001;
const INJECTED_SIGNATURE: usize = 0x544D_5301;
const CF_UNICODETEXT: u32 = 13;

// Tray menu command IDs
const CMD_ENABLED: u32 = 1001;
const CMD_AUTOFIX: u32 = 1002;
const CMD_ADAPTIVE: u32 = 1003;
const CMD_CONSISTENT_DIST: u32 = 1004;
const CMD_LOCK_500: u32 = 1010;
const CMD_LOCK_800: u32 = 1011;
const CMD_LOCK_1000: u32 = 1012;
const CMD_LOCK_1200: u32 = 1013;
const CMD_LOCK_1500: u32 = 1014;
const CMD_SHOW_LOG: u32 = 1020;
const CMD_RESET_LOG: u32 = 1021;
const CMD_SCROLL_TESTER: u32 = 1022;
const CMD_CHECK_UPDATES: u32 = 1030;
const CMD_EXIT: u32 = 1099;
const RELEASES_URL: &str = "https://github.com/Rewdzi/TrueMouseScroll/releases/latest";

// Log window child control IDs
const CTRL_EDIT: isize = 2001;
const CTRL_COPY: isize = 2002;
const CTRL_RESET: isize = 2003;
const CTRL_CLOSE: isize = 2004;

struct SharedState {
    filter: Mutex<ScrollFilter>,
    wake: Condvar,
    start: Instant,
}

static STATE: OnceLock<SharedState> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(true);
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);
static CHECKING_UPDATES: AtomicBool = AtomicBool::new(false);
static INJECT_LEAD_GAP: AtomicBool = AtomicBool::new(false);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static LAST_HOOK_ACTIVITY_MS: AtomicI64 = AtomicI64::new(0);
static TOTAL_HOOK_RECOVERIES: AtomicU64 = AtomicU64::new(0);
static HOOK_HANDLE: Mutex<isize> = Mutex::new(0);

static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
static TRAY_ICON_HANDLE: AtomicI64 = AtomicI64::new(0);
static LOG_WINDOW_HANDLE: AtomicI64 = AtomicI64::new(0);
static LOG_EDIT_HANDLE: AtomicI64 = AtomicI64::new(0);
static LOG_MONO_FONT: AtomicI64 = AtomicI64::new(0);
static LAST_CURSOR: Mutex<Option<(i32, i32)>> = Mutex::new(None);

pub(crate) fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn elapsed_ms() -> i64 {
    STATE
        .get()
        .map(|s| s.start.elapsed().as_millis() as i64)
        .unwrap_or(0)
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub(crate) fn settings_path(name: &str) -> PathBuf {
    exe_dir().join(name)
}

fn read_manual_lock_ms() -> i32 {
    fs::read_to_string(settings_path("lock-ms.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .filter(|&v| (50..=2000).contains(&v))
        .unwrap_or(DEFAULT_LOCK_MS)
}

fn read_adaptive_mode() -> bool {
    fs::read_to_string(settings_path("mode.txt"))
        .map(|s| s.trim().eq_ignore_ascii_case("adaptive"))
        .unwrap_or(false)
}

fn read_forward_convert() -> bool {
    fs::read_to_string(settings_path("smooth.txt"))
        .map(|s| !s.trim().eq_ignore_ascii_case("off"))
        .unwrap_or(true)
}

fn read_consistent_distance() -> bool {
    fs::read_to_string(settings_path("consistent-distance.txt"))
        .map(|s| !s.trim().eq_ignore_ascii_case("off"))
        .unwrap_or(true)
}

fn write_setting(name: &str, value: &str) {
    let _ = fs::write(settings_path(name), value);
}

pub fn run() {
    if std::env::args()
        .nth(1)
        .map(|a| a.eq_ignore_ascii_case("--startup"))
        .unwrap_or(false)
    {
        thread::sleep(Duration::from_secs(5));
    }

    let mutex_name = wide("TrueMouseScroll-9C4E1B2A");
    let mutex_handle = unsafe { CreateMutexW(null(), 1, mutex_name.as_ptr()) };
    if mutex_handle.is_null() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if !mutex_handle.is_null() {
            unsafe { CloseHandle(mutex_handle) };
        }
        return;
    }

    let manual_lock = read_manual_lock_ms();
    let adaptive = read_adaptive_mode();
    let forward_convert = read_forward_convert();
    let consistent_distance = read_consistent_distance();

    let mut filter = ScrollFilter::new(adaptive, manual_lock, forward_convert);
    filter.consistent_distance_mode = consistent_distance;

    let _ = STATE.set(SharedState {
        filter: Mutex::new(filter),
        wake: Condvar::new(),
        start: Instant::now(),
    });

    if !start_worker_threads() {
        let msg = wide("True Mouse Scroll could not start its mouse hook.");
        let title = wide("True Mouse Scroll");
        unsafe {
            MessageBoxW(null_mut(), msg.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
            CloseHandle(mutex_handle);
        }
        return;
    }

    run_ui_loop();
    cleanup();
    unsafe { CloseHandle(mutex_handle) };
}

fn start_worker_threads() -> bool {
    let ready = std::sync::Arc::new((Mutex::new(Option::<bool>::None), Condvar::new()));
    let ready_clone = ready.clone();

    thread::Builder::new()
        .name("TrueMouseScroll-Hook".into())
        .spawn(move || hook_thread_main(ready_clone))
        .expect("spawn hook thread");

    let (lock, cvar) = &*ready;
    let mut guard = lock.lock().unwrap();
    let deadline = Duration::from_secs(5);
    while guard.is_none() {
        let (g, res) = cvar.wait_timeout(guard, deadline).unwrap();
        guard = g;
        if res.timed_out() {
            return false;
        }
    }
    if *guard != Some(true) {
        return false;
    }

    thread::Builder::new()
        .name("TrueMouseScroll-Inject".into())
        .spawn(injection_thread_main)
        .expect("spawn inject thread");

    true
}

fn install_hook() -> HHOOK {
    unsafe {
        let hmod = GetModuleHandleW(null());
        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), hmod, 0)
    }
}

fn hook_thread_main(ready: std::sync::Arc<(Mutex<Option<bool>>, Condvar)>) {
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let mut msg: MSG = zeroed();
        PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
        HOOK_THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);

        let mut hhook = install_hook();
        *HOOK_HANDLE.lock().unwrap() = hhook as isize;
        LAST_HOOK_ACTIVITY_MS.store(elapsed_ms(), Ordering::Relaxed);

        {
            let (lock, cvar) = &*ready;
            *lock.lock().unwrap() = Some(!hhook.is_null());
            cvar.notify_all();
        }

        if hhook.is_null() {
            return;
        }

        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_APP_REHOOK {
                if !hhook.is_null() {
                    UnhookWindowsHookEx(hhook);
                }
                hhook = install_hook();
                *HOOK_HANDLE.lock().unwrap() = hhook as isize;
                LAST_HOOK_ACTIVITY_MS.store(elapsed_ms(), Ordering::Relaxed);
                TOTAL_HOOK_RECOVERIES.fetch_add(1, Ordering::Relaxed);
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !hhook.is_null() {
            UnhookWindowsHookEx(hhook);
            *HOOK_HANDLE.lock().unwrap() = 0;
        }
    }
}

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let now = elapsed_ms();
        LAST_HOOK_ACTIVITY_MS.store(now, Ordering::Relaxed);
        if wparam as u32 == WM_MOUSEWHEEL {
            let info = &*(lparam as *const MSLLHOOKSTRUCT);
            let delta = ((info.mouseData >> 16) as u16) as i16 as i32;
            if delta != 0 {
                tester::record_hook_wheel(delta, info.flags, info.dwExtraInfo as u64, info.time);
            }
            if ENABLED.load(Ordering::Relaxed) {
                if (info.flags & LLMHF_INJECTED) != 0 && info.dwExtraInfo == INJECTED_SIGNATURE {
                    return CallNextHookEx(null_mut(), code, wparam, lparam);
                }
                if delta != 0 {
                    if let Some(state) = STATE.get() {
                        let (blocked, has_work, has_immediate) = {
                            let mut f = state.filter.lock().unwrap();
                            let b = f.process_wheel(delta, now);
                            (b, f.has_pending_work(), f.has_immediate_injections())
                        };
                        if has_work {
                            if !blocked && has_immediate {
                                INJECT_LEAD_GAP.store(true, Ordering::Release);
                            }
                            state.wake.notify_one();
                        }
                        if blocked {
                            return 1;
                        }
                    }
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
}

struct HighResTimerGuard(bool);

impl HighResTimerGuard {
    fn set(&mut self, active: bool) {
        if active != self.0 {
            unsafe {
                if active {
                    timeBeginPeriod(1);
                } else {
                    timeEndPeriod(1);
                }
            }
            self.0 = active;
        }
    }
}

impl Drop for HighResTimerGuard {
    fn drop(&mut self) {
        self.set(false);
    }
}

fn injection_thread_main() {
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
    }
    let state = STATE.get().unwrap();
    let mut hi_res = HighResTimerGuard(false);
    loop {
        if SHUTTING_DOWN.load(Ordering::Relaxed) {
            break;
        }
        let to_inject: Vec<i32>;
        {
            let mut f = state.filter.lock().unwrap();
            loop {
                if SHUTTING_DOWN.load(Ordering::Relaxed) {
                    return;
                }
                let now = elapsed_ms();
                f.resolve_expired(now);
                let items = f.drain_injections();
                if !items.is_empty() {
                    hi_res.set(true);
                    to_inject = items;
                    break;
                }
                if let Some(wait_ms) = f.next_hold_wait_ms(now) {
                    hi_res.set(true);
                    let (g, _) = state
                        .wake
                        .wait_timeout(f, Duration::from_millis(wait_ms as u64))
                        .unwrap();
                    f = g;
                } else {
                    hi_res.set(false);
                    f = state.wake.wait(f).unwrap();
                }
            }
        }

        if ENABLED.load(Ordering::Relaxed) {
            // Space burst injections by 3 ms (and wait 3 ms after a passing raw tick) so Windows
            // delivers every WM_MOUSEWHEEL cleanly instead of dropping sub-millisecond overlaps.
            let need_lead = INJECT_LEAD_GAP.swap(false, Ordering::AcqRel);
            if need_lead {
                thread::sleep(Duration::from_millis(3));
            }
            for (idx, delta) in to_inject.into_iter().enumerate() {
                if idx > 0 {
                    thread::sleep(Duration::from_millis(3));
                }
                inject_wheel_delta(delta);
            }
        }
    }
}

fn inject_wheel_delta(delta: i32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: delta as u32,
                dwFlags: MOUSEEVENTF_WHEEL,
                time: 0,
                dwExtraInfo: INJECTED_SIGNATURE,
            },
        },
    };
    unsafe {
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn request_hook_reinstall() {
    let tid = HOOK_THREAD_ID.load(Ordering::SeqCst);
    if tid != 0 && !SHUTTING_DOWN.load(Ordering::Relaxed) {
        unsafe {
            PostThreadMessageW(tid, WM_APP_REHOOK, 0, 0);
        }
    }
}

fn check_hook_health() {
    let mut pt: POINT = unsafe { zeroed() };
    if unsafe { GetCursorPos(&mut pt) } == 0 {
        return;
    }
    let mut last = LAST_CURSOR.lock().unwrap();
    match *last {
        None => *last = Some((pt.x, pt.y)),
        Some((lx, ly)) if lx != pt.x || ly != pt.y => {
            *last = Some((pt.x, pt.y));
            drop(last);
            let silent = elapsed_ms() - LAST_HOOK_ACTIVITY_MS.load(Ordering::Relaxed);
            if silent > 2000 {
                request_hook_reinstall();
            }
        }
        _ => {}
    }
}

fn build_tooltip() -> String {
    if !ENABLED.load(Ordering::Relaxed) {
        return "True Mouse Scroll: paused".to_string();
    }
    let state = STATE.get().unwrap();
    let f = state.filter.lock().unwrap();
    let secs = f.active_lock_ms() as f64 / 1000.0;
    let label = if f.adaptive_mode {
        "auto"
    } else if f.forward_convert_mode {
        "active"
    } else {
        "block-only"
    };
    format!("True Mouse Scroll: {} ({:.1}s)", label, secs)
}

fn add_or_update_tray(hwnd: HWND, add: bool) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_APP_TRAY;
    nid.hIcon = TRAY_ICON_HANDLE.load(Ordering::Relaxed) as HICON;

    let tip = wide(&build_tooltip());
    let copy_len = tip.len().min(nid.szTip.len() - 1);
    nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);
    nid.szTip[copy_len] = 0;

    unsafe {
        Shell_NotifyIconW(if add { NIM_ADD } else { NIM_MODIFY }, &nid);
    }
}

fn remove_tray(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn show_tray_menu(hwnd: HWND) {
    let state = STATE.get().unwrap();
    let (adaptive, forward_convert, consistent_distance, manual_lock) = {
        let f = state.filter.lock().unwrap();
        (
            f.adaptive_mode,
            f.forward_convert_mode,
            f.consistent_distance_mode,
            f.manual_lock_ms,
        )
    };
    let is_enabled = ENABLED.load(Ordering::Relaxed);

    unsafe {
        let menu = CreatePopupMenu();
        let sub = CreatePopupMenu();

        let add_item = |m, id: u32, text: &str, checked: bool| {
            let w = wide(text);
            let flags = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
            AppendMenuW(m, flags, id as usize, w.as_ptr());
        };

        add_item(menu, CMD_ENABLED, "Enabled (uncheck for games)", is_enabled);
        add_item(menu, CMD_AUTOFIX, "Auto-fix wrong ticks (keep scrolling)", forward_convert);
        add_item(menu, CMD_CONSISTENT_DIST, "Keep scroll distance consistent", consistent_distance);
        add_item(menu, CMD_ADAPTIVE, "Auto-adjust wait time", adaptive);

        let presets = [
            (CMD_LOCK_500, 500, "0.5 sec"),
            (CMD_LOCK_800, 800, "0.8 sec"),
            (CMD_LOCK_1000, 1000, "1.0 sec"),
            (CMD_LOCK_1200, 1200, "1.2 sec (default)"),
            (CMD_LOCK_1500, 1500, "1.5 sec"),
        ];
        for (id, ms, label) in presets {
            add_item(sub, id, label, !adaptive && manual_lock == ms);
        }
        let sub_label = wide("Wait time before reversing");
        AppendMenuW(menu, MF_POPUP, sub as usize, sub_label.as_ptr());

        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        add_item(menu, CMD_SCROLL_TESTER, "Visual scroll tester", tester::is_open());
        add_item(menu, CMD_SHOW_LOG, "Show live scroll log", false);
        add_item(menu, CMD_RESET_LOG, "Reset scroll log", false);
        add_item(menu, CMD_CHECK_UPDATES, "Check for updates...", false);
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        add_item(menu, CMD_EXIT, "Exit", false);

        let mut pt: POINT = zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            hwnd,
            null(),
        ) as u32;
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);

        if cmd != 0 {
            handle_menu_command(hwnd, cmd);
        }
    }
}

fn handle_menu_command(hwnd: HWND, cmd: u32) {
    let state = STATE.get().unwrap();
    match cmd {
        CMD_ENABLED => {
            let next = !ENABLED.load(Ordering::Relaxed);
            ENABLED.store(next, Ordering::Relaxed);
            state.filter.lock().unwrap().reset_direction_state();
            add_or_update_tray(hwnd, false);
        }
        CMD_AUTOFIX => {
            let mut f = state.filter.lock().unwrap();
            f.forward_convert_mode = !f.forward_convert_mode;
            let on = f.forward_convert_mode;
            f.reset_direction_state();
            drop(f);
            write_setting("smooth.txt", if on { "on" } else { "off" });
            add_or_update_tray(hwnd, false);
        }
        CMD_CONSISTENT_DIST => {
            let mut f = state.filter.lock().unwrap();
            f.consistent_distance_mode = !f.consistent_distance_mode;
            let on = f.consistent_distance_mode;
            f.reset_direction_state();
            drop(f);
            write_setting("consistent-distance.txt", if on { "on" } else { "off" });
            add_or_update_tray(hwnd, false);
        }
        CMD_ADAPTIVE => {
            let mut f = state.filter.lock().unwrap();
            f.adaptive_mode = !f.adaptive_mode;
            let adaptive = f.adaptive_mode;
            f.reset_direction_state();
            drop(f);
            write_setting("mode.txt", if adaptive { "adaptive" } else { "manual" });
            add_or_update_tray(hwnd, false);
        }
        CMD_LOCK_500 | CMD_LOCK_800 | CMD_LOCK_1000 | CMD_LOCK_1200 | CMD_LOCK_1500 => {
            let ms = match cmd {
                CMD_LOCK_500 => 500,
                CMD_LOCK_800 => 800,
                CMD_LOCK_1000 => 1000,
                CMD_LOCK_1200 => 1200,
                _ => 1500,
            };
            {
                let mut f = state.filter.lock().unwrap();
                f.manual_lock_ms = ms;
                f.adaptive_mode = false;
                f.reset_direction_state();
            }
            write_setting("lock-ms.txt", &ms.to_string());
            write_setting("mode.txt", "manual");
            add_or_update_tray(hwnd, false);
        }
        CMD_SCROLL_TESTER => {
            tester::toggle(TRAY_ICON_HANDLE.load(Ordering::Relaxed) as HICON);
        }
        CMD_SHOW_LOG => show_log_window(),
        CMD_RESET_LOG => {
            state.filter.lock().unwrap().reset_diagnostics();
            refresh_log_window();
        }
        CMD_CHECK_UPDATES => start_update_check(),
        CMD_EXIT => unsafe {
            PostQuitMessage(0);
        },
        _ => {}
    }
}

fn show_log_window() {
    let existing = LOG_WINDOW_HANDLE.load(Ordering::Relaxed) as HWND;
    if !existing.is_null() {
        unsafe {
            ShowWindow(existing, SW_SHOW);
            ShowWindow(existing, SW_RESTORE);
            SetForegroundWindow(existing);
        }
        refresh_log_window();
        return;
    }

    unsafe {
        let hinst = GetModuleHandleW(null());
        let cls = wide("TrueMouseScrollLogClass");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(log_wnd_proc),
            hInstance: hinst,
            hIcon: TRAY_ICON_HANDLE.load(Ordering::Relaxed) as HICON,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_WINDOW + 1) as _,
            lpszClassName: cls.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);

        let title = wide("True Mouse Scroll — Live Scroll Log");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            880,
            600,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        LOG_WINDOW_HANDLE.store(hwnd as i64, Ordering::Relaxed);

        let edit_cls = wide("EDIT");
        let edit = CreateWindowExW(
            0,
            edit_cls.as_ptr(),
            null(),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_HSCROLL | ES_MULTILINE as u32 | ES_READONLY as u32 | ES_AUTOVSCROLL as u32 | ES_AUTOHSCROLL as u32,
            0,
            0,
            860,
            510,
            hwnd,
            CTRL_EDIT as _,
            hinst,
            null(),
        );
        LOG_EDIT_HANDLE.store(edit as i64, Ordering::Relaxed);

        let face = wide("Consolas");
        let mono = CreateFontW(
            -14, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, FIXED_PITCH as u32, face.as_ptr(),
        );
        LOG_MONO_FONT.store(mono as i64, Ordering::Relaxed);
        SendMessageW(edit, WM_SETFONT, mono as WPARAM, 1);

        let ui_font = GetStockObject(DEFAULT_GUI_FONT) as HFONT;
        let btn_cls = wide("BUTTON");
        for (id, label, x) in [
            (CTRL_COPY, "Copy report", 10),
            (CTRL_RESET, "Reset log", 125),
            (CTRL_CLOSE, "Close", 225),
        ] {
            let t = wide(label);
            let b = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                t.as_ptr(),
                WS_CHILD | WS_VISIBLE,
                x,
                520,
                105,
                28,
                hwnd,
                id as _,
                hinst,
                null(),
            );
            SendMessageW(b, WM_SETFONT, ui_font as WPARAM, 1);
        }

        layout_log_window(hwnd);
        SetTimer(hwnd, TIMER_LOG_REFRESH, 500, None);
        refresh_log_window();
    }
}

fn layout_log_window(hwnd: HWND) {
    unsafe {
        let mut rc: RECT = zeroed();
        GetClientRect(hwnd, &mut rc);
        let w = (rc.right - rc.left).max(200);
        let h = (rc.bottom - rc.top).max(120);
        let edit = LOG_EDIT_HANDLE.load(Ordering::Relaxed) as HWND;
        if !edit.is_null() {
            MoveWindow(edit, 0, 0, w, h - 44, 1);
        }
        let by = h - 36;
        for (id, x) in [(CTRL_COPY, 10), (CTRL_RESET, 125), (CTRL_CLOSE, 225)] {
            let btn = windows_sys::Win32::UI::WindowsAndMessaging::GetDlgItem(hwnd, id as i32);
            if !btn.is_null() {
                MoveWindow(btn, x, by, 105, 28, 1);
            }
        }
    }
}

fn refresh_log_window() {
    let edit = LOG_EDIT_HANDLE.load(Ordering::Relaxed) as HWND;
    if edit.is_null() {
        return;
    }
    let text = {
        let state = STATE.get().unwrap();
        let mut f = state.filter.lock().unwrap();
        f.build_diagnostics_report(elapsed_ms(), TOTAL_HOOK_RECOVERIES.load(Ordering::Relaxed))
    };
    let w = wide(&text);
    unsafe {
        SetWindowTextW(edit, w.as_ptr());
        SendMessageW(edit, EM_SETSEL, 0, 0);
    }
}

fn copy_report_to_clipboard() {
    let text = {
        let state = STATE.get().unwrap();
        let mut f = state.filter.lock().unwrap();
        f.build_diagnostics_report(elapsed_ms(), TOTAL_HOOK_RECOVERIES.load(Ordering::Relaxed))
    };
    let w = wide(&text);
    let bytes = w.len() * size_of::<u16>();
    unsafe {
        if OpenClipboard(null_mut()) != 0 {
            EmptyClipboard();
            let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if !hmem.is_null() {
                let dst = GlobalLock(hmem) as *mut u16;
                if !dst.is_null() {
                    std::ptr::copy_nonoverlapping(w.as_ptr(), dst, w.len());
                    GlobalUnlock(hmem);
                    SetClipboardData(CF_UNICODETEXT, hmem);
                }
            }
            CloseClipboard();
        }
    }
}

unsafe extern "system" fn log_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            layout_log_window(hwnd);
            0
        }
        WM_TIMER if wparam == TIMER_LOG_REFRESH => {
            refresh_log_window();
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as isize;
            if id == CTRL_COPY {
                copy_report_to_clipboard();
            } else if id == CTRL_RESET {
                if let Some(state) = STATE.get() {
                    state.filter.lock().unwrap().reset_diagnostics();
                }
                refresh_log_window();
            } else if id == CTRL_CLOSE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_LOG_REFRESH);
            let font = LOG_MONO_FONT.swap(0, Ordering::Relaxed) as HFONT;
            if !font.is_null() {
                DeleteObject(font);
            }
            LOG_EDIT_HANDLE.store(0, Ordering::Relaxed);
            LOG_WINDOW_HANDLE.store(0, Ordering::Relaxed);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn tray_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let taskbar_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
    if taskbar_msg != 0 && msg == taskbar_msg {
        add_or_update_tray(hwnd, true);
        return 0;
    }

    match msg {
        WM_APP_TRAY => {
            let event = (lparam & 0xFFFF) as u32;
            if event == WM_LBUTTONUP || event == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            0
        }
        WM_TIMER if wparam == TIMER_WATCHDOG => {
            check_hook_health();
            add_or_update_tray(hwnd, false);
            0
        }
        WM_POWERBROADCAST => {
            let ev = wparam as u32;
            if ev == PBT_APMRESUMEAUTOMATIC || ev == PBT_APMRESUMESUSPEND {
                request_hook_reinstall();
            }
            1
        }
        WM_WTSSESSION_CHANGE => {
            let ev = wparam as u32;
            if ev == WTS_SESSION_UNLOCK || ev == WTS_CONSOLE_CONNECT {
                request_hook_reinstall();
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_WATCHDOG);
            WTSUnRegisterSessionNotification(hwnd);
            remove_tray(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_ui_loop() {
    unsafe {
        let hinst = GetModuleHandleW(null());
        #[allow(clippy::manual_dangling_ptr)]
        let icon = LoadIconW(hinst, 1 as *const u16);
        let icon = if icon.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            icon
        };
        TRAY_ICON_HANDLE.store(icon as i64, Ordering::Relaxed);

        let tb = wide("TaskbarCreated");
        TASKBAR_CREATED_MSG.store(RegisterWindowMessageW(tb.as_ptr()), Ordering::Relaxed);

        let cls = wide("TrueMouseScrollTrayClass");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinst,
            hIcon: icon,
            lpszClassName: cls.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);

        let title = wide("True Mouse Scroll");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_THICKFRAME,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            return;
        }

        WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        add_or_update_tray(hwnd, true);
        SetTimer(hwnd, TIMER_WATCHDOG, 1000, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if tester::handle_hotkey(msg.hwnd, msg.message, msg.wParam) {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        tester::destroy();
        let log_win = LOG_WINDOW_HANDLE.load(Ordering::Relaxed) as HWND;
        if !log_win.is_null() {
            DestroyWindow(log_win);
        }
        DestroyWindow(hwnd);
    }
}

fn cleanup() {
    SHUTTING_DOWN.store(true, Ordering::SeqCst);
    if let Some(state) = STATE.get() {
        state.wake.notify_all();
    }
    let tid = HOOK_THREAD_ID.swap(0, Ordering::SeqCst);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
}

fn open_releases_page() {
    let op = wide("open");
    let url = wide(RELEASES_URL);
    unsafe {
        ShellExecuteW(null_mut(), op.as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}

fn parse_semver(tag: &str) -> Option<(u32, u32, u32)> {
    let trimmed = tag.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next()?.parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn extract_json_tag_name(body: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let start = body.find(key)? + key.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn fetch_latest_release_tag() -> Option<String> {
    unsafe {
        let agent = wide("TrueMouseScroll");
        let session = WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        WinHttpSetTimeouts(session, 5000, 5000, 5000, 5000);

        let host = wide("api.github.com");
        let conn = WinHttpConnect(session, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return None;
        }

        let verb = wide("GET");
        let path = wide("/repos/Rewdzi/TrueMouseScroll/releases/latest");
        let req = WinHttpOpenRequest(
            conn,
            verb.as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return None;
        }

        let mut result = None;
        if WinHttpSendRequest(req, null(), 0, null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(req, null_mut()) != 0
        {
            let mut status: u32 = 0;
            let mut status_size = size_of::<u32>() as u32;
            let ok_status = WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                &mut status as *mut u32 as *mut _,
                &mut status_size,
                null_mut(),
            ) != 0
                && status == 200;

            if ok_status {
                let mut body = Vec::with_capacity(8192);
                let mut buf = [0u8; 4096];
                loop {
                    let mut read: u32 = 0;
                    if WinHttpReadData(req, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut read) == 0
                        || read == 0
                    {
                        break;
                    }
                    body.extend_from_slice(&buf[..read as usize]);
                    if body.len() >= 65_536 {
                        break;
                    }
                }
                if let Ok(text) = std::str::from_utf8(&body) {
                    result = extract_json_tag_name(text);
                }
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        result
    }
}

fn start_update_check() {
    if CHECKING_UPDATES.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = thread::Builder::new()
        .name("TrueMouseScroll-UpdateCheck".into())
        .spawn(|| {
            let current = env!("CARGO_PKG_VERSION");
            let title = wide("True Mouse Scroll");
            match fetch_latest_release_tag() {
                Some(tag) if is_newer_version(&tag, current) => {
                    let clean_tag = tag.trim_start_matches(['v', 'V']);
                    let msg = wide(&format!(
                        "True Mouse Scroll v{} is available (you have v{}).\r\n\r\nOpen the download page?",
                        clean_tag, current
                    ));
                    let ans = unsafe {
                        MessageBoxW(null_mut(), msg.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONINFORMATION)
                    };
                    if ans == IDYES {
                        open_releases_page();
                    }
                }
                Some(_) => {
                    let msg = wide(&format!("You are already running the latest version (v{}).", current));
                    unsafe {
                        MessageBoxW(null_mut(), msg.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION);
                    }
                }
                None => {
                    let msg = wide(
                        "Could not check GitHub for updates right now.\r\n\r\nOpen the releases page in your browser?",
                    );
                    let ans = unsafe {
                        MessageBoxW(null_mut(), msg.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONINFORMATION)
                    };
                    if ans == IDYES {
                        open_releases_page();
                    }
                }
            }
            CHECKING_UPDATES.store(false, Ordering::SeqCst);
        });
}

#[cfg(test)]
mod abi_tests {
    use super::*;

    #[test]
    fn input_struct_size_matches_platform_abi() {
        let expected = if size_of::<usize>() == 8 { 40 } else { 28 };
        assert_eq!(size_of::<INPUT>(), expected);
    }

    #[test]
    fn release_tag_extraction_and_semver_comparison_work() {
        let sample = r#"{"id":1,"tag_name": "v2.1.0","draft":false}"#;
        assert_eq!(extract_json_tag_name(sample).as_deref(), Some("v2.1.0"));
        assert!(is_newer_version("v2.1.0", "2.0.5"));
        assert!(!is_newer_version("v2.0.5", "2.0.5"));
        assert!(!is_newer_version("v2.0.4", "2.0.5"));
    }
}

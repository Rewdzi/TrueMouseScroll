use std::fs;
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint, FillRect,
    GetStockObject, InvalidateRect, Rectangle, SelectObject, SetBkMode, SetTextColor,
    CLEARTYPE_QUALITY, DEFAULT_CHARSET, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, FW_BOLD, FW_NORMAL, HFONT, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_F1, VK_F2, VK_F3};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetCursor, SetForegroundWindow, SetTimer, ShowWindow,
    CW_USEDEFAULT, HICON, IDC_ARROW, IDC_HAND, SW_HIDE, SW_RESTORE, SW_SHOW, WM_CLOSE, WM_DESTROY,
    WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_PAINT, WM_SETCURSOR, WM_SIZE, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

use crate::{settings_path, wide};

const MAX_ITEMS: f64 = 166.0;
const START_POS: f64 = 83.0;
const TOP_BAR_H: i32 = 112;
const ROW_H: i32 = 58;
const ROW_GAP: i32 = 10;
const TIMER_REFRESH: usize = 3;
const CSV_HEADER: &str =
    "kind,elapsed_ms,elapsed_us,gap_ms,hw_gap_ms,delta,flags,extra,page_pos,verdict,intent,extra_info";

static TESTER_HWND: AtomicI64 = AtomicI64::new(0);
static RECORDING: AtomicBool = AtomicBool::new(false);
static TITLE_FONT: AtomicI64 = AtomicI64::new(0);
static SUB_FONT: AtomicI64 = AtomicI64::new(0);
static BADGE_FONT: AtomicI64 = AtomicI64::new(0);
static BTN_FONT: AtomicI64 = AtomicI64::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Intent {
    Unset,
    Up,
    Down,
}

impl Intent {
    fn as_str(self) -> &'static str {
        match self {
            Intent::Unset => "UNSET",
            Intent::Up => "UP",
            Intent::Down => "DOWN",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BtnId {
    Up,
    Down,
    Flag,
    Restart,
    Cancel,
    StartStop,
}

struct BtnDef {
    id: BtnId,
    label: &'static str,
    rc: RECT,
    enabled: bool,
}

struct TesterState {
    pos: f64,
    intent: Intent,
    recording: bool,
    status_override: Option<String>,
    start_instant: Option<Instant>,
    last_raw_ms: i64,
    last_raw_hw_time: u32,
    last_page_ms: i64,
    last_mark_ms: i64,
    raw_count: u64,
    inj_count: u64,
    page_right: u64,
    page_wrong: u64,
    issue_marks: u64,
    last_dir: i32,
    last_wrong: bool,
    rows: Vec<String>,
    hovered: Option<BtnId>,
    pressed: Option<BtnId>,
}

impl TesterState {
    fn new() -> Self {
        Self {
            pos: START_POS,
            intent: Intent::Unset,
            recording: false,
            status_override: None,
            start_instant: None,
            last_raw_ms: 0,
            last_raw_hw_time: 0,
            last_page_ms: 0,
            last_mark_ms: 0,
            raw_count: 0,
            inj_count: 0,
            page_right: 0,
            page_wrong: 0,
            issue_marks: 0,
            last_dir: 0,
            last_wrong: false,
            rows: Vec::new(),
            hovered: None,
            pressed: None,
        }
    }

    fn elapsed_us_ms(&self) -> (i64, i64) {
        match self.start_instant {
            Some(t0) => {
                let us = t0.elapsed().as_micros() as i64;
                (us, us / 1000)
            }
            None => (0, 0),
        }
    }

    fn start_fresh(&mut self) {
        self.rows.clear();
        self.rows.reserve(4096);
        self.rows.push(CSV_HEADER.to_string());
        self.start_instant = Some(Instant::now());
        self.last_raw_ms = 0;
        self.last_raw_hw_time = 0;
        self.last_page_ms = 0;
        self.last_mark_ms = 0;
        self.raw_count = 0;
        self.inj_count = 0;
        self.page_right = 0;
        self.page_wrong = 0;
        self.issue_marks = 0;
        self.pos = START_POS;
        self.last_dir = 0;
        self.last_wrong = false;
        self.status_override = None;
        self.recording = true;
        if self.intent != Intent::Unset {
            let s = self.intent.as_str();
            self.rows
                .push(format!("MARK_{},0,0,0,0,0,0,0x0,{:.2},INIT,{},", s, START_POS, s));
        }
        RECORDING.store(true, Ordering::Release);
    }

    fn cancel(&mut self) {
        RECORDING.store(false, Ordering::Release);
        self.recording = false;
        self.rows.clear();
        self.raw_count = 0;
        self.inj_count = 0;
        self.page_right = 0;
        self.page_wrong = 0;
        self.issue_marks = 0;
        self.pos = START_POS;
        self.last_dir = 0;
        self.last_wrong = false;
        self.status_override =
            Some("Recording cancelled (nothing saved). Click Start Recording to try again.".to_string());
    }

    fn stop_and_take_rows(&mut self) -> Vec<String> {
        RECORDING.store(false, Ordering::Release);
        self.recording = false;
        std::mem::take(&mut self.rows)
    }

    fn set_intent(&mut self, intent: Intent, source: &str) {
        self.intent = intent;
        self.last_wrong = false;
        if self.recording && intent != Intent::Unset {
            let (us, ms) = self.elapsed_us_ms();
            self.last_mark_ms = ms;
            let s = intent.as_str();
            self.rows
                .push(format!("MARK_{},{},{},0,0,0,0,0x0,0,{},{},", s, ms, us, source, s));
        }
    }

    fn mark_issue(&mut self, source: &str) {
        if !self.recording {
            return;
        }
        self.issue_marks += 1;
        let (us, ms) = self.elapsed_us_ms();
        self.rows.push(format!(
            "MARK_ISSUE,{},{},0,0,0,0,0x0,0,{},{},",
            ms,
            us,
            source,
            self.intent.as_str()
        ));
    }
}

static TESTER_STATE: Mutex<Option<TesterState>> = Mutex::new(None);

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn button_layout(recording: bool) -> [BtnDef; 6] {
    let y1 = 64;
    let y2 = 100;
    [
        BtnDef { id: BtnId::Up, label: "UP (F1)", rc: RECT { left: 14, top: y1, right: 118, bottom: y2 }, enabled: true },
        BtnDef { id: BtnId::Down, label: "DOWN (F2)", rc: RECT { left: 124, top: y1, right: 240, bottom: y2 }, enabled: true },
        BtnDef { id: BtnId::Flag, label: "Flag (F3)", rc: RECT { left: 246, top: y1, right: 344, bottom: y2 }, enabled: true },
        BtnDef { id: BtnId::Restart, label: "Restart", rc: RECT { left: 354, top: y1, right: 450, bottom: y2 }, enabled: recording },
        BtnDef { id: BtnId::Cancel, label: "Cancel / Discard", rc: RECT { left: 456, top: y1, right: 596, bottom: y2 }, enabled: recording },
        BtnDef {
            id: BtnId::StartStop,
            label: if recording { "Stop & Save" } else { "Start Recording" },
            rc: RECT { left: 604, top: y1, right: 788, bottom: y2 },
            enabled: true,
        },
    ]
}

fn hit_test_button(recording: bool, x: i32, y: i32) -> Option<BtnId> {
    for b in button_layout(recording) {
        if b.enabled && x >= b.rc.left && x < b.rc.right && y >= b.rc.top && y < b.rc.bottom {
            return Some(b.id);
        }
    }
    None
}

pub fn is_open() -> bool {
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    !hwnd.is_null() && unsafe { IsWindowVisible(hwnd) != 0 }
}

pub fn toggle(icon: HICON) {
    if is_open() {
        hide_and_discard();
    } else {
        show(icon);
    }
}

pub fn hide_and_discard() {
    RECORDING.store(false, Ordering::Release);
    if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
        st.recording = false;
        st.rows.clear();
    }
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if !hwnd.is_null() {
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

pub fn destroy() {
    RECORDING.store(false, Ordering::Release);
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if !hwnd.is_null() {
        unsafe {
            DestroyWindow(hwnd);
        }
    }
}

/// Called from the low-level mouse hook for every RAW and INJ wheel event.
/// Fast-paths on an atomic bool (no lock) when not recording.
pub fn record_hook_wheel(delta: i32, flags: u32, extra: u64, hw_time: u32) {
    if delta == 0 || !RECORDING.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(mut guard) = TESTER_STATE.try_lock() {
        if let Some(st) = guard.as_mut() {
            if !st.recording {
                return;
            }
            let (us, ms) = st.elapsed_us_ms();
            let is_inj = (flags & 1) != 0;
            let (gap, hw_gap) = if is_inj {
                st.inj_count += 1;
                (0i64, 0i64)
            } else {
                let g = if st.last_raw_ms == 0 { 0 } else { ms - st.last_raw_ms };
                st.last_raw_ms = ms;
                let hg = if st.last_raw_hw_time == 0 {
                    0
                } else {
                    hw_time.wrapping_sub(st.last_raw_hw_time) as i64
                };
                st.last_raw_hw_time = hw_time;
                st.raw_count += 1;
                (g, hg)
            };
            let kind = if is_inj { "INJ" } else { "RAW" };
            st.rows.push(format!(
                "{},{},{},{},{},{},{},0x{:X},0,{},{},{}",
                kind,
                ms,
                us,
                gap,
                hw_gap,
                delta,
                flags,
                extra,
                ms - st.last_mark_ms,
                st.intent.as_str(),
                hw_time
            ));
        }
    }
}

/// Intercepts F1/F2/F3 while the diagnostic window is active.
pub fn handle_hotkey(target_hwnd: HWND, msg: u32, wparam: WPARAM) -> bool {
    if msg != WM_KEYDOWN {
        return false;
    }
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if hwnd.is_null() || target_hwnd != hwnd || unsafe { IsWindowVisible(hwnd) == 0 } {
        return false;
    }
    match wparam as u16 {
        x if x == VK_F1 => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.set_intent(Intent::Up, "KEY");
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
            true
        }
        x if x == VK_F2 => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.set_intent(Intent::Down, "KEY");
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
            true
        }
        x if x == VK_F3 => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.mark_issue("KEY");
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
            true
        }
        _ => false,
    }
}

fn show(icon: HICON) {
    let existing = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if !existing.is_null() {
        *TESTER_STATE.lock().unwrap() = Some(TesterState::new());
        unsafe {
            ShowWindow(existing, SW_SHOW);
            ShowWindow(existing, SW_RESTORE);
            SetForegroundWindow(existing);
            InvalidateRect(existing, null(), 0);
        }
        return;
    }

    *TESTER_STATE.lock().unwrap() = Some(TesterState::new());

    unsafe {
        let hinst = GetModuleHandleW(null());
        let cls = wide("TrueMouseScrollTesterClass");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(tester_wnd_proc),
            hInstance: hinst,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: cls.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);

        let title = wide("True Mouse Scroll — Visual Scroll Diagnostic Page");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            820,
            680,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        TESTER_HWND.store(hwnd as i64, Ordering::Relaxed);

        let face = wide("Segoe UI");
        let make_font = |height: i32, weight: u32| -> HFONT {
            CreateFontW(
                height,
                0,
                0,
                0,
                weight as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                face.as_ptr(),
            )
        };
        TITLE_FONT.store(make_font(-15, FW_BOLD) as i64, Ordering::Relaxed);
        SUB_FONT.store(make_font(-12, FW_NORMAL) as i64, Ordering::Relaxed);
        BADGE_FONT.store(make_font(-14, FW_BOLD) as i64, Ordering::Relaxed);
        BTN_FONT.store(make_font(-13, FW_BOLD) as i64, Ordering::Relaxed);

        SetTimer(hwnd, TIMER_REFRESH, 150, None);
        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, null(), 0);
    }
}

fn trigger_button(hwnd: HWND, id: BtnId) {
    match id {
        BtnId::Up => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.set_intent(Intent::Up, "BTN");
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
        }
        BtnId::Down => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.set_intent(Intent::Down, "BTN");
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
        }
        BtnId::Flag => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.mark_issue("BTN");
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
        }
        BtnId::Restart => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.start_fresh();
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
        }
        BtnId::Cancel => {
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.cancel();
            }
            unsafe { InvalidateRect(hwnd, null(), 0) };
        }
        BtnId::StartStop => {
            let mut to_save: Option<Vec<String>> = None;
            {
                let mut guard = TESTER_STATE.lock().unwrap();
                if let Some(st) = guard.as_mut() {
                    if !st.recording {
                        st.start_fresh();
                    } else {
                        to_save = Some(st.stop_and_take_rows());
                    }
                }
            }
            if let Some(rows) = to_save {
                let path = settings_path("scroll-diagnostic.csv");
                let _ = fs::write(&path, rows.join("\r\n") + "\r\n");
                unsafe { ShowWindow(hwnd, SW_HIDE) };
            } else {
                unsafe { InvalidateRect(hwnd, null(), 0) };
            }
        }
    }
}

fn on_wheel(hwnd: HWND, delta: i32) {
    if delta == 0 {
        return;
    }
    let notches = delta as f64 / 120.0;
    let dir = if delta > 0 { 1 } else { -1 };
    if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
        let pos_before = st.pos;
        st.pos = (st.pos - notches).clamp(0.0, MAX_ITEMS);
        let has_intent = st.intent != Intent::Unset;
        let wrong = match st.intent {
            Intent::Up => dir < 0,
            Intent::Down => dir > 0,
            Intent::Unset => false,
        };
        st.last_dir = dir;
        st.last_wrong = wrong;

        if st.recording {
            let (us, ms) = st.elapsed_us_ms();
            let page_gap = if st.last_page_ms == 0 { 0 } else { ms - st.last_page_ms };
            st.last_page_ms = ms;
            if has_intent {
                if wrong {
                    st.page_wrong += 1;
                } else {
                    st.page_right += 1;
                }
            }
            let verdict = if !has_intent {
                "UNSET"
            } else if wrong {
                "WRONG"
            } else {
                "RIGHT"
            };
            st.rows.push(format!(
                "PAGE_SCROLL,{},{},{},0,{},0,0x0,{:.2},{},{},{:.2}",
                ms,
                us,
                page_gap,
                delta,
                st.pos,
                verdict,
                st.intent.as_str(),
                pos_before
            ));
        }
    }
    unsafe {
        InvalidateRect(hwnd, null(), 0);
    }
}

fn paint_tester(hwnd: HWND) {
    let snap = {
        let guard = TESTER_STATE.lock().unwrap();
        match guard.as_ref() {
            Some(s) => (
                s.pos,
                s.intent,
                s.recording,
                s.status_override.clone(),
                s.last_dir,
                s.last_wrong,
                s.page_right,
                s.page_wrong,
                s.raw_count,
                s.inj_count,
                s.issue_marks,
                s.hovered,
                s.pressed,
            ),
            None => (
                START_POS,
                Intent::Unset,
                false,
                None,
                0,
                false,
                0,
                0,
                0,
                0,
                0,
                None,
                None,
            ),
        }
    };
    let (
        pos,
        intent,
        recording,
        status_override,
        last_dir,
        last_wrong,
        page_right,
        page_wrong,
        raw_count,
        inj_count,
        issue_marks,
        hovered,
        pressed,
    ) = snap;

    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc: RECT = zeroed();
        GetClientRect(hwnd, &mut rc);
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);

        let mem_dc = CreateCompatibleDC(hdc);
        let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
        let old_bmp = SelectObject(mem_dc, mem_bmp);

        SetBkMode(mem_dc, TRANSPARENT as i32);

        // Background
        let bg_brush = CreateSolidBrush(rgb(15, 23, 42));
        FillRect(mem_dc, &rc, bg_brush);
        DeleteObject(bg_brush);

        let title_f = TITLE_FONT.load(Ordering::Relaxed) as HFONT;
        let sub_f = SUB_FONT.load(Ordering::Relaxed) as HFONT;
        let badge_f = BADGE_FONT.load(Ordering::Relaxed) as HFONT;
        let btn_f = BTN_FONT.load(Ordering::Relaxed) as HFONT;
        let old_font = SelectObject(mem_dc, badge_f);

        // Scroll feed area (painted before top bar so top bar cleanly clips scrolled cards)
        let feed_top = TOP_BAR_H;
        let feed_h = (h - feed_top).max(1);
        let step = ROW_H + ROW_GAP;
        let pixel_offset = pos * step as f64;
        let first_row = (pixel_offset / step as f64).floor() as i32 - 1;
        let visible = (feed_h / step) + 3;

        let accents = [
            rgb(56, 189, 248),
            rgb(167, 139, 250),
            rgb(251, 191, 36),
            rgb(52, 211, 153),
        ];
        let card_brush = CreateSolidBrush(rgb(22, 34, 53));
        let card_pen = CreatePen(PS_SOLID, 1, rgb(38, 56, 82));

        for r in first_row..(first_row + visible) {
            if r < 0 || r > MAX_ITEMS as i32 {
                continue;
            }
            let y = feed_top + (r as f64 * step as f64 - pixel_offset).round() as i32;
            if y + ROW_H < feed_top || y > h {
                continue;
            }
            let card_left = 16;
            let card_right = (w - 28).max(card_left + 80);

            let old_p = SelectObject(mem_dc, card_pen);
            let old_b = SelectObject(mem_dc, card_brush);
            Rectangle(mem_dc, card_left, y, card_right, y + ROW_H);
            SelectObject(mem_dc, old_p);
            SelectObject(mem_dc, old_b);

            let col = accents[(r as usize) % accents.len()];
            let dot_b = CreateSolidBrush(col);
            let dot_p = CreatePen(PS_SOLID, 1, col);
            let op2 = SelectObject(mem_dc, dot_p);
            let ob2 = SelectObject(mem_dc, dot_b);
            Ellipse(mem_dc, 28, y + 14, 58, y + 44);
            SelectObject(mem_dc, op2);
            SelectObject(mem_dc, ob2);
            DeleteObject(dot_b);
            DeleteObject(dot_p);

            SelectObject(mem_dc, title_f);
            SetTextColor(mem_dc, rgb(226, 232, 240));
            let item_title = wide(&format!("Item #{:03}", r));
            let mut tr = RECT { left: 72, top: y + 10, right: card_right - 12, bottom: y + 32 };
            DrawTextW(mem_dc, item_title.as_ptr(), -1, &mut tr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

            SelectObject(mem_dc, sub_f);
            SetTextColor(mem_dc, rgb(148, 163, 184));
            let item_sub = wide("Scroll UP (F1) or DOWN (F2) to test smooth true direction");
            let mut sub_r = RECT { left: 72, top: y + 32, right: card_right - 12, bottom: y + 50 };
            DrawTextW(mem_dc, item_sub.as_ptr(), -1, &mut sub_r, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);
        }
        DeleteObject(card_brush);
        DeleteObject(card_pen);

        // Top control panel matching original Visual Scroll Diagnostic Page
        let top_rc = RECT { left: 0, top: 0, right: w, bottom: TOP_BAR_H };
        let top_brush = CreateSolidBrush(rgb(15, 23, 42));
        FillRect(mem_dc, &top_rc, top_brush);
        DeleteObject(top_brush);
        let sep_rc = RECT { left: 0, top: TOP_BAR_H - 1, right: w, bottom: TOP_BAR_H };
        let sep_brush = CreateSolidBrush(rgb(30, 41, 59));
        FillRect(mem_dc, &sep_rc, sep_brush);
        DeleteObject(sep_brush);

        let header = if recording {
            format!(
                "RECORDING  |  Intent: {}  (Press F1=UP, F2=DOWN, F3=Flag)",
                intent.as_str()
            )
        } else if let Some(msg) = status_override {
            msg
        } else {
            "1) Click Start Recording  2) Press F1 (UP) or F2 (DOWN)  3) Scroll the page below!".to_string()
        };
        let stats = if recording {
            format!(
                "Page Right: {}   Page Wrong: {}   Raw Wheel: {}   Filter Fixed: {}   Flags: {}   Row: #{:.1}",
                page_right, page_wrong, raw_count, inj_count, issue_marks, pos
            )
        } else {
            "Ready | Hover over the list below and scroll naturally. Red flash = page scrolled opposite to F1/F2 intent.".to_string()
        };

        SelectObject(mem_dc, badge_f);
        SetTextColor(mem_dc, rgb(248, 250, 252));
        let mut hr = RECT { left: 14, top: 10, right: w - 14, bottom: 34 };
        let hw = wide(&header);
        DrawTextW(mem_dc, hw.as_ptr(), -1, &mut hr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

        SelectObject(mem_dc, sub_f);
        SetTextColor(mem_dc, rgb(148, 163, 184));
        let mut sr = RECT { left: 14, top: 36, right: w - 14, bottom: 56 };
        let sw = wide(&stats);
        DrawTextW(mem_dc, sw.as_ptr(), -1, &mut sr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

        // Exact 6 flat buttons matching the original diagnostic page
        SelectObject(mem_dc, btn_f);
        for b in button_layout(recording) {
            let is_hover = hovered == Some(b.id);
            let is_press = pressed == Some(b.id);
            let (base_fill, hover_fill, text_col, border_col) = match b.id {
                BtnId::Up => {
                    if intent == Intent::Up {
                        (rgb(16, 185, 129), rgb(5, 150, 105), rgb(255, 255, 255), rgb(255, 255, 255))
                    } else {
                        (rgb(30, 41, 59), rgb(51, 65, 85), rgb(255, 255, 255), rgb(226, 232, 240))
                    }
                }
                BtnId::Down => {
                    if intent == Intent::Down {
                        (rgb(14, 165, 233), rgb(2, 132, 199), rgb(255, 255, 255), rgb(255, 255, 255))
                    } else {
                        (rgb(30, 41, 59), rgb(51, 65, 85), rgb(255, 255, 255), rgb(226, 232, 240))
                    }
                }
                BtnId::Flag => (rgb(69, 10, 10), rgb(99, 16, 16), rgb(252, 165, 165), rgb(252, 165, 165)),
                BtnId::Restart => {
                    if b.enabled {
                        (rgb(51, 65, 85), rgb(71, 85, 105), rgb(255, 255, 255), rgb(203, 213, 225))
                    } else {
                        (rgb(45, 56, 72), rgb(45, 56, 72), rgb(15, 23, 42), rgb(148, 163, 184))
                    }
                }
                BtnId::Cancel => {
                    if b.enabled {
                        (rgb(71, 85, 105), rgb(100, 116, 139), rgb(254, 226, 226), rgb(203, 213, 225))
                    } else {
                        (rgb(64, 76, 92), rgb(64, 76, 92), rgb(15, 23, 42), rgb(148, 163, 184))
                    }
                }
                BtnId::StartStop => {
                    if recording {
                        (rgb(153, 27, 27), rgb(185, 28, 28), rgb(255, 255, 255), rgb(254, 202, 202))
                    } else {
                        (rgb(6, 95, 70), rgb(4, 120, 87), rgb(255, 255, 255), rgb(226, 232, 240))
                    }
                }
            };

            let fill = if b.enabled && (is_hover || is_press) { hover_fill } else { base_fill };
            let b_brush = CreateSolidBrush(fill);
            let b_pen = CreatePen(PS_SOLID, 1, border_col);
            let op = SelectObject(mem_dc, b_pen);
            let ob = SelectObject(mem_dc, b_brush);
            Rectangle(mem_dc, b.rc.left, b.rc.top, b.rc.right, b.rc.bottom);
            SelectObject(mem_dc, op);
            SelectObject(mem_dc, ob);
            DeleteObject(b_brush);
            DeleteObject(b_pen);

            SetTextColor(mem_dc, text_col);
            let mut tr = b.rc;
            let lbl = wide(b.label);
            DrawTextW(
                mem_dc,
                lbl.as_ptr(),
                -1,
                &mut tr,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }

        // Scrollbar track + thumb (0..166 items)
        let track_x = w - 18;
        let track_top = feed_top + 8;
        let track_bot = (h - 8).max(track_top + 40);
        let track_rc = RECT { left: track_x, top: track_top, right: track_x + 10, bottom: track_bot };
        let track_brush = CreateSolidBrush(rgb(30, 41, 59));
        FillRect(mem_dc, &track_rc, track_brush);
        DeleteObject(track_brush);

        let thumb_h = 54.min((track_bot - track_top) / 2);
        let norm = (pos / MAX_ITEMS).clamp(0.0, 1.0);
        let thumb_y = track_top + (norm * ((track_bot - track_top - thumb_h) as f64)).round() as i32;
        let thumb_rc = RECT { left: track_x, top: thumb_y, right: track_x + 10, bottom: thumb_y + thumb_h };
        let thumb_col = if last_wrong { rgb(239, 68, 68) } else { rgb(45, 212, 191) };
        let t_brush = CreateSolidBrush(thumb_col);
        FillRect(mem_dc, &thumb_rc, t_brush);
        DeleteObject(t_brush);

        // Flash border + direction badge
        if last_dir != 0 {
            let border_col = if last_wrong { rgb(239, 68, 68) } else { rgb(16, 185, 129) };
            let thickness = if last_wrong { 5 } else { 2 };
            let b_pen = CreatePen(PS_SOLID, thickness, border_col);
            let old_p = SelectObject(mem_dc, b_pen);
            let old_b = SelectObject(mem_dc, GetStockObject(5)); // NULL_BRUSH
            Rectangle(mem_dc, 2, feed_top + 2, w - 3, h - 3);
            SelectObject(mem_dc, old_p);
            SelectObject(mem_dc, old_b);
            DeleteObject(b_pen);

            let badge_text = match (last_dir > 0, last_wrong) {
                (true, false) => "▲ PAGE MOVED UP",
                (false, false) => "▼ PAGE MOVED DOWN",
                (true, true) => "▲ PAGE MOVED UP  (WRONG WAY!)",
                (false, true) => "▼ PAGE MOVED DOWN  (WRONG WAY!)",
            };
            let bw = if last_wrong { 286 } else { 184 };
            let badge_rc = RECT {
                left: (w - 34 - bw).max(16),
                top: feed_top + 10,
                right: w - 34,
                bottom: feed_top + 40,
            };
            let bg_c = if last_wrong { rgb(127, 29, 29) } else { rgb(6, 78, 59) };
            let fg_c = if last_wrong { rgb(254, 202, 202) } else { rgb(167, 243, 208) };
            let bb = CreateSolidBrush(bg_c);
            FillRect(mem_dc, &badge_rc, bb);
            DeleteObject(bb);

            SelectObject(mem_dc, badge_f);
            SetTextColor(mem_dc, fg_c);
            let mut btr = RECT {
                left: badge_rc.left + 8,
                top: badge_rc.top,
                right: badge_rc.right - 10,
                bottom: badge_rc.bottom,
            };
            let btw = wide(badge_text);
            DrawTextW(
                mem_dc,
                btw.as_ptr(),
                -1,
                &mut btr,
                DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }

        SelectObject(mem_dc, old_font);
        BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
        SelectObject(mem_dc, old_bmp);
        DeleteObject(mem_bmp);
        DeleteDC(mem_dc);
        EndPaint(hwnd, &ps);
    }
}

fn mouse_xy(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

unsafe extern "system" fn tester_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_TIMER if wparam == TIMER_REFRESH => {
            if RECORDING.load(Ordering::Relaxed) {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_SETCURSOR => {
            if (lparam & 0xFFFF) as u32 == 1 {
                let over_btn = TESTER_STATE
                    .lock()
                    .unwrap()
                    .as_ref()
                    .and_then(|s| s.hovered)
                    .is_some();
                SetCursor(LoadCursorW(null_mut(), if over_btn { IDC_HAND } else { IDC_ARROW }));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_xy(lparam);
            let changed = {
                let mut guard = TESTER_STATE.lock().unwrap();
                if let Some(st) = guard.as_mut() {
                    let hit = hit_test_button(st.recording, x, y);
                    if st.hovered != hit {
                        st.hovered = hit;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            if changed {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_xy(lparam);
            let hit = {
                let mut guard = TESTER_STATE.lock().unwrap();
                if let Some(st) = guard.as_mut() {
                    let h = hit_test_button(st.recording, x, y);
                    st.pressed = h;
                    h
                } else {
                    None
                }
            };
            if hit.is_some() {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            let (x, y) = mouse_xy(lparam);
            let clicked = {
                let mut guard = TESTER_STATE.lock().unwrap();
                if let Some(st) = guard.as_mut() {
                    let hit = hit_test_button(st.recording, x, y);
                    let p = st.pressed.take();
                    if p.is_some() && p == hit { p } else { None }
                } else {
                    None
                }
            };
            if let Some(id) = clicked {
                trigger_button(hwnd, id);
            } else {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as u16) as i16 as i32;
            on_wheel(hwnd, delta);
            0
        }
        WM_PAINT => {
            paint_tester(hwnd);
            0
        }
        WM_CLOSE => {
            hide_and_discard();
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_REFRESH);
            RECORDING.store(false, Ordering::Release);
            for slot in [&TITLE_FONT, &SUB_FONT, &BADGE_FONT, &BTN_FONT] {
                let f = slot.swap(0, Ordering::Relaxed) as HFONT;
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            TESTER_HWND.store(0, Ordering::Relaxed);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_lifecycle_start_mark_restart_cancel_save() {
        let mut st = TesterState::new();
        st.set_intent(Intent::Up, "BTN");
        st.start_fresh();
        assert!(st.recording);
        assert_eq!(st.rows.len(), 2); // header + MARK_UP INIT
        assert!(st.rows[1].starts_with("MARK_UP,0,0,"));
        st.mark_issue("KEY");
        assert_eq!(st.issue_marks, 1);
        assert!(st.rows.last().unwrap().starts_with("MARK_ISSUE,"));
        st.start_fresh();
        assert_eq!(st.issue_marks, 0);
        assert_eq!(st.rows.len(), 2);
        let saved = st.stop_and_take_rows();
        assert!(!st.recording);
        assert_eq!(saved.len(), 2);
        st.start_fresh();
        st.cancel();
        assert!(!st.recording);
        assert!(st.rows.is_empty());
        assert!(st.status_override.is_some());
    }
}

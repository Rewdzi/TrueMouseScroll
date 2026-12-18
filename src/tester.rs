use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint, FillRect,
    GetStockObject, InvalidateRect, Rectangle, SelectObject, SetBkMode, SetTextColor,
    DEFAULT_CHARSET, DEFAULT_GUI_FONT, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, FW_BOLD, FW_NORMAL, HFONT, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F1, VK_F2};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetDlgItem, IsChild,
    IsWindowVisible, LoadCursorW, MoveWindow, RegisterClassW, SendMessageW, SetForegroundWindow,
    SetWindowTextW, ShowWindow, CW_USEDEFAULT, HICON, IDC_ARROW, SW_HIDE, SW_RESTORE, SW_SHOW,
    WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_MOUSEWHEEL, WM_PAINT,
    WM_SETFONT, WM_SIZE, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

use crate::{filter_counters, wide};

const MAX_ITEMS: f64 = 166.0;
const START_POS: f64 = 83.0;
const TOP_BAR_H: i32 = 88;
const ROW_H: i32 = 54;
const ROW_GAP: i32 = 10;

const CTRL_BTN_UP: isize = 3001;
const CTRL_BTN_DOWN: isize = 3002;
const CTRL_BTN_ANY: isize = 3003;
const CTRL_BTN_RESET: isize = 3004;
const CTRL_BTN_CLOSE: isize = 3005;

static TESTER_HWND: AtomicI64 = AtomicI64::new(0);
static TITLE_FONT: AtomicI64 = AtomicI64::new(0);
static SUB_FONT: AtomicI64 = AtomicI64::new(0);
static BADGE_FONT: AtomicI64 = AtomicI64::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Intent {
    Any,
    Up,
    Down,
}

struct TesterState {
    pos: f64,
    intent: Intent,
    last_dir: i32,
    last_wrong: bool,
    page_right: u64,
    page_wrong: u64,
    base_converted: u64,
    base_topups: u64,
}

impl TesterState {
    fn new(base_converted: u64, base_topups: u64) -> Self {
        Self {
            pos: START_POS,
            intent: Intent::Any,
            last_dir: 0,
            last_wrong: false,
            page_right: 0,
            page_wrong: 0,
            base_converted,
            base_topups,
        }
    }
}

static TESTER_STATE: Mutex<Option<TesterState>> = Mutex::new(None);

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub fn is_open() -> bool {
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    !hwnd.is_null() && unsafe { IsWindowVisible(hwnd) != 0 }
}

pub fn toggle(icon: HICON) {
    if is_open() {
        hide();
    } else {
        show(icon);
    }
}

pub fn hide() {
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if !hwnd.is_null() {
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

pub fn destroy() {
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if !hwnd.is_null() {
        unsafe {
            DestroyWindow(hwnd);
        }
    }
}

/// Intercepts F1/F2/Esc anywhere inside the tester window (even when a button has focus).
pub fn handle_hotkey(target_hwnd: HWND, msg: u32, wparam: WPARAM) -> bool {
    if msg != WM_KEYDOWN {
        return false;
    }
    let hwnd = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if hwnd.is_null() || unsafe { IsWindowVisible(hwnd) == 0 } {
        return false;
    }
    if target_hwnd != hwnd && unsafe { IsChild(hwnd, target_hwnd) == 0 } {
        return false;
    }
    match wparam as u16 {
        x if x == VK_F1 => {
            set_intent(hwnd, Intent::Up);
            true
        }
        x if x == VK_F2 => {
            set_intent(hwnd, Intent::Down);
            true
        }
        x if x == VK_ESCAPE => {
            set_intent(hwnd, Intent::Any);
            true
        }
        _ => false,
    }
}

fn show(icon: HICON) {
    let existing = TESTER_HWND.load(Ordering::Relaxed) as HWND;
    if !existing.is_null() {
        unsafe {
            ShowWindow(existing, SW_SHOW);
            ShowWindow(existing, SW_RESTORE);
            SetForegroundWindow(existing);
            InvalidateRect(existing, null(), 0);
        }
        return;
    }

    let (conv, topups) = filter_counters();
    *TESTER_STATE.lock().unwrap() = Some(TesterState::new(conv, topups));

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

        let title = wide("True Mouse Scroll — Visual Scroll Tester");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            780,
            660,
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
        let title_f = CreateFontW(
            -16, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, face.as_ptr(),
        );
        let sub_f = CreateFontW(
            -12, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, face.as_ptr(),
        );
        let badge_f = CreateFontW(
            -14, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, face.as_ptr(),
        );
        TITLE_FONT.store(title_f as i64, Ordering::Relaxed);
        SUB_FONT.store(sub_f as i64, Ordering::Relaxed);
        BADGE_FONT.store(badge_f as i64, Ordering::Relaxed);

        let ui_font = GetStockObject(DEFAULT_GUI_FONT) as HFONT;
        let btn_cls = wide("BUTTON");
        for (id, label, x, w) in [
            (CTRL_BTN_UP, "UP (F1)", 14, 92),
            (CTRL_BTN_DOWN, "DOWN (F2)", 112, 102),
            (CTRL_BTN_ANY, "Any (Esc)", 220, 92),
            (CTRL_BTN_RESET, "Reset", 322, 82),
            (CTRL_BTN_CLOSE, "Close", 410, 82),
        ] {
            let t = wide(label);
            let b = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                t.as_ptr(),
                WS_CHILD | WS_VISIBLE,
                x,
                48,
                w,
                30,
                hwnd,
                id as _,
                hinst,
                null(),
            );
            SendMessageW(b, WM_SETFONT, ui_font as WPARAM, 1);
        }

        layout_tester(hwnd);
        update_intent_buttons(hwnd);
        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, null(), 0);
    }
}

fn layout_tester(hwnd: HWND) {
    unsafe {
        let mut rc: RECT = zeroed();
        GetClientRect(hwnd, &mut rc);
        let w = (rc.right - rc.left).max(460);
        let close_btn = GetDlgItem(hwnd, CTRL_BTN_CLOSE as i32);
        if !close_btn.is_null() {
            MoveWindow(close_btn, w - 96, 48, 82, 30, 1);
        }
        let reset_btn = GetDlgItem(hwnd, CTRL_BTN_RESET as i32);
        if !reset_btn.is_null() {
            MoveWindow(reset_btn, w - 184, 48, 82, 30, 1);
        }
    }
}

fn update_intent_buttons(hwnd: HWND) {
    let intent = TESTER_STATE
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| s.intent)
        .unwrap_or(Intent::Any);
    let pairs = [
        (CTRL_BTN_UP, if intent == Intent::Up { "* UP (F1)" } else { "UP (F1)" }),
        (CTRL_BTN_DOWN, if intent == Intent::Down { "* DOWN (F2)" } else { "DOWN (F2)" }),
        (CTRL_BTN_ANY, if intent == Intent::Any { "* Any (Esc)" } else { "Any (Esc)" }),
    ];
    unsafe {
        for (id, text) in pairs {
            let btn = GetDlgItem(hwnd, id as i32);
            if !btn.is_null() {
                let w = wide(text);
                SetWindowTextW(btn, w.as_ptr());
            }
        }
    }
}

fn set_intent(hwnd: HWND, intent: Intent) {
    if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
        st.intent = intent;
        st.last_wrong = false;
    }
    update_intent_buttons(hwnd);
    unsafe {
        InvalidateRect(hwnd, null(), 0);
    }
}

fn reset_tester(hwnd: HWND) {
    let (conv, topups) = filter_counters();
    let prev_intent = TESTER_STATE
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| s.intent)
        .unwrap_or(Intent::Any);
    let mut next = TesterState::new(conv, topups);
    next.intent = prev_intent;
    *TESTER_STATE.lock().unwrap() = Some(next);
    update_intent_buttons(hwnd);
    unsafe {
        InvalidateRect(hwnd, null(), 0);
    }
}

fn on_wheel(hwnd: HWND, delta: i32) {
    if delta == 0 {
        return;
    }
    let notches = delta as f64 / 120.0;
    let dir = if delta > 0 { 1 } else { -1 };
    if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
        st.pos = (st.pos - notches).clamp(0.0, MAX_ITEMS);
        let wrong = match st.intent {
            Intent::Up => dir < 0,
            Intent::Down => dir > 0,
            Intent::Any => false,
        };
        if st.intent != Intent::Any {
            if wrong {
                st.page_wrong += 1;
            } else {
                st.page_right += 1;
            }
        }
        st.last_dir = dir;
        st.last_wrong = wrong;
    }
    unsafe {
        InvalidateRect(hwnd, null(), 0);
    }
}

fn paint_tester(hwnd: HWND) {
    let (conv_now, topups_now) = filter_counters();
    let snap = {
        let guard = TESTER_STATE.lock().unwrap();
        match guard.as_ref() {
            Some(s) => (
                s.pos,
                s.intent,
                s.last_dir,
                s.last_wrong,
                s.page_right,
                s.page_wrong,
                conv_now.saturating_sub(s.base_converted),
                topups_now.saturating_sub(s.base_topups),
            ),
            None => (START_POS, Intent::Any, 0, false, 0, 0, 0, 0),
        }
    };
    let (pos, intent, last_dir, last_wrong, page_right, page_wrong, fixed_cnt, topup_cnt) = snap;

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
        let old_font = SelectObject(mem_dc, badge_f);

        // Scroll feed area (painted before top bar so top bar clips any overlapping card cleanly)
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
            let card_right = (w - 38).max(card_left + 80);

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
            Ellipse(mem_dc, 28, y + 13, 56, y + 41);
            SelectObject(mem_dc, op2);
            SelectObject(mem_dc, ob2);
            DeleteObject(dot_b);
            DeleteObject(dot_p);

            SelectObject(mem_dc, title_f);
            SetTextColor(mem_dc, rgb(226, 232, 240));
            let item_title = wide(&format!("Item #{:03}", r));
            let mut tr = RECT { left: 70, top: y + 8, right: card_right - 12, bottom: y + 30 };
            DrawTextW(mem_dc, item_title.as_ptr(), -1, &mut tr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

            SelectObject(mem_dc, sub_f);
            SetTextColor(mem_dc, rgb(148, 163, 184));
            let item_sub = wide("Scroll UP or DOWN to check smoothness and direction");
            let mut sub_r = RECT { left: 70, top: y + 30, right: card_right - 12, bottom: y + 48 };
            DrawTextW(mem_dc, item_sub.as_ptr(), -1, &mut sub_r, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);
        }
        DeleteObject(card_brush);
        DeleteObject(card_pen);

        // Top bar background + header text
        let top_rc = RECT { left: 0, top: 0, right: w, bottom: TOP_BAR_H };
        let top_brush = CreateSolidBrush(rgb(11, 18, 32));
        FillRect(mem_dc, &top_rc, top_brush);
        DeleteObject(top_brush);
        let sep_rc = RECT { left: 0, top: TOP_BAR_H - 1, right: w, bottom: TOP_BAR_H };
        let sep_brush = CreateSolidBrush(rgb(38, 56, 82));
        FillRect(mem_dc, &sep_rc, sep_brush);
        DeleteObject(sep_brush);

        let intent_str = match intent {
            Intent::Up => "UP (F1)",
            Intent::Down => "DOWN (F2)",
            Intent::Any => "Any (press F1=UP or F2=DOWN to flag wrong-way ticks)",
        };
        let header = format!("Intent: {}", intent_str);
        let stats = format!(
            "Right: {}   Wrong: {}   Glitches fixed: {}   Top-ups: {}   Item #{:.0} / {:.0}",
            page_right, page_wrong, fixed_cnt, topup_cnt, pos, MAX_ITEMS
        );
        SelectObject(mem_dc, badge_f);
        SetTextColor(mem_dc, rgb(248, 250, 252));
        let mut hr = RECT { left: 14, top: 6, right: w - 14, bottom: 26 };
        let hw = wide(&header);
        DrawTextW(mem_dc, hw.as_ptr(), -1, &mut hr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(mem_dc, sub_f);
        SetTextColor(mem_dc, rgb(148, 163, 184));
        let mut sr = RECT { left: 14, top: 26, right: w - 14, bottom: 44 };
        let sw = wide(&stats);
        DrawTextW(mem_dc, sw.as_ptr(), -1, &mut sr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

        // Right-side scrollbar track + thumb (3x travel over 166 items)
        let track_x = w - 22;
        let track_top = feed_top + 10;
        let track_bot = (h - 10).max(track_top + 40);
        let track_rc = RECT { left: track_x, top: track_top, right: track_x + 12, bottom: track_bot };
        let track_brush = CreateSolidBrush(rgb(30, 41, 59));
        FillRect(mem_dc, &track_rc, track_brush);
        DeleteObject(track_brush);

        let thumb_h = 56.min((track_bot - track_top) / 2);
        let norm = (pos / MAX_ITEMS).clamp(0.0, 1.0);
        let thumb_y = track_top + (norm * ((track_bot - track_top - thumb_h) as f64)).round() as i32;
        let thumb_rc = RECT { left: track_x, top: thumb_y, right: track_x + 12, bottom: thumb_y + thumb_h };
        let thumb_col = if last_wrong { rgb(239, 68, 68) } else { rgb(45, 212, 191) };
        let thumb_brush = CreateSolidBrush(thumb_col);
        FillRect(mem_dc, &thumb_rc, thumb_brush);
        DeleteObject(thumb_brush);

        // Direction badge + feed border highlight
        if last_dir != 0 {
            let border_col = if last_wrong { rgb(239, 68, 68) } else { rgb(16, 185, 129) };
            let thickness = if last_wrong { 4 } else { 2 };
            let b_pen = CreatePen(PS_SOLID, thickness, border_col);
            let old_p = SelectObject(mem_dc, b_pen);
            let old_b = SelectObject(mem_dc, GetStockObject(5)); // NULL_BRUSH = 5
            Rectangle(mem_dc, 2, feed_top + 2, w - 2, h - 2);
            SelectObject(mem_dc, old_p);
            SelectObject(mem_dc, old_b);
            DeleteObject(b_pen);

            let badge_text = match (last_dir > 0, last_wrong) {
                (true, false) => "UP",
                (false, false) => "DOWN",
                (true, true) => "UP (WRONG WAY!)",
                (false, true) => "DOWN (WRONG WAY!)",
            };
            let bw = if last_wrong { 172 } else { 78 };
            let badge_rc = RECT {
                left: (w - 36 - bw).max(16),
                top: feed_top + 10,
                right: w - 36,
                bottom: feed_top + 38,
            };
            let bg_c = if last_wrong { rgb(153, 27, 27) } else { rgb(6, 78, 59) };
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

unsafe extern "system" fn tester_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            layout_tester(hwnd);
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as u16) as i16 as i32;
            on_wheel(hwnd, delta);
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as isize;
            match id {
                CTRL_BTN_UP => set_intent(hwnd, Intent::Up),
                CTRL_BTN_DOWN => set_intent(hwnd, Intent::Down),
                CTRL_BTN_ANY => set_intent(hwnd, Intent::Any),
                CTRL_BTN_RESET => reset_tester(hwnd),
                CTRL_BTN_CLOSE => hide(),
                _ => {}
            }
            0
        }
        WM_PAINT => {
            paint_tester(hwnd);
            0
        }
        WM_CLOSE => {
            hide();
            0
        }
        WM_DESTROY => {
            for slot in [&TITLE_FONT, &SUB_FONT, &BADGE_FONT] {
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

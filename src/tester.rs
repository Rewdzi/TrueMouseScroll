use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint, FillRect,
    GetStockObject, InvalidateRect, Rectangle, RoundRect, SelectObject, SetBkMode, SetTextColor,
    CLEARTYPE_QUALITY, DEFAULT_CHARSET, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, FW_BOLD, FW_NORMAL, FW_SEMIBOLD, HFONT, PAINTSTRUCT, PS_SOLID, SRCCOPY,
    TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F1, VK_F2};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, IsWindowVisible, LoadCursorW,
    RegisterClassW, SetCursor, SetForegroundWindow, ShowWindow, CW_USEDEFAULT, HICON, IDC_ARROW,
    IDC_HAND, SW_HIDE, SW_RESTORE, SW_SHOW, WM_CLOSE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_SETCURSOR, WM_SIZE,
    WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

use crate::{filter_counters, wide};

const MAX_ITEMS: f64 = 166.0;
const START_POS: f64 = 83.0;
const TOP_BAR_H: i32 = 96;
const ROW_H: i32 = 54;
const ROW_GAP: i32 = 10;

static TESTER_HWND: AtomicI64 = AtomicI64::new(0);
static TITLE_FONT: AtomicI64 = AtomicI64::new(0);
static SUB_FONT: AtomicI64 = AtomicI64::new(0);
static BADGE_FONT: AtomicI64 = AtomicI64::new(0);
static BTN_FONT: AtomicI64 = AtomicI64::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Intent {
    Any,
    Up,
    Down,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BtnId {
    Up,
    Down,
    Reset,
    Close,
}

struct BtnDef {
    id: BtnId,
    label: &'static str,
    rc: RECT,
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
    hovered: Option<BtnId>,
    pressed: Option<BtnId>,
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
            hovered: None,
            pressed: None,
        }
    }
}

static TESTER_STATE: Mutex<Option<TesterState>> = Mutex::new(None);

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn button_layout(w: i32) -> [BtnDef; 4] {
    let w = w.max(440);
    let y1 = 52;
    let y2 = 84;
    [
        BtnDef { id: BtnId::Up, label: "UP (F1)", rc: RECT { left: 14, top: y1, right: 120, bottom: y2 } },
        BtnDef { id: BtnId::Down, label: "DOWN (F2)", rc: RECT { left: 128, top: y1, right: 244, bottom: y2 } },
        BtnDef { id: BtnId::Reset, label: "Reset", rc: RECT { left: w - 188, top: y1, right: w - 104, bottom: y2 } },
        BtnDef { id: BtnId::Close, label: "Close", rc: RECT { left: w - 96, top: y1, right: w - 14, bottom: y2 } },
    ]
}

fn hit_test_button(w: i32, x: i32, y: i32) -> Option<BtnId> {
    for b in button_layout(w) {
        if x >= b.rc.left && x < b.rc.right && y >= b.rc.top && y < b.rc.bottom {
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

/// Intercepts F1/F2/Esc while the tester window is active.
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
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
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
        TITLE_FONT.store(make_font(-16, FW_BOLD) as i64, Ordering::Relaxed);
        SUB_FONT.store(make_font(-13, FW_NORMAL) as i64, Ordering::Relaxed);
        BADGE_FONT.store(make_font(-14, FW_BOLD) as i64, Ordering::Relaxed);
        BTN_FONT.store(make_font(-13, FW_SEMIBOLD) as i64, Ordering::Relaxed);

        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, null(), 0);
    }
}

fn set_intent(hwnd: HWND, intent: Intent) {
    if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
        st.intent = intent;
        st.last_wrong = false;
    }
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
    unsafe {
        InvalidateRect(hwnd, null(), 0);
    }
}

fn trigger_button(hwnd: HWND, id: BtnId) {
    match id {
        BtnId::Up => set_intent(hwnd, Intent::Up),
        BtnId::Down => set_intent(hwnd, Intent::Down),
        BtnId::Reset => reset_tester(hwnd),
        BtnId::Close => hide(),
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
                s.hovered,
                s.pressed,
            ),
            None => (START_POS, Intent::Any, 0, false, 0, 0, 0, 0, None, None),
        }
    };
    let (
        pos,
        intent,
        last_dir,
        last_wrong,
        page_right,
        page_wrong,
        fixed_cnt,
        topup_cnt,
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
            RoundRect(mem_dc, card_left, y, card_right, y + ROW_H, 8, 8);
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
            let mut tr = RECT { left: 70, top: y + 7, right: card_right - 12, bottom: y + 29 };
            DrawTextW(mem_dc, item_title.as_ptr(), -1, &mut tr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

            SelectObject(mem_dc, sub_f);
            SetTextColor(mem_dc, rgb(148, 163, 184));
            let item_sub = wide("Scroll UP or DOWN to check smoothness and direction");
            let mut sub_r = RECT { left: 70, top: y + 29, right: card_right - 12, bottom: y + 47 };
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

        let header = match intent {
            Intent::Up => "Checking UP scrolls (F1=UP, F2=DOWN) — red flash means wrong way",
            Intent::Down => "Checking DOWN scrolls (F1=UP, F2=DOWN) — red flash means wrong way",
            Intent::Any => "Press F1 (UP) or F2 (DOWN), then scroll below — red flash means wrong way",
        };
        let stats = format!(
            "Right: {}   Wrong: {}   Glitches fixed: {}   Top-ups: {}   Item #{:.0} / {:.0}",
            page_right, page_wrong, fixed_cnt, topup_cnt, pos, MAX_ITEMS
        );
        SelectObject(mem_dc, badge_f);
        SetTextColor(mem_dc, rgb(248, 250, 252));
        let mut hr = RECT { left: 14, top: 8, right: w - 14, bottom: 28 };
        let hw = wide(header);
        DrawTextW(mem_dc, hw.as_ptr(), -1, &mut hr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(mem_dc, sub_f);
        SetTextColor(mem_dc, rgb(148, 163, 184));
        let mut sr = RECT { left: 14, top: 28, right: w - 14, bottom: 46 };
        let sw = wide(&stats);
        DrawTextW(mem_dc, sw.as_ptr(), -1, &mut sr, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);

        // Custom flat dark-mode buttons
        SelectObject(mem_dc, btn_f);
        for b in button_layout(w) {
            let is_active = matches!(
                (b.id, intent),
                (BtnId::Up, Intent::Up) | (BtnId::Down, Intent::Down)
            );
            let is_hover = hovered == Some(b.id);
            let is_press = pressed == Some(b.id);

            let (fill, border, text_col) = match (b.id, is_active, is_press, is_hover) {
                (BtnId::Up, true, false, _) => (rgb(16, 185, 129), rgb(52, 211, 153), rgb(255, 255, 255)),
                (BtnId::Up, true, true, _) => (rgb(5, 150, 105), rgb(52, 211, 153), rgb(255, 255, 255)),
                (BtnId::Down, true, false, _) => (rgb(14, 165, 233), rgb(56, 189, 248), rgb(255, 255, 255)),
                (BtnId::Down, true, true, _) => (rgb(2, 132, 199), rgb(56, 189, 248), rgb(255, 255, 255)),
                (BtnId::Close, _, true, _) => (rgb(127, 29, 29), rgb(239, 68, 68), rgb(254, 226, 226)),
                (BtnId::Close, _, false, true) => (rgb(69, 26, 36), rgb(185, 28, 28), rgb(254, 202, 202)),
                (_, _, true, _) => (rgb(51, 65, 85), rgb(100, 116, 139), rgb(255, 255, 255)),
                (_, _, false, true) => (rgb(41, 56, 78), rgb(71, 85, 105), rgb(248, 250, 252)),
                _ => (rgb(30, 41, 59), rgb(51, 65, 85), rgb(226, 232, 240)),
            };

            let b_brush = CreateSolidBrush(fill);
            let b_pen = CreatePen(PS_SOLID, 1, border);
            let op = SelectObject(mem_dc, b_pen);
            let ob = SelectObject(mem_dc, b_brush);
            RoundRect(mem_dc, b.rc.left, b.rc.top, b.rc.right, b.rc.bottom, 8, 8);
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
        let thumb_col = if last_wrong { rgb(239, 68, 68) } else { rgb(45, 212, 191) };
        let t_brush = CreateSolidBrush(thumb_col);
        let t_pen = CreatePen(PS_SOLID, 1, thumb_col);
        let otp = SelectObject(mem_dc, t_pen);
        let otb = SelectObject(mem_dc, t_brush);
        RoundRect(mem_dc, track_x, thumb_y, track_x + 12, thumb_y + thumb_h, 6, 6);
        SelectObject(mem_dc, otp);
        SelectObject(mem_dc, otb);
        DeleteObject(t_brush);
        DeleteObject(t_pen);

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
            let bp = CreatePen(PS_SOLID, 1, border_col);
            let op3 = SelectObject(mem_dc, bp);
            let ob3 = SelectObject(mem_dc, bb);
            RoundRect(mem_dc, badge_rc.left, badge_rc.top, badge_rc.right, badge_rc.bottom, 6, 6);
            SelectObject(mem_dc, op3);
            SelectObject(mem_dc, ob3);
            DeleteObject(bb);
            DeleteObject(bp);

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
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let hit = hit_test_button(rc.right - rc.left, x, y);
            let changed = {
                let mut guard = TESTER_STATE.lock().unwrap();
                if let Some(st) = guard.as_mut() {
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
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let hit = hit_test_button(rc.right - rc.left, x, y);
            if let Some(st) = TESTER_STATE.lock().unwrap().as_mut() {
                st.pressed = hit;
            }
            if hit.is_some() {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            let (x, y) = mouse_xy(lparam);
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            let hit = hit_test_button(rc.right - rc.left, x, y);
            let clicked = {
                let mut guard = TESTER_STATE.lock().unwrap();
                if let Some(st) = guard.as_mut() {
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
            hide();
            0
        }
        WM_DESTROY => {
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

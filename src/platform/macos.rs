use crate::filter::{ScrollFilter, DEFAULT_LOCK_MS};
use std::ffi::{c_char, c_void, CString};
use std::mem::transmute;
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

const WHEEL_DELTA: i32 = 120;
const INJECTED_SIGNATURE: i64 = 0x544D_5301;
const RELEASES_URL: &str = "https://github.com/Rewdzi/TrueMouseScroll/releases/latest";
const ACCESSIBILITY_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

// CoreGraphics / CoreFoundation constants
const K_CG_HID_EVENT_TAP: u32 = 0;
const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const K_CG_EVENT_TAP_OPTION_DEFAULT: u32 = 0;
const K_CG_EVENT_SCROLL_WHEEL: u32 = 22;
const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;
const K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS_1: u32 = 11;
const K_CG_EVENT_SOURCE_USER_DATA: u32 = 42;
const K_CG_SCROLL_WHEEL_EVENT_IS_CONTINUOUS: u32 = 88;
const K_CG_SCROLL_EVENT_UNIT_LINE: u32 = 1;

// Menu item tags
const TAG_ENABLED: isize = 1001;
const TAG_AUTOFIX: isize = 1002;
const TAG_CONSISTENT_DIST: isize = 1003;
const TAG_ADAPTIVE: isize = 1004;
const TAG_ACCESSIBILITY: isize = 1010;
const TAG_UPDATES: isize = 1020;
const TAG_QUIT: isize = 1099;

type CGEventRef = *mut c_void;
type CGEventTapProxy = *mut c_void;
type CFMachPortRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type Id = *mut c_void;
type Sel = *mut c_void;
type Class = *mut c_void;

type TapCallback = extern "C" fn(CGEventTapProxy, u32, CGEventRef, *mut c_void) -> CGEventRef;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: TapCallback,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
    fn CGEventCreateScrollWheelEvent2(
        source: *const c_void,
        units: u32,
        wheel_count: u32,
        wheel1: i32,
        wheel2: i32,
        wheel3: i32,
    ) -> CGEventRef;
    fn CGEventPost(tap: u32, event: CGEventRef);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: *const c_void;
    static kCFBooleanTrue: *const c_void;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;

    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: *const c_void);
    fn CFRunLoopRun();
    fn CFRunLoopStop(rl: CFRunLoopRef);
    fn CFRelease(cf: *const c_void);
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        num_values: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *const c_void;
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: *const c_void;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> Class;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_allocateClassPair(superclass: Class, name: *const c_char, extra_bytes: usize) -> Class;
    fn class_addMethod(cls: Class, name: Sel, imp: *const c_void, types: *const c_char) -> bool;
    fn objc_registerClassPair(cls: Class);
    fn objc_msgSend();
}

struct SharedState {
    filter: Mutex<ScrollFilter>,
    timer_cvar: Condvar,
    start: Instant,
}

impl SharedState {
    fn now_ms(&self) -> i64 {
        self.start.elapsed().as_millis() as i64
    }
}

static STATE: OnceLock<SharedState> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(true);
static SHUTDOWN: AtomicBool = AtomicBool::new(false);
static TAP_PORT: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static TAP_RUNLOOP: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static STATUS_BUTTON: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

fn should_filter_scroll(is_continuous: i64, user_data: i64, axis1_delta: i64) -> bool {
    is_continuous == 0 && user_data != INJECTED_SIGNATURE && axis1_delta != 0
}

fn axis1_to_deltas(axis1_delta: i64) -> Vec<i32> {
    if axis1_delta == 0 {
        return Vec::new();
    }
    let step = if axis1_delta > 0 { WHEEL_DELTA } else { -WHEEL_DELTA };
    let count = axis1_delta.unsigned_abs().min(16) as usize;
    vec![step; count]
}

fn delta_to_axis1(delta: i32) -> i32 {
    if delta >= 0 {
        (delta / WHEEL_DELTA).max(1)
    } else {
        (delta / WHEEL_DELTA).min(-1)
    }
}

fn create_tagged_wheel_event(delta: i32) -> CGEventRef {
    let lines = delta_to_axis1(delta);
    unsafe {
        let ev = CGEventCreateScrollWheelEvent2(null(), K_CG_SCROLL_EVENT_UNIT_LINE, 1, lines, 0, 0);
        if !ev.is_null() {
            CGEventSetIntegerValueField(ev, K_CG_EVENT_SOURCE_USER_DATA, INJECTED_SIGNATURE);
        }
        ev
    }
}

fn post_wheel_deltas(deltas: &[i32]) {
    for (idx, &delta) in deltas.iter().enumerate() {
        if idx > 0 {
            thread::sleep(Duration::from_millis(3));
        }
        let ev = create_tagged_wheel_event(delta);
        if !ev.is_null() {
            unsafe {
                CGEventPost(K_CG_HID_EVENT_TAP, ev);
                CFRelease(ev);
            }
        }
    }
}

fn prompt_accessibility_if_needed() -> bool {
    unsafe {
        if AXIsProcessTrusted() {
            return true;
        }
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let opts = CFDictionaryCreate(
            null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &kCFTypeDictionaryKeyCallBacks,
            &kCFTypeDictionaryValueCallBacks,
        );
        let trusted = AXIsProcessTrustedWithOptions(opts);
        if !opts.is_null() {
            CFRelease(opts);
        }
        trusted
    }
}

extern "C" fn event_tap_callback(
    _proxy: CGEventTapProxy,
    ev_type: u32,
    event: CGEventRef,
    _user_info: *mut c_void,
) -> CGEventRef {
    if ev_type == K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT || ev_type == K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT {
        let port = TAP_PORT.load(Ordering::Acquire);
        if !port.is_null() && !SHUTDOWN.load(Ordering::Relaxed) {
            unsafe { CGEventTapEnable(port, true) };
        }
        return event;
    }

    if ev_type != K_CG_EVENT_SCROLL_WHEEL || event.is_null() || !ENABLED.load(Ordering::Relaxed) {
        return event;
    }

    let (is_continuous, user_data, axis1) = unsafe {
        (
            CGEventGetIntegerValueField(event, K_CG_SCROLL_WHEEL_EVENT_IS_CONTINUOUS),
            CGEventGetIntegerValueField(event, K_CG_EVENT_SOURCE_USER_DATA),
            CGEventGetIntegerValueField(event, K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS_1),
        )
    };

    if !should_filter_scroll(is_continuous, user_data, axis1) {
        return event;
    }

    let Some(state) = STATE.get() else {
        return event;
    };

    let deltas = axis1_to_deltas(axis1);
    let mut pass_original = false;
    let mut to_inject: Vec<i32> = Vec::new();
    let mut notify = false;

    {
        let mut f = state.filter.lock().unwrap();
        let now = state.now_ms();
        if deltas.len() == 1 {
            let blocked = f.process_wheel(deltas[0], now);
            to_inject.extend(f.drain_injections());
            if !blocked {
                pass_original = true;
            }
        } else {
            for &d in &deltas {
                let blocked = f.process_wheel(d, now);
                to_inject.extend(f.drain_injections());
                if !blocked {
                    to_inject.push(d);
                }
            }
        }
        if f.has_pending_work() {
            notify = true;
        }
    }

    if notify {
        state.timer_cvar.notify_one();
    }

    if !to_inject.is_empty() {
        post_wheel_deltas(&to_inject);
    }

    if pass_original {
        event
    } else {
        null_mut()
    }
}

fn spawn_timer_thread() {
    let _ = thread::Builder::new()
        .name("tms-macos-timer".into())
        .spawn(|| {
            let Some(state) = STATE.get() else { return };
            let mut guard = state.filter.lock().unwrap();
            while !SHUTDOWN.load(Ordering::Relaxed) {
                let now = state.now_ms();
                guard.resolve_expired(now);
                let pending = guard.drain_injections();
                let next_wait = guard.next_hold_wait_ms(state.now_ms());
                drop(guard);

                if !pending.is_empty() {
                    post_wheel_deltas(&pending);
                }

                guard = state.filter.lock().unwrap();
                if SHUTDOWN.load(Ordering::Relaxed) {
                    break;
                }
                let wait_ms = next_wait.unwrap_or(250).max(1) as u64;
                let (g, _) = state
                    .timer_cvar
                    .wait_timeout(guard, Duration::from_millis(wait_ms))
                    .unwrap();
                guard = g;
            }
        });
}

fn spawn_tap_thread() {
    let _ = thread::Builder::new()
        .name("tms-macos-tap".into())
        .spawn(|| {
            let mut prompted = false;
            while !SHUTDOWN.load(Ordering::Relaxed) {
                if !unsafe { AXIsProcessTrusted() } {
                    if !prompted {
                        prompted = true;
                        let _ = prompt_accessibility_if_needed();
                    }
                    thread::sleep(Duration::from_millis(1500));
                    continue;
                }

                let mask: u64 = 1u64 << K_CG_EVENT_SCROLL_WHEEL;
                let port = unsafe {
                    CGEventTapCreate(
                        K_CG_HID_EVENT_TAP,
                        K_CG_HEAD_INSERT_EVENT_TAP,
                        K_CG_EVENT_TAP_OPTION_DEFAULT,
                        mask,
                        event_tap_callback,
                        null_mut(),
                    )
                };
                if port.is_null() {
                    thread::sleep(Duration::from_millis(1500));
                    continue;
                }

                TAP_PORT.store(port, Ordering::Release);
                unsafe {
                    let source = CFMachPortCreateRunLoopSource(null(), port, 0);
                    let rl = CFRunLoopGetCurrent();
                    TAP_RUNLOOP.store(rl, Ordering::Release);
                    CFRunLoopAddSource(rl, source, kCFRunLoopCommonModes);
                    CGEventTapEnable(port, true);
                    CFRunLoopRun();
                    TAP_RUNLOOP.store(null_mut(), Ordering::Release);
                    TAP_PORT.store(null_mut(), Ordering::Release);
                    if !source.is_null() {
                        CFRelease(source);
                    }
                    CFRelease(port);
                }
            }
        });
}

// Typed non-variadic Objective-C message send wrappers (ABI-safe on arm64 & x86_64)
unsafe fn cls(name: &str) -> Class {
    let c = CString::new(name).unwrap();
    objc_getClass(c.as_ptr())
}

unsafe fn sel(name: &str) -> Sel {
    let c = CString::new(name).unwrap();
    sel_registerName(c.as_ptr())
}

unsafe fn msg0(obj: Id, s: Sel) -> Id {
    let f: unsafe extern "C" fn(Id, Sel) -> Id = transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn msg0_void(obj: Id, s: Sel) {
    let f: unsafe extern "C" fn(Id, Sel) = transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn msg0_isize(obj: Id, s: Sel) -> isize {
    let f: unsafe extern "C" fn(Id, Sel) -> isize = transmute(objc_msgSend as *const ());
    f(obj, s)
}

unsafe fn msg1_id(obj: Id, s: Sel, a1: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id) -> Id = transmute(objc_msgSend as *const ());
    f(obj, s, a1)
}

unsafe fn msg1_id_void(obj: Id, s: Sel, a1: Id) {
    let f: unsafe extern "C" fn(Id, Sel, Id) = transmute(objc_msgSend as *const ());
    f(obj, s, a1)
}

unsafe fn msg1_isize_void(obj: Id, s: Sel, a1: isize) {
    let f: unsafe extern "C" fn(Id, Sel, isize) = transmute(objc_msgSend as *const ());
    f(obj, s, a1)
}

unsafe fn msg1_bool(obj: Id, s: Sel, a1: isize) -> bool {
    let f: unsafe extern "C" fn(Id, Sel, isize) -> bool = transmute(objc_msgSend as *const ());
    f(obj, s, a1)
}

unsafe fn msg1_f64(obj: Id, s: Sel, a1: f64) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, f64) -> Id = transmute(objc_msgSend as *const ());
    f(obj, s, a1)
}

unsafe fn msg1_cstr(obj: Id, s: Sel, a1: *const c_char) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, *const c_char) -> Id = transmute(objc_msgSend as *const ());
    f(obj, s, a1)
}

unsafe fn msg3_init_menu_item(obj: Id, s: Sel, title: Id, action: Sel, key_eq: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id, Sel, Id) -> Id = transmute(objc_msgSend as *const ());
    f(obj, s, title, action, key_eq)
}

unsafe fn nsstring(text: &str) -> Id {
    let c = CString::new(text).unwrap();
    msg1_cstr(cls("NSString"), sel("stringWithUTF8String:"), c.as_ptr())
}

unsafe fn update_status_title() {
    let btn = STATUS_BUTTON.load(Ordering::Acquire);
    if !btn.is_null() {
        let label = if ENABLED.load(Ordering::Relaxed) { "↕" } else { "↕×" };
        msg1_id_void(btn, sel("setTitle:"), nsstring(label));
    }
}

extern "C" fn menu_action_imp(_this: Id, _cmd: Sel, sender: Id) {
    let tag = unsafe { msg0_isize(sender, sel("tag")) };
    match tag {
        TAG_ENABLED => {
            let next = !ENABLED.load(Ordering::Relaxed);
            ENABLED.store(next, Ordering::Relaxed);
            if let Some(state) = STATE.get() {
                state.filter.lock().unwrap().reset_direction_state();
            }
            unsafe {
                msg1_isize_void(sender, sel("setState:"), if next { 1 } else { 0 });
                update_status_title();
            }
        }
        TAG_AUTOFIX => {
            if let Some(state) = STATE.get() {
                let mut f = state.filter.lock().unwrap();
                f.forward_convert_mode = !f.forward_convert_mode;
                let checked = f.forward_convert_mode;
                f.reset_direction_state();
                unsafe { msg1_isize_void(sender, sel("setState:"), if checked { 1 } else { 0 }) };
            }
        }
        TAG_CONSISTENT_DIST => {
            if let Some(state) = STATE.get() {
                let mut f = state.filter.lock().unwrap();
                f.consistent_distance_mode = !f.consistent_distance_mode;
                let checked = f.consistent_distance_mode;
                unsafe { msg1_isize_void(sender, sel("setState:"), if checked { 1 } else { 0 }) };
            }
        }
        TAG_ADAPTIVE => {
            if let Some(state) = STATE.get() {
                let mut f = state.filter.lock().unwrap();
                f.adaptive_mode = !f.adaptive_mode;
                let checked = f.adaptive_mode;
                unsafe { msg1_isize_void(sender, sel("setState:"), if checked { 1 } else { 0 }) };
            }
        }
        TAG_ACCESSIBILITY => {
            let _ = Command::new("open").arg(ACCESSIBILITY_URL).spawn();
        }
        TAG_UPDATES => {
            let _ = Command::new("open").arg(RELEASES_URL).spawn();
        }
        TAG_QUIT => {
            SHUTDOWN.store(true, Ordering::SeqCst);
            if let Some(state) = STATE.get() {
                state.timer_cvar.notify_all();
            }
            let rl = TAP_RUNLOOP.load(Ordering::Acquire);
            if !rl.is_null() {
                unsafe { CFRunLoopStop(rl) };
            }
            unsafe {
                let app = msg0(cls("NSApplication"), sel("sharedApplication"));
                msg1_id_void(app, sel("terminate:"), null_mut());
            }
        }
        _ => {}
    }
}

unsafe fn register_menu_handler_class() -> Class {
    let existing = cls("TMSMenuHandler");
    if !existing.is_null() {
        return existing;
    }
    let name = CString::new("TMSMenuHandler").unwrap();
    let sig = CString::new("v@:@").unwrap();
    let new_cls = objc_allocateClassPair(cls("NSObject"), name.as_ptr(), 0);
    class_addMethod(
        new_cls,
        sel("menuAction:"),
        menu_action_imp as *const c_void,
        sig.as_ptr(),
    );
    objc_registerClassPair(new_cls);
    new_cls
}

unsafe fn add_menu_item(menu: Id, handler: Id, title: &str, tag: isize, checked: Option<bool>) {
    let alloc = msg0(cls("NSMenuItem"), sel("alloc"));
    let item = msg3_init_menu_item(
        alloc,
        sel("initWithTitle:action:keyEquivalent:"),
        nsstring(title),
        sel("menuAction:"),
        nsstring(""),
    );
    msg1_id_void(item, sel("setTarget:"), handler);
    msg1_isize_void(item, sel("setTag:"), tag);
    if let Some(on) = checked {
        msg1_isize_void(item, sel("setState:"), if on { 1 } else { 0 });
    }
    msg1_id_void(menu, sel("addItem:"), item);
}

unsafe fn add_separator(menu: Id) {
    let sep = msg0(cls("NSMenuItem"), sel("separatorItem"));
    msg1_id_void(menu, sel("addItem:"), sep);
}

fn run_menu_bar_app() {
    unsafe {
        let pool = msg0(msg0(cls("NSAutoreleasePool"), sel("alloc")), sel("init"));
        let app = msg0(cls("NSApplication"), sel("sharedApplication"));
        // Accessory app: lives in menu bar with no Dock icon
        let _ = msg1_bool(app, sel("setActivationPolicy:"), 1);

        let bar = msg0(cls("NSStatusBar"), sel("systemStatusBar"));
        let status_item = msg1_f64(bar, sel("statusItemWithLength:"), -1.0);
        let button = msg0(status_item, sel("button"));
        STATUS_BUTTON.store(button, Ordering::Release);
        update_status_title();
        if !button.is_null() {
            msg1_id_void(button, sel("setToolTip:"), nsstring("True Mouse Scroll"));
        }

        let handler_cls = register_menu_handler_class();
        let handler = msg0(msg0(handler_cls, sel("alloc")), sel("init"));

        let menu = msg0(msg0(cls("NSMenu"), sel("alloc")), sel("init"));
        add_menu_item(menu, handler, "Enabled (uncheck for games)", TAG_ENABLED, Some(true));
        add_menu_item(menu, handler, "Auto-fix wrong ticks (keep scrolling)", TAG_AUTOFIX, Some(true));
        add_menu_item(menu, handler, "Keep scroll distance consistent", TAG_CONSISTENT_DIST, Some(true));
        add_menu_item(menu, handler, "Auto-adjust wait time", TAG_ADAPTIVE, Some(false));
        add_separator(menu);
        add_menu_item(menu, handler, "Open Accessibility Settings...", TAG_ACCESSIBILITY, None);
        add_menu_item(menu, handler, "Check for updates...", TAG_UPDATES, None);
        add_separator(menu);
        add_menu_item(menu, handler, "Quit True Mouse Scroll", TAG_QUIT, None);

        msg1_id_void(status_item, sel("setMenu:"), menu);

        spawn_timer_thread();
        spawn_tap_thread();

        msg0_void(app, sel("run"));
        msg0_void(pool, sel("drain"));
    }
}

pub fn run() {
    let mut headless = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-V" | "--version" => {
                println!("True Mouse Scroll {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "-h" | "--help" => {
                println!(
                    "True Mouse Scroll v{} (macOS)\n\n\
                     USAGE:\n  TrueMouseScroll [OPTIONS]\n\n\
                     OPTIONS:\n  \
                       --headless    Run scroll filter without menu bar UI\n  \
                       -V, --version Print version and exit\n  \
                       -h, --help    Print help and exit",
                    env!("CARGO_PKG_VERSION")
                );
                return;
            }
            "--headless" => headless = true,
            _ => {}
        }
    }

    let _ = STATE.set(SharedState {
        filter: Mutex::new(ScrollFilter::new(false, DEFAULT_LOCK_MS, true)),
        timer_cvar: Condvar::new(),
        start: Instant::now(),
    });

    if headless {
        spawn_timer_thread();
        spawn_tap_thread();
        loop {
            thread::sleep(Duration::from_secs(60));
        }
    } else {
        run_menu_bar_app();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trackpad_and_injected_events_are_never_filtered() {
        // Discrete physical wheel: filter
        assert!(should_filter_scroll(0, 0, -1));
        assert!(should_filter_scroll(0, 0, 2));
        // Trackpad / Magic Mouse continuous scroll: leave untouched
        assert!(!should_filter_scroll(1, 0, -5));
        // Our own injected events: never loop back
        assert!(!should_filter_scroll(0, INJECTED_SIGNATURE, -1));
        // Zero delta: ignore
        assert!(!should_filter_scroll(0, 0, 0));
    }

    #[test]
    fn axis1_notch_conversion_round_trips_cleanly() {
        assert_eq!(axis1_to_deltas(-3), vec![-120, -120, -120]);
        assert_eq!(axis1_to_deltas(2), vec![120, 120]);
        assert_eq!(delta_to_axis1(-120), -1);
        assert_eq!(delta_to_axis1(120), 1);
    }

    #[test]
    fn coregraphics_tagged_scroll_event_round_trips_on_macos() {
        let ev = create_tagged_wheel_event(-120);
        assert!(!ev.is_null(), "CGEventCreateScrollWheelEvent2 returned null");
        unsafe {
            assert_eq!(CGEventGetIntegerValueField(ev, K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS_1), -1);
            assert_eq!(CGEventGetIntegerValueField(ev, K_CG_SCROLL_WHEEL_EVENT_IS_CONTINUOUS), 0);
            assert_eq!(CGEventGetIntegerValueField(ev, K_CG_EVENT_SOURCE_USER_DATA), INJECTED_SIGNATURE);
            CFRelease(ev);
        }
    }

    #[test]
    fn objc_menu_handler_class_registers_cleanly() {
        unsafe {
            let pool = msg0(msg0(cls("NSAutoreleasePool"), sel("alloc")), sel("init"));
            let handler_cls = register_menu_handler_class();
            assert!(!handler_cls.is_null());
            let s = nsstring("True Mouse Scroll");
            assert!(!s.is_null());
            msg0_void(pool, sel("drain"));
        }
    }
}

use crate::filter::{ScrollFilter, DEFAULT_LOCK_MS};
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, Device, EventType, InputEvent, KeyCode, RelativeAxisCode};
use std::collections::HashSet;
use std::io;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const VIRTUAL_DEVICE_NAME: &str = "True Mouse Scroll Virtual Mouse";
const WHEEL_DELTA: i32 = 120;
const RESCAN_INTERVAL_MS: u64 = 2000;
const POLL_TIMEOUT_MS: i32 = 200;

static SHUTDOWN: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_signal(_sig: libc::c_int) {
    SHUTDOWN.store(true, Ordering::SeqCst);
}

#[derive(Clone, Debug)]
struct LinuxConfig {
    adaptive_mode: bool,
    forward_convert_mode: bool,
    consistent_distance_mode: bool,
    lock_ms: i32,
    verbose: bool,
}

impl Default for LinuxConfig {
    fn default() -> Self {
        Self {
            adaptive_mode: false,
            forward_convert_mode: true,
            consistent_distance_mode: true,
            lock_ms: DEFAULT_LOCK_MS,
            verbose: false,
        }
    }
}

enum CliAction {
    Run(LinuxConfig),
    ExitOk,
    ExitErr,
}

fn parse_args<I: IntoIterator<Item = String>>(args: I) -> CliAction {
    let mut cfg = LinuxConfig::default();
    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!(
                    "True Mouse Scroll v{} (Linux evdev/uinput)\n\n\
                     USAGE:\n  true-mouse-scroll [OPTIONS]\n\n\
                     OPTIONS:\n  \
                       --block-only               Drop glitches instead of flipping them forward\n  \
                       --no-consistent-distance   Disable consistent swipe-distance top-ups\n  \
                       --adaptive                 Enable auto-adjusting reverse wait time\n  \
                       --lock-ms <MS>             Fixed reverse wait time in ms (default: {})\n  \
                       -v, --verbose              Log attached mice and fixed glitches\n  \
                       -V, --version              Print version and exit\n  \
                       -h, --help                 Print help and exit",
                    env!("CARGO_PKG_VERSION"),
                    DEFAULT_LOCK_MS
                );
                return CliAction::ExitOk;
            }
            "-V" | "--version" => {
                println!("True Mouse Scroll {}", env!("CARGO_PKG_VERSION"));
                return CliAction::ExitOk;
            }
            "--block-only" => cfg.forward_convert_mode = false,
            "--no-consistent-distance" => cfg.consistent_distance_mode = false,
            "--adaptive" => cfg.adaptive_mode = true,
            "-v" | "--verbose" => cfg.verbose = true,
            "--lock-ms" => {
                let Some(val) = iter.next() else {
                    eprintln!("Error: --lock-ms requires a millisecond value (e.g. --lock-ms 1200)");
                    return CliAction::ExitErr;
                };
                match val.parse::<i32>() {
                    Ok(ms) if (60..=3000).contains(&ms) => cfg.lock_ms = ms,
                    _ => {
                        eprintln!("Error: --lock-ms must be between 60 and 3000 (got '{}')", val);
                        return CliAction::ExitErr;
                    }
                }
            }
            other => {
                eprintln!("Unknown option '{}'. Run with --help for usage.", other);
                return CliAction::ExitErr;
            }
        }
    }
    CliAction::Run(cfg)
}

fn is_our_virtual_device(name: Option<&str>) -> bool {
    name.map(|n| n.starts_with(VIRTUAL_DEVICE_NAME)).unwrap_or(false)
}

fn is_candidate_mouse(dev: &Device) -> bool {
    if is_our_virtual_device(dev.name()) {
        return false;
    }
    let Some(rel) = dev.supported_relative_axes() else {
        return false;
    };
    if !rel.contains(RelativeAxisCode::REL_WHEEL) {
        return false;
    }
    let has_pointer = rel.contains(RelativeAxisCode::REL_X) && rel.contains(RelativeAxisCode::REL_Y);
    let has_left_btn = dev
        .supported_keys()
        .map(|k| k.contains(KeyCode::BTN_LEFT))
        .unwrap_or(false);
    has_pointer || has_left_btn
}

fn wheel_events_for_delta(delta: i32) -> [InputEvent; 2] {
    let notches = if delta >= 0 {
        (delta / WHEEL_DELTA).max(1)
    } else {
        (delta / WHEEL_DELTA).min(-1)
    };
    let hi_res = notches * WHEEL_DELTA;
    [
        InputEvent::new(EventType::RELATIVE.0, RelativeAxisCode::REL_WHEEL.0, notches),
        InputEvent::new(EventType::RELATIVE.0, RelativeAxisCode::REL_WHEEL_HI_RES.0, hi_res),
    ]
}

fn split_notches_to_deltas(raw_notches: i32) -> Vec<i32> {
    if raw_notches == 0 {
        return Vec::new();
    }
    let step = raw_notches.signum() * WHEEL_DELTA;
    let count = raw_notches.unsigned_abs().min(16) as usize;
    vec![step; count]
}

fn create_virtual_clone(src: &Device) -> io::Result<VirtualDevice> {
    let mut rel_axes = AttributeSet::<RelativeAxisCode>::new();
    if let Some(axes) = src.supported_relative_axes() {
        for axis in axes.iter() {
            rel_axes.insert(axis);
        }
    }
    rel_axes.insert(RelativeAxisCode::REL_WHEEL);
    rel_axes.insert(RelativeAxisCode::REL_WHEEL_HI_RES);

    let mut builder = VirtualDevice::builder()?
        .name(VIRTUAL_DEVICE_NAME)
        .with_relative_axes(&rel_axes)?;

    if let Some(keys) = src.supported_keys() {
        builder = builder.with_keys(keys)?;
    }
    builder.build()
}

struct SharedDevice {
    filter: ScrollFilter,
    vdev: VirtualDevice,
    start: Instant,
    alive: bool,
    verbose: bool,
    name: String,
}

impl SharedDevice {
    fn now_ms(&self) -> i64 {
        self.start.elapsed().as_millis() as i64
    }

    fn emit_deltas(&mut self, deltas: &[i32]) {
        for (idx, &delta) in deltas.iter().enumerate() {
            if idx > 0 {
                thread::sleep(Duration::from_millis(3));
            }
            let events = wheel_events_for_delta(delta);
            if let Err(e) = self.vdev.emit(&events) {
                if self.verbose {
                    eprintln!("[{}] virtual emit error: {}", self.name, e);
                }
                break;
            }
        }
    }
}

fn run_device_worker(path: PathBuf, mut dev: Device, cfg: LinuxConfig, active: Arc<Mutex<HashSet<PathBuf>>>) {
    let dev_name = dev.name().unwrap_or("Unknown Mouse").to_string();
    let vdev = match create_virtual_clone(&dev) {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "Could not open /dev/uinput for '{}' ({}): {}",
                dev_name,
                path.display(),
                e
            );
            if e.kind() == io::ErrorKind::PermissionDenied {
                eprintln!(
                    "Permission denied on /dev/uinput. Run the included install.sh (sets udev rules and input group), or run with sudo."
                );
            }
            active.lock().unwrap().remove(&path);
            return;
        }
    };

    if let Err(e) = dev.grab() {
        eprintln!("Could not grab '{}' ({}): {}", dev_name, path.display(), e);
        active.lock().unwrap().remove(&path);
        return;
    }

    if cfg.verbose {
        eprintln!("Attached to '{}' ({})", dev_name, path.display());
    }

    let mut filter = ScrollFilter::new(cfg.adaptive_mode, cfg.lock_ms, cfg.forward_convert_mode);
    filter.consistent_distance_mode = cfg.consistent_distance_mode;

    let shared = Arc::new((
        Mutex::new(SharedDevice {
            filter,
            vdev,
            start: Instant::now(),
            alive: true,
            verbose: cfg.verbose,
            name: dev_name.clone(),
        }),
        Condvar::new(),
    ));

    let timer_shared = Arc::clone(&shared);
    let timer_handle = thread::Builder::new()
        .name(format!("tms-timer-{}", path.file_name().and_then(|s| s.to_str()).unwrap_or("dev")))
        .spawn(move || {
            let (lock, cvar) = &*timer_shared;
            let mut guard = lock.lock().unwrap();
            while guard.alive && !SHUTDOWN.load(Ordering::Relaxed) {
                let now = guard.now_ms();
                guard.filter.resolve_expired(now);
                let pending = guard.filter.drain_injections();
                if !pending.is_empty() {
                    guard.emit_deltas(&pending);
                }
                if let Some(wait_ms) = guard.filter.next_hold_wait_ms(guard.now_ms()) {
                    let dur = Duration::from_millis(wait_ms.max(1) as u64);
                    let (g, _) = cvar.wait_timeout(guard, dur).unwrap();
                    guard = g;
                } else {
                    let (g, _) = cvar.wait_timeout(guard, Duration::from_millis(250)).unwrap();
                    guard = g;
                }
            }
        });

    let fd = dev.as_raw_fd();
    let mut passthrough: Vec<InputEvent> = Vec::with_capacity(16);

    while !SHUTDOWN.load(Ordering::Relaxed) {
        let mut pfd = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut pfd, 1, POLL_TIMEOUT_MS) };
        if ready < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
        if ready == 0 {
            continue;
        }
        if (pfd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL)) != 0 {
            break;
        }

        let events: Vec<InputEvent> = match dev.fetch_events() {
            Ok(iter) => iter.collect(),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            Err(_) => break,
        };

        let (lock, cvar) = &*shared;
        let mut guard = lock.lock().unwrap();
        let mut notify_timer = false;

        for ev in events {
            let et = ev.event_type();
            if et == EventType::SYNCHRONIZATION {
                if !passthrough.is_empty() {
                    let _ = guard.vdev.emit(&passthrough);
                    passthrough.clear();
                }
                continue;
            }
            if et == EventType::MISC {
                continue;
            }
            if et == EventType::RELATIVE && ev.code() == RelativeAxisCode::REL_WHEEL_HI_RES.0 {
                // Filtered via discrete REL_WHEEL and re-emitted paired with REL_WHEEL_HI_RES
                continue;
            }
            if et == EventType::RELATIVE && ev.code() == RelativeAxisCode::REL_WHEEL.0 {
                if !passthrough.is_empty() {
                    let _ = guard.vdev.emit(&passthrough);
                    passthrough.clear();
                }
                for delta in split_notches_to_deltas(ev.value()) {
                    let now = guard.now_ms();
                    let blocked = guard.filter.process_wheel(delta, now);
                    let mut to_emit = guard.filter.drain_injections();
                    if !blocked {
                        to_emit.push(delta);
                    }
                    if !to_emit.is_empty() {
                        guard.emit_deltas(&to_emit);
                    }
                    if guard.filter.has_pending_work() {
                        notify_timer = true;
                    }
                    if guard.verbose && blocked {
                        eprintln!(
                            "[{}] filtered delta={} (caught={}, fixed={})",
                            guard.name,
                            delta,
                            guard.filter.total_blocked,
                            guard.filter.total_converted
                        );
                    }
                }
                continue;
            }
            passthrough.push(ev);
        }

        if !passthrough.is_empty() {
            let _ = guard.vdev.emit(&passthrough);
            passthrough.clear();
        }
        drop(guard);
        if notify_timer {
            cvar.notify_one();
        }
    }

    {
        let (lock, cvar) = &*shared;
        let mut guard = lock.lock().unwrap();
        guard.alive = false;
        cvar.notify_all();
    }
    if let Ok(h) = timer_handle {
        let _ = h.join();
    }
    let _ = dev.ungrab();
    if cfg.verbose {
        eprintln!("Detached from '{}' ({})", dev_name, path.display());
    }
    active.lock().unwrap().remove(&path);
}

pub fn run() {
    let cfg = match parse_args(std::env::args()) {
        CliAction::Run(c) => c,
        CliAction::ExitOk => return,
        CliAction::ExitErr => std::process::exit(2),
    };

    unsafe {
        libc::signal(libc::SIGINT, handle_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, handle_signal as *const () as libc::sighandler_t);
    }

    let active: Arc<Mutex<HashSet<PathBuf>>> = Arc::new(Mutex::new(HashSet::new()));
    let mut warned_empty = false;

    while !SHUTDOWN.load(Ordering::Relaxed) {
        let mut found_any = false;
        for (path, dev) in evdev::enumerate() {
            if !is_candidate_mouse(&dev) {
                continue;
            }
            found_any = true;
            let mut set = active.lock().unwrap();
            if set.contains(&path) {
                continue;
            }
            set.insert(path.clone());
            drop(set);

            let cfg_clone = cfg.clone();
            let active_clone = Arc::clone(&active);
            let _ = thread::Builder::new()
                .name("tms-mouse".into())
                .spawn(move || run_device_worker(path, dev, cfg_clone, active_clone));
        }

        if !found_any && !warned_empty {
            warned_empty = true;
            eprintln!(
                "True Mouse Scroll v{} waiting for a scroll-wheel mouse on /dev/input/event* \
                 (if no mice appear, run install.sh to add your user to the 'input' group).",
                env!("CARGO_PKG_VERSION")
            );
        }

        let mut slept = 0u64;
        while slept < RESCAN_INTERVAL_MS && !SHUTDOWN.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));
            slept += 100;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_own_virtual_mouse_name() {
        assert!(is_our_virtual_device(Some(VIRTUAL_DEVICE_NAME)));
        assert!(is_our_virtual_device(Some("True Mouse Scroll Virtual Mouse #2")));
        assert!(!is_our_virtual_device(Some("Logitech G Pro Wireless")));
        assert!(!is_our_virtual_device(None));
    }

    #[test]
    fn wheel_delta_conversion_pairs_standard_and_hires_notches() {
        let up = wheel_events_for_delta(120);
        assert_eq!(up[0].event_type(), EventType::RELATIVE);
        assert_eq!(up[0].code(), RelativeAxisCode::REL_WHEEL.0);
        assert_eq!(up[0].value(), 1);
        assert_eq!(up[1].code(), RelativeAxisCode::REL_WHEEL_HI_RES.0);
        assert_eq!(up[1].value(), 120);

        let down = wheel_events_for_delta(-120);
        assert_eq!(down[0].value(), -1);
        assert_eq!(down[1].value(), -120);

        assert_eq!(split_notches_to_deltas(-3), vec![-120, -120, -120]);
        assert_eq!(split_notches_to_deltas(2), vec![120, 120]);
        assert!(split_notches_to_deltas(0).is_empty());
    }

    #[test]
    fn cli_flag_parsing_handles_defaults_and_options() {
        match parse_args(["true-mouse-scroll".into(), "--block-only".into(), "--lock-ms".into(), "800".into()]) {
            CliAction::Run(cfg) => {
                assert!(!cfg.forward_convert_mode);
                assert_eq!(cfg.lock_ms, 800);
                assert!(cfg.consistent_distance_mode);
            }
            _ => panic!("expected Run"),
        }
        assert!(matches!(parse_args(["true-mouse-scroll".into(), "--version".into()]), CliAction::ExitOk));
        assert!(matches!(parse_args(["true-mouse-scroll".into(), "--lock-ms".into(), "10".into()]), CliAction::ExitErr));
    }

    #[test]
    fn linux_filter_pipeline_flips_wrong_notch_forward_into_paired_events() {
        let mut f = ScrollFilter::new(false, DEFAULT_LOCK_MS, true);
        // Seed clean downward scroll (5 notches), then inject 1 upward hardware glitch
        let mut t = 1000i64;
        for _ in 0..5 {
            let _ = f.process_wheel(-120, t);
            t += 20;
        }
        let _ = f.drain_injections();
        let blocked = f.process_wheel(120, t);
        assert!(blocked);
        let emitted = f.drain_injections();
        assert_eq!(emitted, vec![-120]);
        let evs = wheel_events_for_delta(emitted[0]);
        assert_eq!(evs[0].value(), -1);
        assert_eq!(evs[1].value(), -120);
    }
}

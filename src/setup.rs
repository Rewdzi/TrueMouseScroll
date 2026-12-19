#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("TrueMouseScrollSetup is the Windows installer. Use install.sh on Linux or the .dmg on macOS.");
    std::process::exit(1);
}

#[cfg(windows)]
fn main() {
    win_setup::main();
}

#[cfg(windows)]
mod win_setup {
use std::ffi::OsStr;
use std::fs;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, COLOR_BTNFACE, DEFAULT_CHARSET, FW_BOLD, FW_NORMAL, HFONT,
};
use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_DELAY_UNTIL_REBOOT};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_WRITE, REG_DWORD, REG_SZ,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetDlgItem,
    GetMessageW, GetSystemMetrics, LoadCursorW, LoadIconW, MessageBoxW, PostQuitMessage,
    RegisterClassW, SendMessageW, TranslateMessage, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX,
    BS_DEFPUSHBUTTON, BS_PUSHBUTTON, IDC_ARROW, IDI_APPLICATION, IDYES, MB_ICONERROR,
    MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO, MSG, SM_CXSCREEN, SM_CYSCREEN,
    SW_SHOWNORMAL, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_SETFONT, WNDCLASSW, WS_CAPTION, WS_CHILD,
    WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};

const BST_CHECKED: usize = 1;

const PAYLOAD_EXE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/dist/TrueMouseScroll.exe"));
const PAYLOAD_README: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"));
const PAYLOAD_LICENSE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/LICENSE"));

const PRODUCT_NAME: &str = "True Mouse Scroll";
const FOLDER_NAME: &str = "TrueMouseScroll";
const PRODUCT_VERSION: &str = "2.2.0";
const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const UNINSTALL_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\TrueMouseScroll";

const CTRL_STARTUP: isize = 101;
const CTRL_LAUNCH: isize = 102;
const CTRL_INSTALL: isize = 103;
const CTRL_CANCEL: isize = 104;

static TITLE_FONT: AtomicI64 = AtomicI64::new(0);
static BODY_FONT: AtomicI64 = AtomicI64::new(0);

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join(FOLDER_NAME)
}

fn installed_exe() -> PathBuf {
    install_dir().join("TrueMouseScroll.exe")
}

fn msg_box(hwnd: HWND, text: &str, title: &str, flags: u32) -> i32 {
    let t = wide(text);
    let cap = wide(title);
    unsafe { MessageBoxW(hwnd, t.as_ptr(), cap.as_ptr(), flags) }
}

pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1].eq_ignore_ascii_case("--cleanup") {
        cleanup_installation(&args[2]);
        return;
    }
    if args.len() >= 2 && args[1].eq_ignore_ascii_case("--uninstall") {
        uninstall();
        return;
    }

    run_setup_ui();
}

fn stop_running_app() {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap as isize == -1 {
            return;
        }
        let mut entry: PROCESSENTRY32W = zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if name.eq_ignore_ascii_case("TrueMouseScroll.exe") {
                    let h = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, entry.th32ProcessID);
                    if !h.is_null() {
                        TerminateProcess(h, 0);
                        WaitForSingleObject(h, 3000);
                        CloseHandle(h);
                    }
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
}

fn reg_set_sz(key: HKEY, name: &str, value: &str) -> Result<(), String> {
    let n = wide(name);
    let v = wide(value);
    let bytes = (v.len() * size_of::<u16>()) as u32;
    let status = unsafe { RegSetValueExW(key, n.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, bytes) };
    if status != 0 {
        return Err(format!("Registry write failed ({}): error {}", name, status));
    }
    Ok(())
}

fn reg_set_dword(key: HKEY, name: &str, value: u32) -> Result<(), String> {
    let n = wide(name);
    let bytes = value.to_le_bytes();
    let status = unsafe { RegSetValueExW(key, n.as_ptr(), 0, REG_DWORD, bytes.as_ptr(), 4) };
    if status != 0 {
        return Err(format!("Registry write failed ({}): error {}", name, status));
    }
    Ok(())
}

fn reg_create_hkcu(subkey: &str) -> Result<HKEY, String> {
    let path = wide(subkey);
    let mut key: HKEY = null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            path.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE | KEY_SET_VALUE,
            null(),
            &mut key,
            null_mut(),
        )
    };
    if status != 0 || key.is_null() {
        return Err(format!("Could not open registry key {}: error {}", subkey, status));
    }
    Ok(key)
}

fn same_path(a: &Path, b: &Path) -> bool {
    let ca = fs::canonicalize(a).unwrap_or_else(|_| a.to_path_buf());
    let cb = fs::canonicalize(b).unwrap_or_else(|_| b.to_path_buf());
    ca.to_string_lossy().eq_ignore_ascii_case(&cb.to_string_lossy())
}

fn install(start_with_windows: bool, launch_after: bool) -> Result<(), String> {
    let dir = install_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    stop_running_app();

    let exe_dst = installed_exe();
    fs::write(&exe_dst, PAYLOAD_EXE).map_err(|e| e.to_string())?;
    fs::write(dir.join("README.md"), PAYLOAD_README).map_err(|e| e.to_string())?;
    fs::write(dir.join("LICENSE"), PAYLOAD_LICENSE).map_err(|e| e.to_string())?;

    let setup_dst = dir.join("TrueMouseScrollSetup.exe");
    if let Ok(self_exe) = std::env::current_exe() {
        if !same_path(&self_exe, &setup_dst) {
            fs::copy(&self_exe, &setup_dst).map_err(|e| e.to_string())?;
        }
    }

    let run_key = reg_create_hkcu(RUN_KEY_PATH)?;
    if start_with_windows {
        let cmd = format!("\"{}\" --startup", exe_dst.display());
        let res = reg_set_sz(run_key, FOLDER_NAME, &cmd);
        unsafe { RegCloseKey(run_key) };
        res?;
    } else {
        let name = wide(FOLDER_NAME);
        unsafe {
            RegDeleteValueW(run_key, name.as_ptr());
            RegCloseKey(run_key);
        }
    }

    let uninst_key = reg_create_hkcu(UNINSTALL_KEY_PATH)?;
    let uninst_cmd = format!("\"{}\" --uninstall", setup_dst.display());
    let res: Result<(), String> = (|| {
        reg_set_sz(uninst_key, "DisplayName", PRODUCT_NAME)?;
        reg_set_sz(uninst_key, "DisplayVersion", PRODUCT_VERSION)?;
        reg_set_sz(uninst_key, "Publisher", "Rewdzi")?;
        reg_set_sz(uninst_key, "InstallLocation", &dir.to_string_lossy())?;
        reg_set_sz(uninst_key, "DisplayIcon", &exe_dst.to_string_lossy())?;
        reg_set_sz(uninst_key, "UninstallString", &uninst_cmd)?;
        reg_set_dword(uninst_key, "NoModify", 1)?;
        reg_set_dword(uninst_key, "NoRepair", 1)?;
        reg_set_dword(uninst_key, "EstimatedSize", 512)?;
        Ok(())
    })();
    unsafe { RegCloseKey(uninst_key) };
    res?;

    if launch_after {
        let op = wide("open");
        let file = wide(&exe_dst.to_string_lossy());
        unsafe {
            ShellExecuteW(null_mut(), op.as_ptr(), file.as_ptr(), null(), null(), SW_SHOWNORMAL);
        }
    }
    Ok(())
}

fn uninstall() {
    let ans = msg_box(
        null_mut(),
        "Remove True Mouse Scroll and its automatic-start entry?",
        "Uninstall True Mouse Scroll",
        MB_YESNO | MB_ICONQUESTION,
    );
    if ans != IDYES {
        return;
    }

    stop_running_app();
    if let Ok(run_key) = reg_create_hkcu(RUN_KEY_PATH) {
        let name = wide(FOLDER_NAME);
        unsafe {
            RegDeleteValueW(run_key, name.as_ptr());
            RegCloseKey(run_key);
        }
    }
    let sub = wide(UNINSTALL_KEY_PATH);
    unsafe {
        RegDeleteTreeW(HKEY_CURRENT_USER, sub.as_ptr());
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let cleanup_path = std::env::temp_dir().join(format!("TrueMouseScrollCleanup-{:x}.exe", stamp));
    if let Ok(self_exe) = std::env::current_exe() {
        if fs::copy(&self_exe, &cleanup_path).is_ok() {
            let _ = Command::new(&cleanup_path)
                .current_dir(std::env::temp_dir())
                .arg("--cleanup")
                .arg(install_dir())
                .spawn();
        }
    }
}

fn cleanup_installation(requested: &str) {
    let _ = std::env::set_current_dir(std::env::temp_dir());
    let expected = install_dir();
    let req_path = PathBuf::from(requested);
    if same_path(&expected, &req_path) {
        for _ in 0..8 {
            thread::sleep(Duration::from_millis(400));
            if !req_path.exists() {
                break;
            }
            if fs::remove_dir_all(&req_path).is_ok() {
                break;
            }
        }
    }
    if let Ok(self_exe) = std::env::current_exe() {
        let w = wide(&self_exe.to_string_lossy());
        unsafe {
            MoveFileExW(w.as_ptr(), null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
    }
}

fn run_setup_ui() {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let icon = LoadIconW(hinst, 1 as *const u16);
        let icon = if icon.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            icon
        };

        let cls = wide("TrueMouseScrollSetupClass");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(setup_wnd_proc),
            hInstance: hinst,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as _,
            lpszClassName: cls.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);

        let win_w = 500;
        let win_h = 285;
        let x = (GetSystemMetrics(SM_CXSCREEN) - win_w) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - win_h) / 2;

        let cap = wide("Install True Mouse Scroll");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            cap.as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            win_w,
            win_h,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            return;
        }

        let face = wide("Segoe UI");
        let title_font = CreateFontW(-26, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, face.as_ptr());
        let body_font = CreateFontW(-14, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, face.as_ptr());
        TITLE_FONT.store(title_font as i64, Ordering::Relaxed);
        BODY_FONT.store(body_font as i64, Ordering::Relaxed);

        let static_cls = wide("STATIC");
        let btn_cls = wide("BUTTON");

        let title_txt = wide("True Mouse Scroll");
        let title_lbl = CreateWindowExW(0, static_cls.as_ptr(), title_txt.as_ptr(), WS_CHILD | WS_VISIBLE, 24, 18, 430, 34, hwnd, null_mut(), hinst, null());
        SendMessageW(title_lbl, WM_SETFONT, title_font as WPARAM, 1);

        let desc_txt = wide("Stops a worn mouse wheel from randomly scrolling the wrong way.\r\n\r\nInstalls only for your Windows account. No administrator rights required.");
        let desc_lbl = CreateWindowExW(0, static_cls.as_ptr(), desc_txt.as_ptr(), WS_CHILD | WS_VISIBLE, 26, 60, 435, 68, hwnd, null_mut(), hinst, null());
        SendMessageW(desc_lbl, WM_SETFONT, body_font as WPARAM, 1);

        let chk1_txt = wide("Start True Mouse Scroll automatically when I sign in");
        let chk1 = CreateWindowExW(0, btn_cls.as_ptr(), chk1_txt.as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 26, 138, 430, 24, hwnd, CTRL_STARTUP as _, hinst, null());
        SendMessageW(chk1, WM_SETFONT, body_font as WPARAM, 1);
        SendMessageW(chk1, BM_SETCHECK, BST_CHECKED as WPARAM, 0);

        let chk2_txt = wide("Launch True Mouse Scroll after installation");
        let chk2 = CreateWindowExW(0, btn_cls.as_ptr(), chk2_txt.as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32, 26, 166, 430, 24, hwnd, CTRL_LAUNCH as _, hinst, null());
        SendMessageW(chk2, WM_SETFONT, body_font as WPARAM, 1);
        SendMessageW(chk2, BM_SETCHECK, BST_CHECKED as WPARAM, 0);

        let inst_txt = wide("Install");
        let inst_btn = CreateWindowExW(0, btn_cls.as_ptr(), inst_txt.as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON as u32, 276, 206, 94, 30, hwnd, CTRL_INSTALL as _, hinst, null());
        SendMessageW(inst_btn, WM_SETFONT, body_font as WPARAM, 1);

        let cancel_txt = wide("Cancel");
        let cancel_btn = CreateWindowExW(0, btn_cls.as_ptr(), cancel_txt.as_ptr(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32, 378, 206, 94, 30, hwnd, CTRL_CANCEL as _, hinst, null());
        SendMessageW(cancel_btn, WM_SETFONT, body_font as WPARAM, 1);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn setup_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as isize;
            if id == CTRL_CANCEL {
                DestroyWindow(hwnd);
            } else if id == CTRL_INSTALL {
                let btn = GetDlgItem(hwnd, CTRL_INSTALL as i32);
                EnableWindow(btn, 0);
                let startup = SendMessageW(GetDlgItem(hwnd, CTRL_STARTUP as i32), BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
                let launch = SendMessageW(GetDlgItem(hwnd, CTRL_LAUNCH as i32), BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
                match install(startup, launch) {
                    Ok(()) => {
                        msg_box(hwnd, "True Mouse Scroll was installed successfully.", PRODUCT_NAME, MB_OK | MB_ICONINFORMATION);
                        DestroyWindow(hwnd);
                    }
                    Err(err) => {
                        msg_box(hwnd, &err, "True Mouse Scroll installation failed", MB_OK | MB_ICONERROR);
                        EnableWindow(btn, 1);
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            let tf = TITLE_FONT.swap(0, Ordering::Relaxed) as HFONT;
            if !tf.is_null() {
                DeleteObject(tf);
            }
            let bf = BODY_FONT.swap(0, Ordering::Relaxed) as HFONT;
            if !bf.is_null() {
                DeleteObject(bf);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
}

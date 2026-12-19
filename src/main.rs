#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
mod filter;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod tester;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub(crate) use windows::{settings_path, wide};

fn main() {
    #[cfg(target_os = "windows")]
    windows::run();

    #[cfg(target_os = "linux")]
    linux::run();

    #[cfg(target_os = "macos")]
    macos::run();

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        eprintln!("True Mouse Scroll is currently supported on Windows, Linux, and macOS.");
        std::process::exit(1);
    }
}

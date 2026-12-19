#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "macos")]
pub mod macos;

pub fn run() {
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

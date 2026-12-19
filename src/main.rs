#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod filter;
mod platform;
#[cfg(target_os = "windows")]
mod tester;

#[cfg(target_os = "windows")]
pub(crate) use platform::windows::{settings_path, wide};

fn main() {
    platform::run();
}

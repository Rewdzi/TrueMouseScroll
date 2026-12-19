#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
mod filter;
mod platform;
#[cfg(target_os = "windows")]
mod tester;

#[cfg(target_os = "windows")]
pub(crate) use platform::windows::{settings_path, wide};

fn main() {
    platform::run();
}

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod native;

#[cfg(windows)]
fn main() {
    native::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The RyftCode G0 spike requires Windows x64.");
    std::process::exit(1);
}

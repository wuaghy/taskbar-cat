#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
use taskbar_cat::windows;

fn main() {
    #[cfg(windows)]
    if let Err(error) = windows::run() {
        eprintln!("Taskbar Cat: {error}");
        windows::show_error(&error);
        std::process::exit(1);
    }

    #[cfg(not(windows))]
    {
        eprintln!("Taskbar Cat requires Windows 11 with a bottom taskbar.");
        std::process::exit(1);
    }
}

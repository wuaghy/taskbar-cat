//! A bottom-edge fixture for observation without changing Windows taskbar settings.

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use taskbar_cat::{Session, Taskbar};
    use windows_sys::Win32::{Foundation::POINT, Graphics::Gdi::*, UI::HiDpi::*};
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY),
            &mut info,
        ) == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        let session = Session::with_seed(
            Taskbar {
                left: info.rcWork.left,
                right: info.rcWork.right,
                top: info.rcWork.bottom - 100,
            },
            1,
        )
        .map_err(std::io::Error::other)?;
        println!(
            "Demo fixture only: edge 100 physical pixels above the bottom work area. Quit via tray. Startup controls are unavailable in the fixture."
        );
        taskbar_cat::windows::run_session(session)
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The desktop demo requires Windows.");
}

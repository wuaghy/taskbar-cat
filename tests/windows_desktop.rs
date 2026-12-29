#![cfg(windows)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::{
    thread,
    time::{Duration, Instant},
};
use taskbar_cat::{Session, Taskbar};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

struct TestWindow(HWND);
static BACKGROUND_CLICKS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn background_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_LBUTTONUP {
        BACKGROUND_CLICKS.fetch_add(1, Ordering::SeqCst);
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

struct CursorRestore(POINT);
struct HeldMouse;
impl Drop for HeldMouse {
    fn drop(&mut self) {
        unsafe {
            let input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dwFlags: MOUSEEVENTF_LEFTUP,
                        ..std::mem::zeroed()
                    },
                },
            };
            SendInput(1, &input, size_of::<INPUT>() as i32);
        }
    }
}
impl Drop for CursorRestore {
    fn drop(&mut self) {
        unsafe {
            SetCursorPos(self.0.x, self.0.y);
        }
    }
}

fn click_background(point: POINT, background: HWND) {
    unsafe {
        assert_eq!(
            WindowFromPoint(point),
            background,
            "only click our own test window"
        );
        let mut saved = POINT::default();
        assert_ne!(GetCursorPos(&mut saved), 0);
        let _restore = CursorRestore(saved);
        let before = BACKGROUND_CLICKS.load(Ordering::SeqCst);
        assert_ne!(SetCursorPos(point.x, point.y), 0);
        send_click();
        wait_for("click did not pass through to our background", || {
            BACKGROUND_CLICKS.load(Ordering::SeqCst) == before + 1
        });
    }
}

fn send_click() {
    send_mouse(&[MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]);
}

fn send_mouse(flags: &[u32]) {
    unsafe {
        let inputs: Vec<_> = flags
            .iter()
            .map(|flags| INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dwFlags: *flags,
                        ..std::mem::zeroed()
                    },
                },
            })
            .collect();
        assert_eq!(
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<INPUT>() as i32
            ),
            inputs.len() as u32
        );
    }
}
impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

struct RunningCat {
    hwnd: HWND,
    thread: Option<thread::JoinHandle<std::io::Result<()>>>,
}

struct ChildProcess(std::process::Child);
impl Drop for ChildProcess {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
impl Drop for RunningCat {
    fn drop(&mut self) {
        unsafe {
            let owner = FindWindowW(
                windows_sys::w!("STATIC"),
                windows_sys::w!("Taskbar Cat Menu"),
            );
            if !owner.is_null() {
                PostMessageW(owner, WM_CANCELMODE, 0, 0);
            }
            PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
        }
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap().unwrap();
        }
    }
}

fn choose_tray_menu_item(hwnd: HWND, item: usize) {
    unsafe {
        PostMessageW(hwnd, WM_APP + 1, 0, WM_CONTEXTMENU as isize | (1 << 16));
        let mut owner = std::ptr::null_mut();
        wait_for("tray menu did not open", || {
            owner = FindWindowW(
                windows_sys::w!("STATIC"),
                windows_sys::w!("Taskbar Cat Menu"),
            );
            let mut gui = GUITHREADINFO {
                cbSize: size_of::<GUITHREADINFO>() as u32,
                ..std::mem::zeroed()
            };
            let tid = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
            !owner.is_null()
                && GetGUIThreadInfo(tid, &mut gui) != 0
                && gui.flags & GUI_POPUPMENUMODE != 0
        });
        assert_eq!(
            GetForegroundWindow(),
            owner,
            "menu must own focus before interacting"
        );
        let popup = FindWindowW(windows_sys::w!("#32768"), std::ptr::null());
        assert!(!popup.is_null());
        let menu = SendMessageW(popup, MN_GETHMENU, 0, 0) as HMENU;
        assert_eq!(
            GetMenuItemCount(menu),
            3,
            "fixture must not expose real startup registration"
        );
        let mut rect = RECT::default();
        assert_ne!(
            GetMenuItemRect(std::ptr::null_mut(), menu, item as u32, &mut rect),
            0
        );
        let mut saved = POINT::default();
        assert_ne!(GetCursorPos(&mut saved), 0);
        let _restore = CursorRestore(saved);
        let point = POINT {
            x: (rect.left + rect.right) / 2,
            y: (rect.top + rect.bottom) / 2,
        };
        assert_eq!(WindowFromPoint(point), popup, "only click the open menu");
        assert_ne!(SetCursorPos(point.x, point.y), 0);
        send_click();
        wait_for("menu did not close", || IsWindow(owner) == 0);
    }
}

fn wait_for(description: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !condition() {
        assert!(Instant::now() < deadline, "{description}");
        unsafe {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_hidden_session_is_rejected_without_starting_a_desktop_host() {
    let mut session = Session::new(Taskbar {
        left: 0,
        top: 1040,
        right: 1920,
    })
    .unwrap();
    session.apply(taskbar_cat::Command::Hide);
    assert!(taskbar_cat::windows::run_session(session).is_err());
}

#[test]
#[ignore = "launches the real application and tray; run alone in an interactive Windows session"]
fn production_process_waits_for_supported_layout_and_rejects_a_second_launch() {
    unsafe {
        assert!(
            FindWindowW(windows_sys::w!("TaskbarCat.Window"), std::ptr::null()).is_null(),
            "close development cats before testing"
        );
        let executable = env!("CARGO_BIN_EXE_taskbar-cat");
        let mut first = ChildProcess(std::process::Command::new(executable).spawn().unwrap());
        let mut hwnd = std::ptr::null_mut();
        let mut icon_rect = RECT::default();
        wait_for("production host or tray did not appear", || {
            assert!(
                first.0.try_wait().unwrap().is_none(),
                "production host exited unexpectedly"
            );
            hwnd = FindWindowW(windows_sys::w!("TaskbarCat.Window"), std::ptr::null());
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let identity = NOTIFYICONIDENTIFIER {
                cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                hWnd: hwnd,
                uID: 1,
                ..std::mem::zeroed()
            };
            pid == first.0.id() && Shell_NotifyIconGetRect(&identity, &mut icon_rect) == 0
        });
        let mut second = ChildProcess(std::process::Command::new(executable).spawn().unwrap());
        wait_for("second launch did not exit", || {
            second.0.try_wait().unwrap().is_some()
        });
        assert!(second.0.wait().unwrap().success());
        assert!(first.0.try_wait().unwrap().is_none());
        let mut bar = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            ..std::mem::zeroed()
        };
        let found = SHAppBarMessage(ABM_GETTASKBARPOS, &mut bar) != 0;
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        assert_ne!(
            GetMonitorInfoW(
                MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY),
                &mut monitor
            ),
            0
        );
        let bottom = found
            && bar.rc.left == monitor.rcMonitor.left
            && bar.rc.right == monitor.rcMonitor.right
            && bar.rc.bottom == monitor.rcMonitor.bottom
            && bar.rc.top < bar.rc.bottom;
        if !bottom {
            wait_for(
                "unsupported layout should suspend only the cat, not exit the host",
                || IsWindowVisible(hwnd) == 0,
            );
        }
        println!(
            "Production singleton: second launch exited; real bottom taskbar detected: {bottom}. No startup setting changed."
        );
        SendMessageW(hwnd, WM_CLOSE, 0, 0);
        wait_for("production Quit did not end the process", || {
            first.0.try_wait().unwrap().is_some()
        });
        assert!(first.0.wait().unwrap().success());
    }
}

#[test]
#[ignore = "opens real desktop windows and a tray icon; run explicitly in an interactive Windows session"]
fn desktop_session_is_transparent_does_not_activate_and_obeys_tray_commands() {
    unsafe {
        assert_ne!(
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2),
            0
        );
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        assert_ne!(GetMonitorInfoW(monitor, &mut info), 0);
        // Fixture geometry exercises the real host without changing the user's taskbar layout.
        let edge = info.rcMonitor.bottom - 120;
        let session = Session::controlled(Taskbar {
            left: info.rcMonitor.left,
            top: edge,
            right: info.rcMonitor.right,
        })
        .unwrap();
        let view = session.view().unwrap();
        let (x, y, width, height) = (view.x, view.y, view.width, view.height);
        let feet = view
            .pixels
            .chunks(width as usize)
            .rposition(|row| row.iter().any(|pixel| pixel >> 24 != 0))
            .unwrap() as i32
            + 1;
        let opaque = view
            .pixels
            .iter()
            .position(|pixel| pixel >> 24 != 0)
            .unwrap();
        let visible_point = POINT {
            x: x + opaque as i32 % width,
            y: y + opaque as i32 / width,
        };
        let class = WNDCLASSW {
            lpfnWndProc: Some(background_proc),
            hInstance: GetModuleHandleW(std::ptr::null()),
            lpszClassName: windows_sys::w!("TaskbarCat.TestBackground"),
            hbrBackground: GetStockObject(WHITE_BRUSH) as HBRUSH,
            ..std::mem::zeroed()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let underneath = TestWindow(CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.lpszClassName,
            windows_sys::w!("Taskbar Cat test background"),
            WS_POPUP,
            x,
            y,
            width,
            height,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            class.hInstance,
            std::ptr::null(),
        ));
        assert!(!underneath.0.is_null());
        ShowWindow(underneath.0, SW_SHOWNOACTIVATE);
        let foreground = GetForegroundWindow();
        let ui_thread = thread::spawn(move || taskbar_cat::windows::run_session(session));
        let mut hwnd = std::ptr::null_mut();
        wait_for("cat did not appear", || {
            hwnd = FindWindowW(windows_sys::w!("TaskbarCat.Window"), std::ptr::null());
            !hwnd.is_null() && IsWindowVisible(hwnd) != 0
        });
        let mut cat = RunningCat {
            hwnd,
            thread: Some(ui_thread),
        };
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        assert_eq!(
            pid,
            std::process::id(),
            "close an existing development cat before testing"
        );
        assert_eq!(
            GetForegroundWindow(),
            foreground,
            "startup stole keyboard focus"
        );
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        assert_ne!(style & WS_EX_LAYERED, 0);
        assert_ne!(style & WS_EX_TOOLWINDOW, 0);
        assert_ne!(style & WS_EX_NOACTIVATE, 0);
        assert_ne!(style & WS_EX_TOPMOST, 0);
        assert_eq!(style & WS_EX_APPWINDOW, 0);
        let mut rect = RECT::default();
        assert_ne!(GetWindowRect(hwnd, &mut rect), 0);
        assert_eq!(
            rect.top + feet,
            edge,
            "visible feet must touch the fixture edge"
        );
        assert_eq!(
            SendMessageW(hwnd, WM_MOUSEACTIVATE, 0, 0),
            MA_NOACTIVATE as isize
        );
        assert_eq!(
            WindowFromPoint(visible_point),
            hwnd,
            "cat body should receive mouse input"
        );
        assert_eq!(
            WindowFromPoint(POINT { x, y }),
            underneath.0,
            "transparent corner must pass through"
        );

        let mut saved = POINT::default();
        assert_ne!(GetCursorPos(&mut saved), 0);
        {
            let _restore = CursorRestore(saved);
            assert_ne!(SetCursorPos(visible_point.x, visible_point.y), 0);
            send_mouse(&[MOUSEEVENTF_LEFTDOWN]);
            let held = HeldMouse;
            wait_for("cat did not capture the drag", || {
                let mut gui = GUITHREADINFO {
                    cbSize: size_of::<GUITHREADINFO>() as u32,
                    ..std::mem::zeroed()
                };
                GetGUIThreadInfo(
                    GetWindowThreadProcessId(hwnd, std::ptr::null_mut()),
                    &mut gui,
                ) != 0
                    && gui.hwndCapture == hwnd
            });
            assert_ne!(SetCursorPos(visible_point.x + 80, visible_point.y - 240), 0);
            wait_for("cat did not follow the held point", || {
                GetWindowRect(hwnd, &mut rect) != 0 && rect.left == x + 80 && rect.top == y - 240
            });
            assert_ne!(GetForegroundWindow(), hwnd, "drag activated the cat");
            drop(held);
            wait_for("cat did not land under the drop point", || {
                GetWindowRect(hwnd, &mut rect) != 0
                    && rect.left == x + 80
                    && rect.top + feet == edge
            });
            let body = POINT {
                x: rect.left + width / 2,
                y: rect.top + height * 2 / 3,
            };
            assert_eq!(WindowFromPoint(body), hwnd);
            assert_ne!(SetCursorPos(body.x, body.y), 0);
            send_mouse(&[MOUSEEVENTF_LEFTDOWN]);
            let held = HeldMouse;
            wait_for("second grab did not capture", || {
                let mut gui = GUITHREADINFO {
                    cbSize: size_of::<GUITHREADINFO>() as u32,
                    ..std::mem::zeroed()
                };
                GetGUIThreadInfo(
                    GetWindowThreadProcessId(hwnd, std::ptr::null_mut()),
                    &mut gui,
                ) != 0
                    && gui.hwndCapture == hwnd
            });
            assert_ne!(SetCursorPos(body.x, body.y - 180), 0);
            wait_for("second drag did not move", || {
                GetWindowRect(hwnd, &mut rect) != 0 && rect.top == y - 180
            });
            // Exercise the host cancellation path without releasing the physical button first.
            SendMessageW(hwnd, WM_CANCELMODE, 0, 0);
            wait_for("capture loss left the cat held", || {
                GetWindowRect(hwnd, &mut rect) != 0 && rect.top + feet == edge
            });
            drop(held);
            let body = POINT {
                x: rect.left + width / 2,
                y: rect.top + height * 2 / 3,
            };
            assert_ne!(SetCursorPos(body.x, body.y), 0);
            send_mouse(&[MOUSEEVENTF_LEFTDOWN]);
            let held = HeldMouse;
            wait_for("cat was not regrabbable after capture loss", || {
                let mut gui = GUITHREADINFO {
                    cbSize: size_of::<GUITHREADINFO>() as u32,
                    ..std::mem::zeroed()
                };
                GetGUIThreadInfo(
                    GetWindowThreadProcessId(hwnd, std::ptr::null_mut()),
                    &mut gui,
                ) != 0
                    && gui.hwndCapture == hwnd
            });
            drop(held);
        }

        click_background(POINT { x, y }, underneath.0);
        choose_tray_menu_item(hwnd, 0);
        wait_for("Hide did not hide the cat", || IsWindowVisible(hwnd) == 0);
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            ..std::mem::zeroed()
        };
        assert_ne!(Shell_NotifyIconW(NIM_DELETE, &data), 0);
        let identity = NOTIFYICONIDENTIFIER {
            cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: hwnd,
            uID: 1,
            ..std::mem::zeroed()
        };
        let mut icon_rect = RECT::default();
        assert_ne!(
            Shell_NotifyIconGetRect(&identity, &mut icon_rect),
            0,
            "test removed only its own icon"
        );
        let taskbar_created = RegisterWindowMessageW(windows_sys::w!("TaskbarCreated"));
        assert_ne!(taskbar_created, 0);
        SendMessageW(hwnd, taskbar_created, 0, 0);
        wait_for("shell notification did not restore the icon", || {
            Shell_NotifyIconGetRect(&identity, &mut icon_rect) == 0
        });
        SendMessageW(hwnd, WM_DISPLAYCHANGE, 0, 0);
        SendMessageW(hwnd, WM_DPICHANGED, 120 | (120 << 16), 0);
        assert_eq!(
            IsWindowVisible(hwnd),
            0,
            "shell recovery must preserve Hide"
        );
        assert_eq!(
            WindowFromPoint(visible_point),
            underneath.0,
            "hidden cat blocked input"
        );
        click_background(visible_point, underneath.0);
        choose_tray_menu_item(hwnd, 1);
        wait_for("Show did not restore the cat", || {
            IsWindowVisible(hwnd) != 0
        });
        assert_ne!(GetForegroundWindow(), hwnd, "show activated the cat");
        click_background(POINT { x, y }, underneath.0);
        choose_tray_menu_item(hwnd, 2);
        wait_for("Quit did not stop the UI thread", || {
            cat.thread.as_ref().unwrap().is_finished()
        });
        cat.thread.take().unwrap().join().unwrap().unwrap();
        assert_eq!(IsWindow(hwnd), 0);
    }
}

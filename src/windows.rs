use std::{
    io,
    mem::size_of,
    ptr::{null, null_mut},
    time::Instant,
};

use crate::startup::{Instance, Startup};
use crate::{Command, Session, Taskbar, View};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    w,
};

const TRAY_EVENT: u32 = WM_APP + 1;
const APP_COMMAND: u32 = WM_APP + 2;
const CAPTURE_LOST: u32 = WM_APP + 3;
const ENV_CHANGED: u32 = WM_APP + 4;
const SHELL_RESTARTED: u32 = WM_APP + 5;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const HIDE: usize = 1001;
const SHOW: usize = 1002;
const QUIT: usize = 1003;
const STARTUP: usize = 1004;

fn api_error(operation: &str) -> io::Error {
    io::Error::other(format!("{operation}: {}", io::Error::last_os_error()))
}

struct Window(HWND);
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

struct Icon(HICON);
impl Drop for Icon {
    fn drop(&mut self) {
        unsafe {
            DestroyIcon(self.0);
        }
    }
}

struct WindowClass(HINSTANCE);
impl Drop for WindowClass {
    fn drop(&mut self) {
        unsafe {
            UnregisterClassW(w!("TaskbarCat.Window"), self.0);
        }
    }
}

struct Menu(HMENU);
impl Drop for Menu {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.0);
        }
    }
}

struct Tray(NOTIFYICONDATAW);
impl Tray {
    fn new(hwnd: HWND, icon: HICON) -> io::Result<Self> {
        unsafe {
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
                uCallbackMessage: TRAY_EVENT,
                hIcon: icon,
                ..std::mem::zeroed()
            };
            for (slot, letter) in data.szTip.iter_mut().zip("Taskbar Cat".encode_utf16()) {
                *slot = letter;
            }
            if Shell_NotifyIconW(NIM_ADD, &data) == 0 {
                return Err(io::Error::other(
                    "Could not add Taskbar Cat to the notification area.",
                ));
            }
            let mut tray = Self(data);
            tray.0.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            if Shell_NotifyIconW(NIM_SETVERSION, &tray.0) == 0 {
                return Err(io::Error::other(
                    "The notification area does not support this icon version.",
                ));
            }
            Ok(tray)
        }
    }

    fn set_tip(&mut self, tip: &str) -> io::Result<()> {
        self.0.szTip.fill(0);
        for (slot, character) in self.0.szTip.iter_mut().take(127).zip(tip.encode_utf16()) {
            *slot = character;
        }
        self.0.uFlags = NIF_TIP | NIF_SHOWTIP;
        unsafe {
            if Shell_NotifyIconW(NIM_MODIFY, &self.0) == 0 {
                return Err(io::Error::other(
                    "The notification area is not ready; retrying.",
                ));
            }
        }
        Ok(())
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.0);
        }
    }
}

struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    bits: *mut u32,
}

impl Surface {
    fn new(view: &View<'_>) -> io::Result<Self> {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return Err(api_error("CreateCompatibleDC"));
            }
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: view.width,
                    biHeight: -view.height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..std::mem::zeroed()
                },
                ..std::mem::zeroed()
            };
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() {
                let error = api_error("CreateDIBSection");
                DeleteDC(dc);
                return Err(error);
            }
            std::ptr::copy_nonoverlapping(
                view.pixels.as_ptr(),
                bits.cast::<u32>(),
                view.pixels.len(),
            );
            Ok(Self {
                dc,
                bitmap,
                bits: bits.cast(),
            })
        }
    }

    fn icon(&self, view: &View<'_>) -> io::Result<Icon> {
        unsafe {
            let mask_bits =
                vec![0u8; ((view.width as usize).div_ceil(32) * 4) * view.height as usize];
            let mask = CreateBitmap(view.width, view.height, 1, 1, mask_bits.as_ptr().cast());
            if mask.is_null() {
                return Err(api_error("CreateBitmap"));
            }
            let info = ICONINFO {
                fIcon: 1,
                hbmMask: mask,
                hbmColor: self.bitmap,
                ..std::mem::zeroed()
            };
            let icon = CreateIconIndirect(&info);
            let error = if icon.is_null() {
                Some(api_error("CreateIconIndirect"))
            } else {
                None
            };
            DeleteObject(mask);
            if let Some(error) = error {
                return Err(error);
            }
            Ok(Icon(icon))
        }
    }

    fn paint(&self, hwnd: HWND, view: &View<'_>) -> io::Result<()> {
        unsafe {
            GdiFlush();
            std::ptr::copy_nonoverlapping(view.pixels.as_ptr(), self.bits, view.pixels.len());
            let previous = SelectObject(self.dc, self.bitmap);
            if previous.is_null() || previous as isize == -1 {
                return Err(api_error("SelectObject"));
            }
            let position = POINT {
                x: view.x,
                y: view.y,
            };
            let size = SIZE {
                cx: view.width,
                cy: view.height,
            };
            let source = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let painted = UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &position,
                &size,
                self.dc,
                &source,
                0,
                &blend,
                ULW_ALPHA,
            );
            let error = (painted == 0).then(|| api_error("UpdateLayeredWindow"));
            SelectObject(self.dc, previous);
            error.map_or(Ok(()), Err)
        }
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

fn primary_monitor() -> io::Result<MONITORINFO> {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return Err(api_error("GetMonitorInfoW"));
        }
        Ok(info)
    }
}

fn taskbar() -> io::Result<Taskbar> {
    unsafe {
        let mut data = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            ..std::mem::zeroed()
        };
        if SHAppBarMessage(ABM_GETTASKBARPOS, &mut data) == 0 {
            return Err(io::Error::other("Waiting for the Windows taskbar."));
        }
        let info = primary_monitor()?;
        // shortcut: only the primary bottom taskbar, extend only if the supported scope changes.
        // ABM_GETTASKBARPOS guarantees rc, not uEdge.
        if data.rc.left != info.rcMonitor.left
            || data.rc.right != info.rcMonitor.right
            || data.rc.bottom != info.rcMonitor.bottom
            || data.rc.top < info.rcMonitor.top
            || data.rc.top >= data.rc.bottom
        {
            return Err(io::Error::other(
                "This version requires a bottom taskbar on the primary monitor.",
            ));
        }
        if SHAppBarMessage(ABM_GETSTATE, &mut data) as u32 & ABS_AUTOHIDE != 0 {
            return Err(io::Error::other(
                "Turn off automatic taskbar hiding before using this version.",
            ));
        }
        Ok(Taskbar {
            left: data.rc.left,
            top: data.rc.top,
            right: data.rc.right,
        })
    }
}

fn show_menu(hwnd: HWND) -> io::Result<()> {
    unsafe {
        let production = GetWindowLongPtrW(hwnd, GWLP_USERDATA) != 0;
        let mut cursor = POINT::default();
        if GetCursorPos(&mut cursor) == 0 {
            return Err(api_error("GetCursorPos"));
        }
        let menu = Menu(CreatePopupMenu());
        if menu.0.is_null() {
            return Err(api_error("CreatePopupMenu"));
        }
        let startup = if production {
            Startup::current().and_then(|startup| startup.enabled())
        } else {
            Ok(false)
        };
        if let Err(error) = &startup {
            show_error(error);
        }
        for (id, title) in [
            (HIDE, w!("Ẩn mèo")),
            (SHOW, w!("Hiện mèo")),
            (STARTUP, w!("Khởi động cùng Windows")),
            (QUIT, w!("Thoát")),
        ] {
            if id == STARTUP && !production {
                continue;
            }
            let checked = if id == STARTUP {
                match startup {
                    Ok(true) => MF_CHECKED,
                    Ok(false) => 0,
                    Err(_) => MF_GRAYED,
                }
            } else {
                0
            };
            if AppendMenuW(menu.0, MF_STRING | checked, id, title) == 0 {
                return Err(api_error("AppendMenuW"));
            }
        }
        // A visible zero-size owner lets a tray menu dismiss even while the cat is hidden.
        let owner = Window(CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("Taskbar Cat Menu"),
            WS_POPUP,
            cursor.x,
            cursor.y,
            0,
            0,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        ));
        if owner.0.is_null() {
            return Err(api_error("CreateWindowExW(menu)"));
        }
        ShowWindow(owner.0, SW_SHOWNOACTIVATE);
        SetForegroundWindow(owner.0);
        let selected = TrackPopupMenu(
            menu.0,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            cursor.x,
            cursor.y,
            0,
            owner.0,
            null(),
        );
        if selected != 0 && PostMessageW(hwnd, APP_COMMAND, selected as usize, 0) == 0 {
            return Err(api_error("PostMessageW(menu)"));
        }
        PostMessageW(hwnd, WM_NULL, 0, 0);
        Ok(())
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if message >= 0xc000 && message == RegisterWindowMessageW(w!("TaskbarCreated")) {
            PostMessageW(hwnd, SHELL_RESTARTED, 0, 0);
            return 0;
        }
        match message {
            WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => {
                PostMessageW(hwnd, ENV_CHANGED, 0, 0);
                0
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                PostMessageW(hwnd, CAPTURE_LOST, 0, 0);
                0
            }
            TRAY_EVENT
                if matches!(
                    lparam as u32 & 0xffff,
                    WM_CONTEXTMENU | NIN_KEYSELECT | NIN_SELECT
                ) =>
            {
                if let Err(error) = show_menu(hwnd) {
                    show_error(&error);
                }
                0
            }
            WM_COMMAND | WM_CLOSE => {
                let command = if message == WM_CLOSE {
                    QUIT
                } else {
                    wparam & 0xffff
                };
                PostMessageW(hwnd, APP_COMMAND, command, 0);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}

pub fn run() -> io::Result<()> {
    unsafe {
        let Some(_instance) = Instance::acquire()? else {
            return Ok(());
        };
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            return Err(api_error("SetProcessDpiAwarenessContext"));
        }
        let layout = taskbar();
        let bounds = primary_monitor()?.rcMonitor;
        let mut session = Session::new(layout.as_ref().copied().unwrap_or(Taskbar {
            left: bounds.left,
            right: bounds.right,
            top: bounds.bottom,
        }))
        .map_err(io::Error::other)?;
        if layout.is_err() {
            session.set_taskbar(None).map_err(io::Error::other)?;
        }
        run_host(session, true)
    }
}

/// Host a desktop fixture without startup controls or the production singleton.
pub fn run_session(session: Session) -> io::Result<()> {
    run_host(session, false)
}

fn run_host(mut session: Session, production: bool) -> io::Result<()> {
    unsafe {
        if !session.running || !session.visible || (!production && !session.available) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Start the desktop host with a visible, running session.",
            ));
        }
        let view = session.frame();
        let surface = Surface::new(&view)?;
        let icon = surface.icon(&view)?;
        let instance = GetModuleHandleW(null());
        if instance.is_null() {
            return Err(api_error("GetModuleHandleW"));
        }
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: w!("TaskbarCat.Window"),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: icon.0,
            ..std::mem::zeroed()
        };
        if RegisterClassW(&class) == 0 {
            return Err(api_error("RegisterClassW"));
        }
        let _class = WindowClass(instance);
        if RegisterWindowMessageW(w!("TaskbarCreated")) == 0 {
            return Err(api_error("RegisterWindowMessageW"));
        }
        let window = Window(CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            class.lpszClassName,
            w!("Taskbar Cat"),
            WS_POPUP,
            view.x,
            view.y,
            view.width,
            view.height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        ));
        if window.0.is_null() {
            return Err(api_error("CreateWindowExW"));
        }
        SetWindowLongPtrW(window.0, GWLP_USERDATA, production as isize);
        let mut tray = match Tray::new(window.0, icon.0) {
            Ok(tray) => Some(tray),
            Err(error) => {
                eprintln!("Taskbar Cat: {error}; retrying.");
                None
            }
        };
        surface.paint(window.0, &view)?;
        if session.view().is_some() {
            ShowWindow(window.0, SW_SHOWNOACTIVATE);
        }

        let mut message = MSG::default();
        let mut last_tick = Instant::now();
        if session.is_animating() && SetTimer(window.0, 1, 16, None) == 0 {
            return Err(api_error("SetTimer"));
        }
        if SetTimer(window.0, 2, 1000, None) == 0 {
            return Err(api_error("SetTimer(environment)"));
        }
        PostMessageW(window.0, ENV_CHANGED, 0, 0);
        while session.is_running() {
            match GetMessageW(&mut message, null_mut(), 0, 0) {
                -1 => return Err(api_error("GetMessageW")),
                0 => break,
                _ => {}
            }
            if message.hwnd == window.0
                && (matches!(message.message, ENV_CHANGED | SHELL_RESTARTED)
                    || (message.message == WM_TIMER && message.wParam == 2))
            {
                let was_visible = session.view().is_some();
                let mut tip = String::from("Taskbar Cat");
                if production {
                    match taskbar() {
                        Ok(layout) => session
                            .set_taskbar(Some(layout))
                            .map_err(io::Error::other)?,
                        Err(error) => {
                            session.set_taskbar(None).map_err(io::Error::other)?;
                            tip = format!("Taskbar Cat — {error}");
                        }
                    }
                }
                if message.message == SHELL_RESTARTED {
                    tray = None;
                }
                if tray.is_none() {
                    match Tray::new(window.0, icon.0) {
                        Ok(restored) => tray = Some(restored),
                        Err(error) => eprintln!("Taskbar Cat: {error}; retrying."),
                    }
                }
                if let Some(icon) = &mut tray
                    && let Err(error) = icon.set_tip(&tip)
                {
                    eprintln!("Taskbar Cat: {error}");
                    tray = None;
                }
                if let Some(view) = session.view() {
                    surface.paint(window.0, &view)?;
                    if !was_visible {
                        ShowWindow(window.0, SW_SHOWNOACTIVATE);
                        last_tick = Instant::now();
                        if SetTimer(window.0, 1, 16, None) == 0 {
                            return Err(api_error("SetTimer"));
                        }
                    }
                } else {
                    ShowWindow(window.0, SW_HIDE);
                    KillTimer(window.0, 1);
                    if GetCapture() == window.0 {
                        ReleaseCapture();
                    }
                }
            } else if message.hwnd == window.0
                && matches!(
                    message.message,
                    WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP | CAPTURE_LOST | WM_TIMER
                )
            {
                match message.message {
                    WM_LBUTTONDOWN | WM_MOUSEMOVE => {
                        let point = message.pt;
                        if message.message == WM_LBUTTONDOWN {
                            if session.grab(point.x, point.y) {
                                SetCapture(window.0);
                            }
                        } else {
                            session.drag_to(point.x, point.y);
                        }
                    }
                    WM_LBUTTONUP | CAPTURE_LOST => {
                        if message.message == WM_LBUTTONUP {
                            session.drag_to(message.pt.x, message.pt.y);
                        }
                        session.release();
                        if GetCapture() == window.0 {
                            ReleaseCapture();
                        }
                        last_tick = Instant::now();
                        if session.is_animating() && SetTimer(window.0, 1, 16, None) == 0 {
                            return Err(api_error("SetTimer"));
                        }
                    }
                    WM_TIMER => {
                        let now = Instant::now();
                        session.tick(now.duration_since(last_tick).as_secs_f64());
                        last_tick = now;
                        if !session.is_animating() {
                            KillTimer(window.0, 1);
                        }
                    }
                    _ => unreachable!(),
                }
                if let Some(view) = session.view() {
                    surface.paint(window.0, &view)?;
                }
            } else if message.message == APP_COMMAND {
                match message.wParam {
                    HIDE => {
                        session.apply(Command::Hide);
                        KillTimer(window.0, 1);
                        if GetCapture() == window.0 {
                            ReleaseCapture();
                        }
                        ShowWindow(window.0, SW_HIDE);
                    }
                    SHOW => {
                        session.apply(Command::Show);
                        if let Some(view) = session.view() {
                            surface.paint(window.0, &view)?;
                        }
                        if session.view().is_some() {
                            ShowWindow(window.0, SW_SHOWNOACTIVATE);
                        }
                        last_tick = Instant::now();
                        if session.is_animating() && SetTimer(window.0, 1, 16, None) == 0 {
                            return Err(api_error("SetTimer"));
                        }
                    }
                    QUIT => session.apply(Command::Quit),
                    STARTUP if production => {
                        let result = (|| {
                            let startup = Startup::current()?;
                            startup.set_enabled(!startup.enabled()?)
                        })();
                        if let Err(error) = result {
                            show_error(&error);
                        }
                    }
                    _ => {}
                }
            } else {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        Ok(())
    }
}

pub fn show_error(error: &io::Error) {
    let text: Vec<u16> = format!("Taskbar Cat could not complete the operation.\n\n{error}")
        .encode_utf16()
        .chain([0])
        .collect();
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            w!("Taskbar Cat"),
            MB_OK | MB_ICONERROR,
        );
    }
}

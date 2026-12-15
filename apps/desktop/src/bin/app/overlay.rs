//! A small notice at the bottom right of the screen the game is on, shown for
//! a few seconds after a screenshot, so the window doesn't have to be open.
//!
//! A bare Win32 popup: always on top, never activated (a fullscreen game that
//! loses focus minimizes), clicks pass through, no taskbar button. Windows
//! can't draw it over a game in exclusive fullscreen, only borderless/windowed.

/// The colour of the notice's edge.
#[derive(Debug, Clone, Copy)]
pub enum Tone {
    Good,
    Bad,
    Warn,
}

/// Shows `text` under a small `header` for a few seconds, replacing a notice
/// that is still up.
pub fn show(header: &str, text: &str, tone: Tone) {
    imp::show(header, text, tone);
}

#[cfg(windows)]
mod imp {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicPtr, Ordering};

    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const SHOW_MS: u32 = 3500;
    const CLASS: &str = "RLTrackerOverlay";

    /// The notice on screen, closed when a new one comes.
    static CURRENT: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

    use super::Tone;

    struct Notice {
        header: Vec<u16>,
        text: Vec<u16>,
        accent: COLORREF,
        scale: f32,
    }

    thread_local! {
        static NOTICE: RefCell<Option<Notice>> = const { RefCell::new(None) };
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        r as u32 | (g as u32) << 8 | (b as u32) << 16
    }

    pub fn show(header: &str, text: &str, tone: Tone) {
        let (header, text) = (header.to_uppercase(), text.to_string());
        let _ = std::thread::Builder::new().name("overlay".into()).spawn(move || unsafe { run(&header, &text, tone) });
    }

    unsafe fn font(height: i32, weight: i32) -> HFONT {
        let face = wide("Segoe UI");
        unsafe {
            CreateFontW(-height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, face.as_ptr())
        }
    }

    unsafe fn run(header: &str, text: &str, tone: Tone) {
        unsafe {
            let old = CURRENT.swap(std::ptr::null_mut(), Ordering::SeqCst);
            if !old.is_null() {
                PostMessageW(old, WM_CLOSE, 0, 0);
            }

            // The screen the game (the foreground window when the key was pressed) is on.
            let monitor = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return;
            }
            let area = info.rcMonitor;
            let scale = ((area.bottom - area.top) as f32 / 1080.0).max(1.0);
            let px = |v: f32| (v * scale).round() as i32;

            let text_w = wide(text);
            // Width from the text.
            let screen = GetDC(std::ptr::null_mut());
            let f = font(px(17.0), 600);
            let prev = SelectObject(screen, f as _);
            let mut measure = RECT { left: 0, top: 0, right: px(600.0), bottom: 0 };
            DrawTextW(screen, text_w.as_ptr(), -1, &mut measure, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(screen, prev);
            DeleteObject(f as _);
            ReleaseDC(std::ptr::null_mut(), screen);

            let width = (measure.right + px(40.0)).max(px(220.0)).min(px(640.0));
            let height = px(66.0);
            let margin = px(28.0);
            let (x, y) = (area.right - width - margin, area.bottom - height - margin * 3);

            let class = wide(CLASS);
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class.as_ptr(),
            };
            RegisterClassW(&wc); // fails harmlessly once registered

            NOTICE.with(|n| {
                *n.borrow_mut() = Some(Notice {
                    header: wide(header),
                    text: text_w,
                    accent: match tone {
                        Tone::Good => rgb(0x0a, 0xac, 0x23),
                        Tone::Bad => rgb(0xdc, 0x3c, 0x3d),
                        Tone::Warn => rgb(0xf0, 0xa0, 0x20),
                    },
                    scale,
                })
            });
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                x,
                y,
                width,
                height,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return;
            }
            SetLayeredWindowAttributes(hwnd, 0, 240, LWA_ALPHA);
            SetWindowRgn(hwnd, CreateRoundRectRgn(0, 0, width + 1, height + 1, px(14.0), px(14.0)), 0);
            CURRENT.store(hwnd, Ordering::SeqCst);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetTimer(hwnd, 1, SHOW_MS, None);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                DispatchMessageW(&msg);
            }
            let _ = CURRENT.compare_exchange(hwnd, std::ptr::null_mut(), Ordering::SeqCst, Ordering::SeqCst);
        }
    }

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                WM_PAINT => {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let dc = BeginPaint(hwnd, &mut ps);
                    NOTICE.with(|n| {
                        if let Some(n) = n.borrow().as_ref() {
                            paint(hwnd, dc, n);
                        }
                    });
                    EndPaint(hwnd, &ps);
                    0
                }
                WM_TIMER | WM_CLOSE => {
                    DestroyWindow(hwnd);
                    0
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    unsafe fn paint(hwnd: HWND, dc: HDC, n: &Notice) {
        unsafe {
            let px = |v: f32| (v * n.scale).round() as i32;
            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);

            let bg = CreateSolidBrush(rgb(0x1b, 0x1b, 0x1f));
            FillRect(dc, &rect, bg);
            DeleteObject(bg as _);
            let accent = CreateSolidBrush(n.accent);
            let bar = RECT { left: 0, top: 0, right: px(5.0), bottom: rect.bottom };
            FillRect(dc, &bar, accent);
            DeleteObject(accent as _);

            SetBkMode(dc, TRANSPARENT as i32);
            let small = font(px(12.0), 600);
            let big = font(px(17.0), 600);
            let prev = SelectObject(dc, small as _);
            SetTextColor(dc, rgb(0x8c, 0x8c, 0x96));
            let mut r = RECT { left: px(20.0), top: px(11.0), right: rect.right - px(12.0), bottom: px(28.0) };
            DrawTextW(dc, n.header.as_ptr(), -1, &mut r, DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);

            SelectObject(dc, big as _);
            SetTextColor(dc, rgb(0xf2, 0xf2, 0xf5));
            let mut r = RECT { left: px(20.0), top: px(29.0), right: rect.right - px(12.0), bottom: rect.bottom - px(8.0) };
            DrawTextW(dc, n.text.as_ptr(), -1, &mut r, DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);

            SelectObject(dc, prev);
            DeleteObject(small as _);
            DeleteObject(big as _);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn show(_header: &str, _text: &str, _tone: super::Tone) {}
}

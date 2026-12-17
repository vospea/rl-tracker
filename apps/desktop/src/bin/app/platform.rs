//! Windows specifics: one instance at a time, "Start with Windows", and
//! asking for administrator rights to turn on the Stats API.

/// Passed by the "Start with Windows" entry: start hidden in the tray.
pub const BACKGROUND_FLAG: &str = "--background";

/// `--enable-stats-api <ini>`: only turn on the Stats API in that file and exit
/// (0 = done). The app runs itself like this as administrator when the game
/// folder isn't writable.
pub const ENABLE_STATS_API_FLAG: &str = "--enable-stats-api";

/// The window title, also used to find the running instance.
pub const WINDOW_TITLE: &str = "RL Tracker";

#[cfg(windows)]
mod imp {
    use std::io;

    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    use super::{BACKGROUND_FLAG, WINDOW_TITLE};

    /// Whether a point (a window's saved top-left corner, nudged into its title
    /// bar) is on a connected monitor, so a remembered spot isn't off-screen.
    pub fn on_screen(x: f32, y: f32) -> bool {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONULL};
        let pt = POINT { x: x as i32 + 40, y: y as i32 + 10 };
        // SAFETY: plain value in, monitor handle (or null) out.
        !unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONULL) }.is_null()
    }

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_NAME: &str = "RL Tracker";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// True for the first instance; later ones should show it and exit.
    pub fn single_instance() -> bool {
        use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        // One instance per data folder: a test copy with RL_TRACKER_HOME runs beside the real one.
        let mut name = String::from("Local\\RLTrackerApp");
        if let Some(home) = std::env::var_os("RL_TRACKER_HOME") {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            home.hash(&mut h);
            name.push_str(&format!("-{:x}", h.finish()));
        }
        let name = wide(&name);
        // The first instance keeps its handle open for the life of the process on
        // purpose. Others close theirs, so the lock goes away when the first quits
        // (an updated exe waits for that by asking again).
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if handle.is_null() {
                return false;
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                return false;
            }
            true
        }
    }

    /// Brings the running instance's window to the front.
    pub fn show_existing() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };
        let title = wide(WINDOW_TITLE);
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_SHOW);
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        }
    }

    /// Whether this process's own window is showing (not hidden in the tray);
    /// None when it can't be found.
    pub fn own_window_visible() -> Option<bool> {
        use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId, IsWindowVisible};
        let title = wide(WINDOW_TITLE);
        let me = std::process::id();
        // SAFETY: walks top-level windows by title; only reads their process id and visibility.
        unsafe {
            let mut hwnd = std::ptr::null_mut();
            loop {
                hwnd = FindWindowExW(std::ptr::null_mut(), hwnd, std::ptr::null(), title.as_ptr());
                if hwnd.is_null() {
                    return None;
                }
                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid == me {
                    return Some(IsWindowVisible(hwnd) != 0);
                }
            }
        }
    }

    /// Runs this exe again as administrator (Windows asks the user) with
    /// `--enable-stats-api <ini>`, and waits for it. Returns its exit code.
    pub fn enable_stats_api_elevated(ini: &std::path::Path) -> io::Result<u32> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
        use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

        let exe = wide(&std::env::current_exe()?.to_string_lossy());
        let params = wide(&format!("{} \"{}\"", super::ENABLE_STATS_API_FLAG, ini.display()));
        let verb = wide("runas");
        unsafe {
            let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
            info.fMask = SEE_MASK_NOCLOSEPROCESS;
            info.lpVerb = verb.as_ptr();
            info.lpFile = exe.as_ptr();
            info.lpParameters = params.as_ptr();
            info.nShow = SW_HIDE;
            if ShellExecuteExW(&mut info) == 0 {
                return Err(io::Error::last_os_error());
            }
            if info.hProcess.is_null() {
                return Err(io::Error::other("no process"));
            }
            WaitForSingleObject(info.hProcess, INFINITE);
            let mut code = 1u32;
            GetExitCodeProcess(info.hProcess, &mut code);
            CloseHandle(info.hProcess);
            Ok(code)
        }
    }

    fn exe() -> io::Result<String> {
        Ok(format!("\"{}\"", std::env::current_exe()?.display()))
    }

    /// On only if the Run entry starts this very executable.
    pub fn autostart_enabled() -> bool {
        let value: io::Result<String> =
            RegKey::predef(HKEY_CURRENT_USER).open_subkey(RUN_KEY).and_then(|k| k.get_value(RUN_NAME));
        matches!((value, exe()), (Ok(v), Ok(e)) if v.starts_with(&e))
    }

    pub fn set_autostart(on: bool) -> io::Result<()> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
        if on {
            key.set_value(RUN_NAME, &format!("{} {BACKGROUND_FLAG}", exe()?))
        } else {
            match key.delete_value(RUN_NAME) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                r => r,
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn on_screen(_x: f32, _y: f32) -> bool {
        true
    }
    pub fn single_instance() -> bool {
        true
    }
    pub fn show_existing() {}
    pub fn own_window_visible() -> Option<bool> {
        None
    }
    pub fn autostart_enabled() -> bool {
        false
    }
    pub fn set_autostart(_on: bool) -> std::io::Result<()> {
        Err(std::io::Error::other("only supported on Windows"))
    }
    pub fn enable_stats_api_elevated(_ini: &std::path::Path) -> std::io::Result<u32> {
        Err(std::io::Error::other("only supported on Windows"))
    }
}

pub use imp::*;

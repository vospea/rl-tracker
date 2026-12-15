//! Windows specifics: one instance at a time, and "Start with Windows".

/// Passed by the "Start with Windows" entry: start hidden in the tray.
pub const BACKGROUND_FLAG: &str = "--background";

/// The window title, also used to find the running instance.
pub const WINDOW_TITLE: &str = "RL Tracker";

#[cfg(windows)]
mod imp {
    use std::io;

    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    use super::{BACKGROUND_FLAG, WINDOW_TITLE};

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
    pub fn single_instance() -> bool {
        true
    }
    pub fn show_existing() {}
    pub fn autostart_enabled() -> bool {
        false
    }
    pub fn set_autostart(_on: bool) -> std::io::Result<()> {
        Err(std::io::Error::other("only supported on Windows"))
    }
}

pub use imp::*;

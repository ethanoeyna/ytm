//! One copy at a time: a second start wakes the first (brings its window back) and exits.

use std::sync::OnceLock;

use tauri::AppHandle;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::{
    DefSubclassProc, RemoveWindowSubclass, SetCurrentProcessExplicitAppUserModelID, SetWindowSubclass,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, HWND_BROADCAST, PostMessageW, RegisterWindowMessageW, WM_NCDESTROY,
};
use windows::core::w;

use crate::show_window;

/// True if this is the only copy. The mutex lives until the process ends.
pub fn claim() -> bool {
    unsafe { CreateMutexW(None, true, w!("Local\\dev.lucyna.ytm")).is_ok() && GetLastError() != ERROR_ALREADY_EXISTS }
}

/// The app's Windows identity (the installer's shortcut carries the same): taskbar grouping, and the name the
/// media overlay shows instead of the engine's.
pub fn identify() {
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(w!("dev.lucyna.ytm"));
    }
}

pub fn wake_other() {
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        let _ = PostMessageW(Some(HWND_BROADCAST), wake_message(), WPARAM(0), LPARAM(0));
    }
}

pub fn listen(hwnd: HWND, app: AppHandle) {
    unsafe {
        let _ = SetWindowSubclass(hwnd, Some(proc), 2, Box::into_raw(Box::new(app)) as usize);
    }
}

fn wake_message() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("dev.lucyna.ytm.wake")) })
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, data: usize) -> LRESULT {
    let app = data as *mut AppHandle;
    if msg == wake_message() {
        show_window(unsafe { &*app });
        return LRESULT(0);
    }
    if msg == WM_NCDESTROY {
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(proc), 2);
            drop(Box::from_raw(app));
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wp, lp) }
}

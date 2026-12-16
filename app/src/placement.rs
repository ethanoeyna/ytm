//! Remembers the window's size, position and maximized state with Windows' own placement calls, which also
//! bring a window back on screen if its monitor is gone.

use std::path::Path;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowPlacement, SW_MAXIMIZE, SW_SHOWNORMAL, SetWindowPlacement, WINDOWPLACEMENT,
};

pub fn save(hwnd: HWND, file: &Path) {
    let mut p = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    if unsafe { GetWindowPlacement(hwnd, &mut p) }.is_err() {
        return;
    }
    let r = p.rcNormalPosition;
    let maximized = p.showCmd == SW_MAXIMIZE.0 as u32;
    let _ = std::fs::create_dir_all(file.parent().unwrap_or(file));
    let _ = std::fs::write(
        file,
        format!("{} {} {} {} {}", r.left, r.top, r.right, r.bottom, maximized as u8),
    );
}

/// Puts the window where it was last, if anything is saved.
pub fn restore(hwnd: HWND, file: &Path) {
    let Ok(text) = std::fs::read_to_string(file) else {
        return;
    };
    let values: Vec<i32> = text.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    let [left, top, right, bottom, maximized] = values[..] else {
        return;
    };
    let p = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        showCmd: if maximized == 1 {
            SW_MAXIMIZE.0 as u32
        } else {
            SW_SHOWNORMAL.0 as u32
        },
        rcNormalPosition: RECT {
            left,
            top,
            right,
            bottom,
        },
        ..Default::default()
    };
    let _ = unsafe { SetWindowPlacement(hwnd, &p) };
}

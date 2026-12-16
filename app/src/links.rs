//! YouTube Music and Google sign-in stay in the app; every other link opens in the default browser.

use tauri::Url;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

const IN_APP: &[&str] = &[
    "music.youtube.com",
    "www.youtube.com",
    "accounts.youtube.com",
    "consent.youtube.com",
    "accounts.google.com",
    "consent.google.com",
    "gds.google.com",
];

pub fn in_app(url: &Url) -> bool {
    match url.scheme() {
        "https" => url.host_str().is_some_and(|host| IN_APP.contains(&host)),
        "about" | "data" | "blob" => true,
        _ => false,
    }
}

pub fn open_in_browser(url: &Url) {
    if matches!(url.scheme(), "https" | "http" | "mailto") {
        unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                &HSTRING::from(url.as_str()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
    }
}

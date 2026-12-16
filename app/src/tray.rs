//! The tray icon: a click brings the window back; its menu plays, skips, shows or quits.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::media::{self, Media};
use crate::{save_placement, show_window};

/// Returns the Play/Pause item, whose text follows the music.
pub fn create(app: &AppHandle) -> tauri::Result<MenuItem<Wry>> {
    let play = MenuItem::with_id(app, "play", "Play", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &play,
            &MenuItem::with_id(app, "next", "Next", true, None::<&str>)?,
            &MenuItem::with_id(app, "previous", "Previous", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "show", "Show", true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip(&app.package_info().name)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "play" => {
                if let Some(media) = app.try_state::<Media>() {
                    media.toggle(app);
                }
            }
            "next" => media::act(app, "nexttrack"),
            "previous" => media::act(app, "previoustrack"),
            "show" => show_window(app),
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(play)
}

fn quit(app: &AppHandle) {
    if let Some(window) = app.get_window("main")
        && window.is_visible().unwrap_or(false)
    {
        save_placement(&window);
    }
    app.exit(0);
}

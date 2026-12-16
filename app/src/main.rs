#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bar;
mod instance;
mod links;
mod media;
mod placement;
mod tray;
mod update;

use tauri::webview::NewWindowResponse;
use tauri::window::{Color, WindowBuilder};
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, Rect, Theme, Webview, WebviewBuilder, WebviewUrl, Window,
    WindowEvent,
};

const HOME: &str = "https://music.youtube.com";
const PLACEMENT_FILE: &str = "window.txt";
const BACKGROUND: Color = Color(3, 3, 3, 255);
// Tauri's defaults; the engine's own media controls off (the app has its own, under its name, see media.rs); overlay
// scrollbars, thin and drawn over the page instead of taking a column from it; Google's ad trackers never resolve.
const ENGINE_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,HardwareMediaKeyHandling \
    --enable-features=OverlayScrollbar \
    --host-resolver-rules=\"MAP www.googletagmanager.com ~NOTFOUND, MAP *.doubleclick.net ~NOTFOUND\"";

/// Whether YouTube Music's header is solid. While it isn't, the page's colours show under it and the bar draws a
/// line of its own; once solid, the header draws that line itself.
#[tauri::command]
fn header(window: Window, solid: bool) {
    if let Ok(hwnd) = window.hwnd() {
        bar::set_line(hwnd, !solid);
    }
}

/// What is playing, from the page (None when nothing is loaded).
#[tauri::command]
fn media(app: AppHandle, song: Option<media::Song>) {
    if let Some(media) = app.try_state::<media::Media>() {
        let _ = media.update(&app, song);
    }
}

fn main() {
    if !instance::claim() {
        instance::wake_other();
        return;
    }
    instance::identify();
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![header, media])
        .setup(|app| {
            let name = app.package_info().name.clone();
            let window = WindowBuilder::new(app, "main")
                .title(&name)
                .inner_size(1280.0, 800.0)
                .min_inner_size(480.0, 360.0)
                .decorations(false)
                .theme(Some(Theme::Dark))
                .background_color(BACKGROUND)
                .visible(false)
                .build()?;
            let hwnd = window.hwnd()?;
            bar::attach(hwnd, &name);
            instance::listen(hwnd, app.handle().clone());
            let play_item = tray::create(app.handle())?;
            if let Ok(media) = media::Media::new(hwnd, app.handle().clone(), play_item) {
                app.manage(media);
            }
            placement::restore(hwnd, &app.path().app_local_data_dir()?.join(PLACEMENT_FILE));
            window.show()?;

            let handle = app.handle().clone();
            let page = window.add_child(
                WebviewBuilder::new("page", WebviewUrl::External(HOME.parse()?))
                    .initialization_script(include_str!("page.js"))
                    .additional_browser_args(ENGINE_ARGS)
                    .background_color(BACKGROUND)
                    .on_navigation(|url| {
                        let stay = links::in_app(url);
                        if !stay {
                            links::open_in_browser(url);
                        }
                        stay
                    })
                    .on_new_window(move |url, _| {
                        match handle.get_webview("page") {
                            Some(page) if links::in_app(&url) => drop(page.navigate(url)),
                            _ => links::open_in_browser(&url),
                        }
                        NewWindowResponse::Deny
                    }),
                PhysicalPosition::new(0, 0),
                window.inner_size()?,
            )?;
            layout(&window, &page);

            let win = window.clone();
            window.on_window_event(move |event| match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    layout(&win, &page);
                    set_shown(&page, !win.is_minimized().unwrap_or(false));
                }
                // Closing hides to the tray and the music keeps playing; Quit is in the tray menu.
                WindowEvent::CloseRequested { api, .. } => {
                    save_placement(&win);
                    api.prevent_close();
                    let _ = win.hide();
                    set_shown(&page, false);
                }
                _ => {}
            });
            tauri::async_runtime::spawn(update::check(app.handle().clone()));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start");
}

/// The page fills the window below the bar, in physical pixels read fresh each time: the window can move
/// between screens with different scaling.
fn layout(window: &Window, page: &Webview) {
    let (Ok(size), Ok(scale)) = (window.inner_size(), window.scale_factor()) else {
        return;
    };
    let top = (bar::HEIGHT * scale).round() as u32;
    let _ = page.set_bounds(Rect {
        position: PhysicalPosition::new(0, top).into(),
        size: PhysicalSize::new(size.width, size.height.saturating_sub(top)).into(),
    });
}

/// A page the engine knows is out of sight stops drawing frames (the music plays on): measured, the same CPU
/// hidden as shown otherwise.
fn set_shown(page: &Webview, shown: bool) {
    let _ = if shown { page.show() } else { page.hide() };
}

pub fn save_placement(window: &Window) {
    if let (Ok(hwnd), Ok(dir)) = (window.hwnd(), window.path().app_local_data_dir()) {
        placement::save(hwnd, &dir.join(PLACEMENT_FILE));
    }
}

/// Every show goes through Tauri, so its idea of the window's visibility stays true and a later hide works.
pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        if let Some(page) = app.get_webview("page") {
            set_shown(&page, true);
        }
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

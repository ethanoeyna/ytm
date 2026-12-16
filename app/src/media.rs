//! The app's own entry in Windows' media controls (media keys, Win + A), so they show the app's name and icon
//! rather than the engine's. The song comes from the page (`page.js` reads the standard Media Session API that
//! YouTube Music publishes); buttons go back through YouTube Music's own handlers.

use std::sync::Mutex;

use serde::Deserialize;
use tauri::menu::MenuItem;
use tauri::{AppHandle, Manager, Wry};
use windows::Foundation::{TypedEventHandler, Uri};
use windows::Media::{
    MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControls, SystemMediaTransportControlsButton,
    SystemMediaTransportControlsButtonPressedEventArgs as ButtonPressed,
};
use windows::Storage::Streams::RandomAccessStreamReference;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;
use windows::core::{HSTRING, Ref, Result, factory};

#[derive(Deserialize, PartialEq)]
pub struct Song {
    title: String,
    artist: String,
    album: String,
    artwork: String,
    playing: bool,
}

pub struct Media {
    controls: SystemMediaTransportControls,
    play_item: MenuItem<Wry>,
    playing: Mutex<bool>,
}

impl Media {
    pub fn new(hwnd: HWND, app: AppHandle, play_item: MenuItem<Wry>) -> Result<Self> {
        let interop = factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        let controls: SystemMediaTransportControls = unsafe { interop.GetForWindow(hwnd)? };
        controls.SetIsPlayEnabled(true)?;
        controls.SetIsPauseEnabled(true)?;
        controls.SetIsNextEnabled(true)?;
        controls.SetIsPreviousEnabled(true)?;
        controls.ButtonPressed(&TypedEventHandler::new(move |_, args: Ref<ButtonPressed>| {
            let action = match args.ok()?.Button()? {
                SystemMediaTransportControlsButton::Play => "play",
                SystemMediaTransportControlsButton::Pause => "pause",
                SystemMediaTransportControlsButton::Next => "nexttrack",
                SystemMediaTransportControlsButton::Previous => "previoustrack",
                _ => return Ok(()),
            };
            act(&app, action);
            Ok(())
        }))?;
        Ok(Media {
            controls,
            play_item,
            playing: Mutex::new(false),
        })
    }

    pub fn update(&self, app: &AppHandle, song: Option<Song>) -> Result<()> {
        let tooltip = song.as_ref().map(|s| format!("{} - {}", s.title, s.artist));
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_tooltip(Some(tooltip.unwrap_or_else(|| app.package_info().name.clone())));
        }
        let playing = song.as_ref().is_some_and(|s| s.playing);
        *self.playing.lock().unwrap_or_else(|e| e.into_inner()) = playing;
        let _ = self.play_item.set_text(if playing { "Pause" } else { "Play" });

        let Some(song) = song else {
            self.controls.SetIsEnabled(false)?;
            return self.controls.DisplayUpdater()?.ClearAll();
        };
        let display = self.controls.DisplayUpdater()?;
        display.SetType(MediaPlaybackType::Music)?;
        let music = display.MusicProperties()?;
        music.SetTitle(&HSTRING::from(&song.title))?;
        music.SetArtist(&HSTRING::from(&song.artist))?;
        music.SetAlbumTitle(&HSTRING::from(&song.album))?;
        if let Ok(uri) = Uri::CreateUri(&HSTRING::from(&song.artwork)) {
            display.SetThumbnail(&RandomAccessStreamReference::CreateFromUri(&uri)?)?;
        }
        display.Update()?;
        self.controls.SetIsEnabled(true)?;
        self.controls.SetPlaybackStatus(if playing {
            MediaPlaybackStatus::Playing
        } else {
            MediaPlaybackStatus::Paused
        })
    }

    pub fn toggle(&self, app: &AppHandle) {
        let playing = *self.playing.lock().unwrap_or_else(|e| e.into_inner());
        act(app, if playing { "pause" } else { "play" });
    }
}

/// Runs one of YouTube Music's own media actions (play, pause, nexttrack, previoustrack) in the page.
pub fn act(app: &AppHandle, action: &str) {
    if let Some(page) = app.get_webview("page") {
        let _ = page.eval(format!("window.__ytmMedia?.({action:?})"));
    }
}

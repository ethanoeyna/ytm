# YTM

YouTube Music as a desktop app for Windows. It's the real YouTube Music page in its own window, without a browser around
it: no tabs, no extensions, less memory.

Not affiliated with Google or YouTube.

## Install

Download `YTM_<version>_x64-setup.exe` from [Releases](https://github.com/ethanoeyna/ytm/releases/latest) and run it.
It installs for your user only (no admin) and adds YTM to the Start Menu. Windows 10 or 11.

The installer isn't code-signed yet, so Windows may show "Windows protected your PC": choose **More info → Run anyway**.

## What you get

- YouTube Music as it is: same page, same account, nothing restyled.
- Closing the window keeps the music playing in the tray. Quit is in the tray icon's menu.
- Media keys and Windows' media panel show the song and control it.
- The window opens where you left it.
- Google's ad trackers (Tag Manager, DoubleClick) are blocked.
- Updates install themselves.

Uninstall it from Settings → Apps → Installed apps. Your login stays unless you tick "Delete the application data".

## Build it yourself

Built in Rust with [Tauri](https://tauri.app) on Windows' own WebView2. Everything builds in Docker from WSL; nothing
is installed on WSL or Windows. Needs Docker Desktop with WSL integration on. Clone it to `~/projects/ytm`, then add
this line to `~/.bashrc` and open a new terminal:

```
[ -f "$HOME/projects/ytm/ytm.sh" ] && . "$HOME/projects/ytm/ytm.sh"
```

```
ytm run                a dev build with logs and devtools, without installing
ytm install            build the installer, install it and open the app
ytm uninstall          remove it (--data: also your login and cache)
ytm stats              its memory and CPU next to Firefox's
ytm help               everything else
```

The first build makes the toolchain image and downloads the Windows SDK libraries (a few minutes, once). To remove it
all: `ytm remove`, delete the `~/.bashrc` line, delete the folder.

## License

[MIT](LICENSE)

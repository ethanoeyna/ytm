# YTM

YouTube Music as a desktop app for Windows. It's the real YouTube Music, in its own window, without a browser around it:
less memory, no extensions, no other tabs.

Not affiliated with Google or YouTube.

## Use

Install it once from WSL with `ytm install`; after that it is a normal Windows app: Start Menu, taskbar, Windows'
Installed apps list. Closing the window keeps the music playing in the tray; Quit is in the tray icon's menu.

```
ytm install            build the installer and install it (per user, no admin), then open it
ytm uninstall          remove it; your login is kept (--data removes that too)
ytm run                a dev build with logs, without installing
ytm stats              its memory next to Firefox's
ytm help               everything else
```

## Develop

Needs Docker Desktop (WSL integration on) and Windows 10 or 11 with WebView2 (built in). Add this line to `~/.bashrc`, then
open a new terminal:

```
[ -f "$HOME/projects/ytm/ytm.sh" ] && . "$HOME/projects/ytm/ytm.sh"
```

The first `ytm run` builds the toolchain image and downloads the Windows SDK libraries (a few minutes, once). Nothing is
installed on WSL or Windows. To remove it all: `ytm remove`, delete the `~/.bashrc` line, delete the folder.

# YTM: how it works

For developers and Claude. **README.md** is the user guide; update it only for things users notice. **PLAN.md** is the
phases and where we are.

YouTube Music (`music.youtube.com`) in its own Windows window: a Rust + Tauri v2 shell around WebView2 (the Edge engine
built into Windows). The window has no native frame; a title bar drawn natively with GDI (`src/bar.rs`: icon and name
centred, Windows-style buttons that answer hit tests as real caption buttons, so snap layouts work) sits above the page,
which is a child webview filling the rest (Tauri's `unstable` multi-webview API). A second webview for the bar was
tried and dropped: it cost a whole renderer process (~50 MB). The page is YouTube Music's own, unchanged: no restyling, no feature add-ons, no ad blocking (the
user has Premium). The shell adds only what a real app needs: tray, one instance, media keys, remembered window,
installer, updates. Goal: smooth, low latency, as little memory as the page allows.

## Rules

- Total isolation: code and tools live in this folder and its Docker image; nothing is installed on WSL or Windows. The
  exceptions: the `~/.bashrc` line that sources `ytm.sh`; the app's own data (`%LOCALAPPDATA%\dev.lucyna.ytm`: login,
  cache, window state) and, from P4, its install folder and Start Menu entry.
- Never touch `~/ai` or the other projects in `~/projects`: the user uses them daily.
- One phase of PLAN.md at a time. After each: `ytm stats` against Firefox, update PLAN.md, show the user, stop. Ask before
  adding a dependency or changing the plan. Commit only when the user asks.
- Public repo. The release is named **YTM** with its own icon (never YouTube's name or logo as the app's); the user's own
  copy is named **YouTube Music** (`TAURI_CONFIG` override in `ytm.sh`; `--public` drops it). `keys/` (update signing)
  never goes in git.
- YouTube Music's page is never changed: no injected styles or elements. Its one link to the app is `src/page.js`:
  it reports whether YouTube Music's header is solid (`#nav-bar-background` shown: scrolled or song page; the bar
  draws its line only while it isn't) and what is playing (read from the standard Media Session
  API YouTube Music publishes), and runs YouTube Music's own media handlers when the app asks.
  `capabilities/page.json` allows `header` and `media`, nothing else.
  Look fixes go in the engine instead (`ENGINE_ARGS` in main.rs: Google's ad trackers (Tag Manager, DoubleClick) never resolve; overlay scrollbars, so the page's own scrollbar
  styling can't take a column and its header runs edge to edge; the engine's own media controls off, see below).
- Media: the engine would register Windows' media controls as "msedgewebview2.exe" (Unknown app), so that is off and
  `src/media.rs` registers the app's own (SMTC for the window): song, art, buttons. The app's identity is
  `dev.lucyna.ytm` (`instance::identify`), the AUMID Tauri's NSIS installer puts on its Start Menu shortcut; until the
  shortcut exists Windows labels it Unknown app.
- Closing hides to the tray (music keeps playing); Quit is in the tray menu. While the window is hidden or minimized the
  page is hidden from the engine too (`set_shown` in main.rs), so it stops drawing frames: half the CPU while playing. One copy at a time (`src/instance.rs`):
  a second start wakes the first. All showing and hiding goes through Tauri, or its visibility state goes stale.
- The user wants short TLDR replies.

## Code

- Minimal and plain. Comments only for a non-obvious why. Every resource choice is measured, not assumed.

## Run

```
ytm <cmd>  (ytm.sh)  ->  docker compose run --rm build <cargo ...>  (image ytm-build, in app/)  ->  target/x86_64-pc-windows-msvc/
```

- Builds cross-compile from Linux with `cargo-xwin` (MSVC CRT + Windows SDK downloaded into `.cache/xwin`, its license
  accepted by `XWIN_ACCEPT_LICENSE`). Cargo's registry is `.cache/cargo`, build output `target/`.
- `ytm run` starts the debug exe straight from WSL (Windows interop): console logs in the terminal, devtools on.
- `ytm package` builds the NSIS installer (cross-compiled, unsigned) into `dist/`; `ytm install` runs it silently
  (per-user: `%LOCALAPPDATA%\<name>`, Start Menu shortcut with AUMID `dev.lucyna.ytm`, an Installed apps entry) and
  opens the app; `ytm uninstall [--data]`. The personal and public builds install side by side but share the data
  folder and the one-copy lock. tauri-cli takes the personal name as `--config`; cargo builds read `TAURI_CONFIG`.
- The image carries a pkg-config stub for ayatana-appindicator: tauri-cli looks for it even when bundling for Windows.
- `ytm stats` (`tools/stats.ps1`): processes, memory and CPU of ytm's process tree and of Firefox.

Pinned: `rust:1.100.1-slim-trixie`, cargo-xwin 0.25.0, tauri-cli 2.13.1, tauri 2.13.1, windows 0.62.2 (the version Tauri
uses, so it is shared).

## Folder

```
ytm.sh                  the ytm command (sourced from ~/.bashrc)
Dockerfile, compose.yaml build image + service "build" (mounts the folder at /src, .cache at /cache)
app/                    the Tauri crate
  src/main.rs           window, page webview, layout, the page's commands (header, media)
  src/bar.rs            the native title bar (Win32 subclass: hit tests, hover, paint)
  src/page.js           the page's only script: header state, what is playing, YouTube Music's media handlers
  src/media.rs          the app's own Windows media controls (SMTC)
  src/tray.rs           tray icon and menu
  src/instance.rs       one copy at a time, the app's Windows identity
  src/placement.rs      window size and position between runs
  src/links.rs          which links stay in the app, the rest open in the browser
  capabilities/page.json  the page may call `header` and `media`, nothing else
  tauri.conf.json       name, identifier, bundle (NSIS, per-user install)
  icons/icon.svg        icon source (ytm icon regenerates the rest)
tools/stats.ps1         memory and CPU, ytm vs Firefox
target/ .cache/ dist/ keys/   git-ignored
```

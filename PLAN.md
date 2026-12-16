# Plan

One phase at a time. Each ends with its done-when check, `ytm stats` against Firefox, and the user's go-ahead.

Baseline (2026-12-15, Firefox with YouTube Music open among other tabs): 16 processes, 3.8 GB in use, 5.9 GB private.

| | Phase | Done when | |
|---|---|---|---|
| P0 | Toolchain, docs, `ytm` command | `ytm run` opens YouTube Music in a Windows window built from WSL | done: release exe 3.0 MB; first load 9 processes, 770 MB (page 321, GPU 196, engine ~220, shell 34 debug) |
| P1 | The window | login survives a restart; size and position remembered; dark title bar; links outside YouTube open in the default browser | done: native bar (centred icon + name, snap layouts, scroll line), overlay scrollbars, placement (incl. maximized), links, sign-in kept; 10 processes, ~820 MB |
| P2 | Tray and system | close hides to tray, music keeps playing; tray menu (show, play/pause, next, quit); one instance only; media keys and the Windows media overlay work | done: tray (Play/Pause, Next, Previous, Show, Quit; song tooltip), one copy (a second start wakes it), own media entry (dev.lucyna.ytm; reads "Unknown app" until P4's shortcut names it); 10 processes, ~940 MB playing |
| P3 | Lean | each change measured; kept only what saves something | done: page hidden from the engine while the window is hidden or minimized (playing: 6.1% → 3.1% CPU, video 21.8% → 5.5%, ~30 MB less); installs 49 s → 12 s (thin LTO, 16 codegen units; exe 6.0 → 6.8 MB). Google's ad trackers blocked (Tag Manager, DoubleClick; privacy only, ~930 MB either way). Dropped, nothing saved: one renderer for page and service worker, low memory mode |
| P4 | Installer and updates | `ytm install` puts it in the Start Menu; uninstall leaves nothing; signed updates from GitHub Releases | done: installer (2.2 MB, per-user, tested install/uninstall); signed latest.json on GitHub Releases (first real update test is v0.1.1) |
| P5 | Release | public repo, YTM name and icon, README for strangers, first release | done: github.com/ethanoeyna/ytm, v0.1.0 (`ytm release`), MIT |

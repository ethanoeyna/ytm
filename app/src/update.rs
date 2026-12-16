//! Signed updates from GitHub Releases, checked at each start: download, install (a short progress bar), restart.
//! The personal build has no endpoints, so its check fails quietly; it is updated with `ytm install`.

use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

pub async fn check(app: AppHandle) {
    let Ok(updater) = app.updater() else {
        return;
    };
    if let Ok(Some(update)) = updater.check().await
        && update.download_and_install(|_, _| {}, || {}).await.is_ok()
    {
        app.restart();
    }
}

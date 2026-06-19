//! Unlock WKWebView's native refresh rate on macOS.
//!
//! This uses private WebKit preferences and is not Mac App Store safe.

use tauri::{
    plugin::{Builder, TauriPlugin},
    Runtime, Webview,
};

#[cfg(target_os = "macos")]
mod macos;

/// Initializes the plugin with automatic refresh-rate unlock enabled.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("macos-refresh-rate")
        .on_webview_ready(on_webview_ready)
        .build()
}

/// Per-webview refresh-rate controls.
#[cfg(target_os = "macos")]
pub trait WebviewRefreshRateExt<R: Runtime> {
    fn set_refresh_rate_lock(&self, locked: bool);
}

#[cfg(target_os = "macos")]
impl<R: Runtime> WebviewRefreshRateExt<R> for Webview<R> {
    fn set_refresh_rate_lock(&self, locked: bool) {
        let label = self.label().to_string();
        if let Err(error) = self.with_webview(move |webview| {
            if unsafe { macos::set_60fps_cap(webview.inner(), locked) } {
                log::debug!("Set WKWebView refresh-rate lock to {locked} for webview '{label}'.");
            } else {
                log::warn!("Failed to set WKWebView refresh-rate lock for webview '{label}'.");
            }
        }) {
            log::warn!("Failed to schedule macOS refresh-rate lock update: {error}");
        }
    }
}

#[cfg(target_os = "macos")]
fn on_webview_ready<R: Runtime>(webview: Webview<R>) {
    use crate::WebviewRefreshRateExt;

    webview.set_refresh_rate_lock(false);
}

#[cfg(not(target_os = "macos"))]
fn on_webview_ready<R: Runtime>(_webview: Webview<R>) {
    // no-op
}

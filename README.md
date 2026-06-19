# tauri-plugin-macos-refresh-rate

Unlock WKWebView's native refresh rate on macOS for Tauri v2 apps. This plugin disables WebKit's private
`PreferPageRenderingUpdatesNear60FPSEnabled` preference for each webview.

> Note: It is **not Mac App Store safe**.

## Usage

### Global

```rust
tauri::Builder::default()
  .plugin(tauri_plugin_macos_refresh_rate::init())
  .run(tauri::generate_context!())?;
```

### Per webview

```rust
#[cfg(target_os = "macos")]
use tauri_plugin_macos_refresh_rate::WebviewRefreshRateExt;

#[cfg(target_os = "macos")]
webview.set_refresh_rate_lock(false);
```

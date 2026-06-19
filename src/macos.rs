use objc2::runtime::{AnyClass, AnyObject, Bool, Sel};
use objc2::{msg_send, sel};

const TARGET_KEY: &str = "PreferPageRenderingUpdatesNear60FPSEnabled";

/// Toggle WebKit's 60fps preference.
///
/// # Safety
///
/// `wk_webview` must be a valid pointer to a `WKWebView` instance on the main thread.
pub unsafe fn set_60fps_cap(wk_webview: *mut std::ffi::c_void, enabled: bool) -> bool {
    let wk_webview = wk_webview as *mut AnyObject;
    if wk_webview.is_null() {
        return false;
    }

    let configuration: *mut AnyObject = unsafe { msg_send![wk_webview, configuration] };
    if configuration.is_null() {
        return false;
    }

    let preferences: *mut AnyObject = unsafe { msg_send![configuration, preferences] };
    if preferences.is_null() {
        return false;
    }

    let Some(wk_preferences) = AnyClass::get(c"WKPreferences") else {
        return false;
    };

    let features_selector: Sel = sel!(_features);
    let has_features: Bool =
        unsafe { msg_send![wk_preferences, respondsToSelector: features_selector] };
    if !has_features.as_bool() {
        return false;
    }

    let features: *mut AnyObject = unsafe { msg_send![wk_preferences, _features] };
    if features.is_null() {
        return false;
    }

    let set_selector: Sel = sel!(_setEnabled:forFeature:);
    let can_set: Bool = unsafe { msg_send![preferences, respondsToSelector: set_selector] };
    if !can_set.as_bool() {
        return false;
    }

    let count: usize = unsafe { msg_send![features, count] };
    for index in 0..count {
        let feature: *mut AnyObject = unsafe { msg_send![features, objectAtIndex: index] };
        if feature.is_null() {
            continue;
        }

        let key: *mut AnyObject = unsafe { msg_send![feature, key] };
        if key.is_null() {
            continue;
        }

        let key = unsafe { &*(key as *const objc2_foundation::NSString) };
        if key.to_string() == TARGET_KEY {
            let value = Bool::new(enabled);
            let _: () = unsafe { msg_send![preferences, _setEnabled: value, forFeature: feature] };
            return true;
        }
    }

    false
}

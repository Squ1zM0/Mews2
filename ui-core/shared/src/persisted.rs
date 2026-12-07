//! Shared persisted-toggle store (fix pass 13, #27).
//!
//! ONE store for every Settings toggle in the app. Values live in
//! `localStorage` under keys prefixed `mews2.` so leaving a screen (or
//! reloading) no longer resets them. All access is best-effort and
//! total-failure-safe: if storage is unavailable (private mode, SSR,
//! non-browser render) every read returns its default and every write
//! is silently dropped — the UI still works, it just does not persist.
//!
//! Face ID enforcement is OS/backend work and is NOT faked here: the
//! "Require Face ID" toggle persists the user's preference only; the
//! app lock itself is enforced by the OS/backend, not by this store.
//!
//! Also home to the small local-only browser helpers the Settings
//! screens need: a real file download (#36) and an async clipboard
//! write with a real success/failure callback (#45). Both are
//! frame-level only; anything that needs the backend (real export,
//! real OAuth, real sending) is marked as such at its call site.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{window, Blob, BlobPropertyBag, HtmlAnchorElement, Url};

/// Prefix for every key this module owns. `clear_mews2_local_state`
/// removes exactly these keys (plus any other `mews2.` key a screen
/// stored, e.g. drafts) and nothing else.
pub const KEY_PREFIX: &str = "mews2.";

fn storage() -> Option<web_sys::Storage> {
    window()?.local_storage().ok()?
}

fn full_key(key: &str) -> String {
    if key.starts_with(KEY_PREFIX) {
        key.to_string()
    } else {
        format!("{KEY_PREFIX}{key}")
    }
}

/// Read a raw string value; `None` when absent or storage is unusable.
pub fn load_string(key: &str) -> Option<String> {
    storage()?.get_item(&full_key(key)).ok()?
}

/// Write a raw string value; silently dropped when storage is unusable.
pub fn save_string(key: &str, value: &str) {
    if let Some(store) = storage() {
        let _ = store.set_item(&full_key(key), value);
    }
}

/// Remove one key.
pub fn remove_key(key: &str) {
    if let Some(store) = storage() {
        let _ = store.remove_item(&full_key(key));
    }
}

/// Read a bool; `default` when absent, unparsable, or storage is unusable.
pub fn load_bool(key: &str, default: bool) -> bool {
    match load_string(key).as_deref() {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => default,
    }
}

/// Write a bool.
pub fn save_bool(key: &str, value: bool) {
    save_string(key, if value { "1" } else { "0" });
}

/// A bool signal seeded from localStorage that writes back on every
/// change. `key` is the short key (the `mews2.` prefix is added here);
/// use one stable key per toggle, e.g. `"toggle.allow-notifications"`.
pub fn persisted_bool(key: &'static str, default: bool) -> RwSignal<bool> {
    let signal = RwSignal::new(load_bool(key, default));
    Effect::new(move |_| {
        save_bool(key, signal.get());
    });
    signal
}

/// A string signal seeded from localStorage that writes back on every
/// change (appearance mode/theme, email draft, import-memory list).
pub fn persisted_string(key: &'static str, default: &str) -> RwSignal<String> {
    let initial = load_string(key).unwrap_or_else(|| default.to_string());
    let signal = RwSignal::new(initial);
    Effect::new(move |_| {
        save_string(key, &signal.get());
    });
    signal
}

/// Remove every `mews2.*` localStorage key: all persisted toggles,
/// appearance choices, drafts and local lists. Backend data is
/// untouched — this only clears what the frame stored locally. Used by
/// "Reset Cobalt" (#37); callers reload the frame afterwards so every
/// persisted signal re-seeds from its default.
pub fn clear_mews2_local_state() {
    if let Some(store) = storage() {
        if let Ok(len) = store.length() {
            let mut keys = Vec::new();
            for i in 0..len {
                if let Ok(Some(k)) = store.key(i) {
                    if k.starts_with(KEY_PREFIX) {
                        keys.push(k);
                    }
                }
            }
            for k in keys {
                let _ = store.remove_item(&k);
            }
        }
    }
}

/// Reload the current page. Used after `clear_mews2_local_state` so
/// every persisted signal re-seeds from its (now cleared) defaults.
pub fn reload_page() {
    if let Some(win) = window() {
        let _ = win.location().reload();
    }
}

/// JSON of everything stored locally under `mews2.*` — the honest
/// scope of the frame-level export (#36). Values are stored as plain
/// strings, so they are JSON-escaped here. This is local settings,
/// toggles and drafts ONLY; chats, files and server data are not in
/// localStorage and are not in this export until the backend export
/// lands.
pub fn local_export_json() -> String {
    let mut out = String::from("{\n");
    if let Some(store) = storage() {
        if let Ok(len) = store.length() {
            let mut first = true;
            for i in 0..len {
                if let Ok(Some(k)) = store.key(i) {
                    if !k.starts_with(KEY_PREFIX) {
                        continue;
                    }
                    let v = store.get_item(&k).ok().flatten().unwrap_or_default();
                    if !first {
                        out.push_str(",\n");
                    }
                    first = false;
                    out.push_str(&format!(
                        "  {}: {}",
                        json_escape(&k),
                        json_escape(&v)
                    ));
                }
            }
            out.push('\n');
        }
    }
    out.push('}');
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Download `contents` as a real file with the given filename, via a
/// Blob + object URL + anchor click (#36). Returns false only when the
/// browser APIs are unavailable.
pub fn download_text_file(filename: &str, contents: &str) -> bool {
    let Some(win) = window() else {
        return false;
    };
    let Some(doc) = win.document() else {
        return false;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(contents));
    let options = BlobPropertyBag::new();
    options.set_type("application/json");
    let blob = match Blob::new_with_str_sequence_and_options(&parts, &options) {
        Ok(b) => b,
        Err(_) => return false,
    };
    let url = match Url::create_object_url_with_blob(&blob) {
        Ok(u) => u,
        Err(_) => return false,
    };
    let anchor: HtmlAnchorElement = match doc
        .create_element("a")
        .ok()
        .and_then(|el| el.dyn_into::<HtmlAnchorElement>().ok())
    {
        Some(a) => a,
        None => {
            let _ = Url::revoke_object_url(&url);
            return false;
        }
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    if let Some(body) = doc.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    } else {
        anchor.click();
    }
    let _ = Url::revoke_object_url(&url);
    true
}

/// Copy `text` to the clipboard via the async Clipboard API and
/// report the real outcome through `on_done` (#45). The promise is
/// awaited (in a user-gesture handler it resolves; a denial or an
/// insecure context rejects), so callers can show "Copied" honestly
/// instead of assuming it. There is no synchronous clipboard write in
/// web-sys 0.3 (`document.execCommand` was removed), so a fire-and-
/// forget write would be a fake success.
pub fn copy_to_clipboard(text: &str, on_done: Callback<bool>) {
    let Some(win) = window() else {
        on_done.run(false);
        return;
    };
    let promise = win.navigator().clipboard().write_text(text);
    wasm_bindgen_futures::spawn_local(async move {
        let ok = JsFuture::from(promise).await.is_ok();
        on_done.run(ok);
    });
}

/// Name of the first file chosen in an `<input type="file">` change
/// event, if any (#45). Callers show the name and note that parsing /
/// upload is backend-gated.
pub fn file_input_first_name(ev: &web_sys::Event) -> Option<String> {
    let input = ev
        .target()?
        .dyn_into::<web_sys::HtmlInputElement>()
        .ok()?;
    input.files()?.get(0).map(|f| f.name())
}

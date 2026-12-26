//! What this browser remembers of the visitor between visits. It is stored nowhere else.

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Replaces what is stored under `key`. `None` if nothing can be stored here.
#[cfg(all(feature = "browser", target_arch = "wasm32"))]
pub fn update(key: &str, change: impl FnOnce(Option<String>) -> String) -> Option<String> {
    let storage = storage()?;
    let key = format!("scheit.{key}");
    let value = change(storage.get_item(&key).ok()?);
    storage.set_item(&key, &value).ok()?;
    Some(value)
}

#[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
pub fn update(_key: &str, _change: impl FnOnce(Option<String>) -> String) -> Option<String> {
    None
}

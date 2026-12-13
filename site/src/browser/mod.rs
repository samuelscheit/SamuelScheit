//! NativeView's auto-flush reactive runtime drives browser controls over the static document.
mod dom;
mod projects;
mod reader;
mod stats;
use dom::*;
use nativeview_reactive::{LocalSignal, create_effect};
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Element, FocusEvent, KeyboardEvent};

#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|err| {
        web_sys::console::error_1(&err.to_string().into())
    }));
    run(|| {
        navigation();
        reader::mount();
        projects::mount();
        stats::mount();
        root().set("data-app", "ready");
    })
}
fn navigation() {
    let dark = LocalSignal::new(root().attr("data-theme") == "dark");
    create_effect(move || {
        one(".theme-toggle").set(
            "aria-label",
            if dark.get() {
                "Switch to light mode"
            } else {
                "Switch to dark mode"
            },
        );
    });
    on(&one(".theme-toggle"), "click", move |_| {
        let r = root();
        r.class("changing-theme", true);
        let value = if dark.get() { "light" } else { "dark" };
        r.set("data-theme", value);
        dark.set(value == "dark");
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item("scheit.theme", value);
        }
        let _ = r.unchecked_ref::<web_sys::HtmlElement>().offset_width();
        r.class("changing-theme", false);
    });
    let menu = LocalSignal::new(false);
    create_effect(move || {
        let open = menu.get();
        one(".masthead").class("open", open);
        let b = one(".mobile-nav");
        b.set("aria-expanded", open);
        b.set("aria-label", if open { "Close menu" } else { "Menu" });
    });
    on(&document(), "click", move |e| {
        let Some(t) = target(&e) else { return };
        if t.parent(".mobile-nav").is_some() {
            menu.set(!menu.get())
        } else if menu.get() && (t.parent(".masthead").is_none() || t.parent("nav a").is_some()) {
            menu.set(false)
        }
        if let Some(button) = t.parent("[data-copy]") {
            copy(button)
        }
    });
    on(&document(), "keydown", move |e| {
        if menu.get() && e.unchecked_into::<KeyboardEvent>().key() == "Escape" {
            menu.set(false);
            one(".mobile-nav").focus_here();
        }
    });
    on(&one(".masthead"), "focusout", move |e| {
        if let Some(next) = e
            .unchecked_into::<FocusEvent>()
            .related_target()
            .and_then(|e| e.dyn_into::<Element>().ok())
            && next.parent(".masthead").is_none()
        {
            menu.set(false)
        }
    });
    if let Ok(Some(query)) = window().match_media("(max-width:750px)") {
        on(&query, "change", move |_| menu.set(false))
    }
}
fn copy(button: Element) {
    let text = button
        .parent("pre")
        .and_then(|p| p.find("code"))
        .or_else(|| button.previous_element_sibling());
    let mut content = button.attr("data-copy");
    if content.is_empty() {
        content = text
            .as_ref()
            .and_then(|t| t.text_content())
            .unwrap_or_default()
    }
    spawn_local(async move {
        let clipboard = window().navigator().clipboard();
        if !clipboard.is_undefined() && JsFuture::from(clipboard.write_text(&content)).await.is_ok()
        {
            button.class("copied", true);
            one("#status").write("Copied to clipboard");
            timeout(1700, move || {
                button.class("copied", false);
                one("#status").write("")
            });
        } else if let Some(t) = text
            && let Ok(range) = document().create_range()
            && let Ok(Some(selection)) = window().get_selection()
        {
            let _ = range.select_node_contents(&t);
            let _ = selection.remove_all_ranges();
            let _ = selection.add_range(&range);
            one("#status").write("Selected for copying");
        }
    })
}

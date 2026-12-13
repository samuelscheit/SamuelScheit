//! Progressive enhancement on the already mounted, server-rendered page. Event
//! delegation keeps a constant number of listeners as the user changes graphs.
use nativeview_reactive::ReactiveRuntime;
use std::cell::RefCell;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    Document, Element, Event, EventTarget, FocusOptions, HtmlElement, ScrollIntoViewOptions,
    ScrollLogicalPosition, Url, Window,
};
thread_local! {
    static RUNTIME: ReactiveRuntime = ReactiveRuntime::new_auto();
    static PAGE_CLEANUPS: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };
}
pub fn run(f: impl FnOnce()) {
    RUNTIME.with(|runtime| runtime.run(f))
}
pub fn window() -> Window {
    web_sys::window().unwrap()
}
pub fn document() -> Document {
    window().document().unwrap()
}
pub fn root() -> Element {
    document().document_element().unwrap()
}
pub fn get(sel: &str) -> Option<Element> {
    document().query_selector(sel).ok().flatten()
}
pub fn one(sel: &str) -> Element {
    get(sel).unwrap_or_else(|| panic!("missing DOM element {sel}"))
}
pub fn target(e: &Event) -> Option<Element> {
    e.target()?.dyn_into().ok()
}
pub fn all(sel: &str) -> Vec<Element> {
    root().many(sel)
}
pub fn on_global(object: &EventTarget, event: &str, f: impl Fn(Event) + 'static) {
    let cb = Closure::wrap(Box::new(move |e: Event| run(|| f(e))) as Box<dyn FnMut(Event)>);
    object
        .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
        .unwrap();
    let _ = cb.into_js_value();
}
pub fn on(object: &EventTarget, event: &str, f: impl Fn(Event) + 'static) {
    let cb = Closure::wrap(Box::new(move |e: Event| run(|| f(e))) as Box<dyn FnMut(Event)>);
    object
        .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
        .unwrap();
    let target = object.clone();
    let name = event.to_owned();
    PAGE_CLEANUPS.with(|list| {
        list.borrow_mut().push(Box::new(move || {
            let _ = target.remove_event_listener_with_callback(&name, cb.as_ref().unchecked_ref());
            drop(cb);
        }));
    });
}
pub fn reset_page() {
    let cleanups = PAGE_CLEANUPS.with(|list| std::mem::take(&mut *list.borrow_mut()));
    for cleanup in cleanups {
        cleanup();
    }
}
pub fn soon(f: impl FnOnce() + 'static) {
    let cb = Closure::once_into_js(move || run(f));
    window().queue_microtask(cb.unchecked_ref());
}
pub fn frame(f: impl FnOnce() + 'static) {
    let cb = Closure::once_into_js(move || run(f));
    let _ = window().request_animation_frame(cb.unchecked_ref());
}
pub fn timeout(ms: i32, f: impl FnOnce() + 'static) {
    let cb = Closure::once_into_js(move || run(f));
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms);
}
pub fn url() -> Url {
    Url::new(&window().location().href().unwrap()).unwrap()
}
pub fn portable() -> bool {
    window().location().protocol().as_deref() == Ok("file:")
}
pub fn replace_url(url: &Url, state: &JsValue) {
    if let Ok(h) = window().history() {
        let _ = h.replace_state_with_url(state, "", Some(&url.href()));
    }
}
pub fn query(url: &Url, k: &str) -> String {
    url.search_params().get(k).unwrap_or_default()
}
pub fn param(url: &Url, k: &str, v: &str, default: &str) {
    if v == default {
        url.search_params().delete(k)
    } else {
        url.search_params().set(k, v)
    }
}
pub fn scroll(e: &Element, where_to: ScrollLogicalPosition) {
    let opts = ScrollIntoViewOptions::new();
    opts.set_block(where_to);
    opts.set_inline(ScrollLogicalPosition::Nearest);
    e.scroll_into_view_with_scroll_into_view_options(&opts);
}
pub trait Dom {
    fn find(&self, sel: &str) -> Option<Element>;
    fn child(&self, sel: &str) -> Element;
    fn many(&self, sel: &str) -> Vec<Element>;
    fn parent(&self, sel: &str) -> Option<Element>;
    fn attr(&self, k: &str) -> String;
    fn set(&self, k: &str, v: impl ToString);
    fn flag(&self, k: &str, enabled: bool);
    fn class(&self, k: &str, enabled: bool);
    fn write(&self, v: impl ToString);
    fn focus_here(&self);
    fn css(&self, k: &str, v: &str);
    fn contains_focus(&self) -> bool;
}
impl Dom for Element {
    fn find(&self, sel: &str) -> Option<Element> {
        self.query_selector(sel).ok().flatten()
    }
    fn child(&self, sel: &str) -> Element {
        self.find(sel)
            .unwrap_or_else(|| panic!("missing child {sel}"))
    }
    fn many(&self, sel: &str) -> Vec<Element> {
        let list = self.query_selector_all(sel).unwrap();
        (0..list.length())
            .filter_map(|i| list.get(i).and_then(|n| n.dyn_into().ok()))
            .collect()
    }
    fn parent(&self, sel: &str) -> Option<Element> {
        self.closest(sel).ok().flatten()
    }
    fn attr(&self, k: &str) -> String {
        self.get_attribute(k).unwrap_or_default()
    }
    fn set(&self, k: &str, v: impl ToString) {
        let _ = self.set_attribute(k, &v.to_string());
    }
    fn flag(&self, k: &str, enabled: bool) {
        if self.has_attribute(k) != enabled {
            let _ = self.toggle_attribute_with_force(k, enabled);
        }
    }
    fn class(&self, k: &str, enabled: bool) {
        let _ = self.class_list().toggle_with_force(k, enabled);
    }
    fn write(&self, v: impl ToString) {
        self.set_text_content(Some(&v.to_string()))
    }
    fn focus_here(&self) {
        let o = FocusOptions::new();
        o.set_prevent_scroll(true);
        if let Some(h) = self.dyn_ref::<HtmlElement>() {
            let _ = h.focus_with_options(&o);
        }
    }
    fn css(&self, k: &str, v: &str) {
        if let Some(h) = self.dyn_ref::<HtmlElement>() {
            let _ = h.style().set_property(k, v);
        }
    }
    fn contains_focus(&self) -> bool {
        document()
            .active_element()
            .is_some_and(|el| self.contains(Some(&el)))
    }
}

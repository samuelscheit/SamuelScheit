use super::dom::*;
use crate::{
    catalog::{FILTERS, PAGE_SIZE, SORTS},
    screen::search::{Rank, Search},
};
use nativeview_reactive::{LocalSignal, create_effect};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Element, HtmlInputElement, HtmlSelectElement, KeyboardEvent, PageTransitionEvent,
    ScrollLogicalPosition,
};

struct Item {
    node: Element,
    text: String,
    kind: String,
    story: bool,
    rank: Rank,
}
impl Item {
    fn new(node: Element) -> Self {
        Self {
            text: node.attr("data-search"),
            kind: node.attr("data-kind"),
            story: node.attr("data-story") == "true",
            rank: Rank {
                key: node.attr("data-project"),
                commits: node.attr("data-commits").parse().unwrap_or(0),
                prs: node.attr("data-prs").parse().unwrap_or(0),
                year: node.attr("data-year").parse().unwrap_or(0),
            },
            node,
        }
    }
}
struct Group {
    node: Element,
    grid: Option<Element>,
    items: Vec<Item>,
    paged: bool,
}
impl Group {
    fn new(node: Element) -> Self {
        Self {
            grid: node.find(".all-projects"),
            items: node
                .many("[data-project]")
                .into_iter()
                .map(Item::new)
                .collect(),
            paged: node.find("#more").is_some(),
            node,
        }
    }
    fn show(&self, s: &Search, terms: &[String]) -> usize {
        let mut count = 0;
        for i in &self.items {
            let found = s.accepts(&i.kind, i.story, &i.text, terms);
            count += usize::from(found);
            i.node.flag(
                "hidden",
                !found || (self.paged && s.limited() && count > s.limit),
            );
        }
        self.node.flag("hidden", count == 0);
        if let Some(b) = self.node.find(".group-count") {
            b.write(count)
        }
        if let Some(g) = &self.grid {
            g.class("filtered", !terms.is_empty() || s.filter == "Stories");
            g.class("as-list", s.list);
        }
        if self.paged {
            one(".more").flag("hidden", !s.limited() || s.limit >= count);
            one(".more span").write(format!("{} of {count} projects", s.limit.min(count)));
        }
        count
    }
    fn sort(&self, s: &Search) {
        let Some(list) = self.node.find(".contribution-list") else {
            return;
        };
        let mut items = self.items.iter().collect::<Vec<_>>();
        items.sort_by(|a, b| s.compare(&a.rank, &b.rank));
        for i in items {
            let _ = list.append_child(&i.node);
        }
    }
}
fn search() -> HtmlInputElement {
    one(".catalog-search input").unchecked_into()
}
fn order() -> HtmlSelectElement {
    one("#sort-contributions").unchecked_into()
}
fn restore() -> Search {
    let url = url();
    let limit = window()
        .history()
        .ok()
        .and_then(|h| h.state().ok())
        .and_then(|s| js_sys::Reflect::get(&s, &"limit".into()).ok())
        .and_then(|v| v.as_f64())
        .filter(|v| v.is_finite() && v.fract() == 0.)
        .map_or(PAGE_SIZE, |n| (n as usize).max(PAGE_SIZE));
    let filter = FILTERS
        .iter()
        .find(|(k, _)| k.to_lowercase() == query(&url, "type"))
        .map_or("All", |t| t.0);
    let sort = SORTS
        .iter()
        .find(|(k, _)| *k == query(&url, "sort"))
        .map_or("featured", |t| t.0);
    Search {
        filter: filter.into(),
        order: sort.into(),
        limit,
        query: query(&url, "q"),
        list: query(&url, "view") == "list",
    }
}
fn persist(s: &Search) {
    let u = url();
    param(&u, "type", &s.filter.to_lowercase(), "all");
    param(&u, "view", if s.list { "list" } else { "grid" }, "grid");
    param(&u, "q", s.query.trim(), "");
    param(&u, "sort", &s.order, "featured");
    let state = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&state, &"limit".into(), &JsValue::from(s.limit as u32));
    replace_url(&u, &state);
}
pub fn mount() {
    let Some(catalog) = get("#catalog") else {
        return;
    };
    let groups = catalog
        .many("[data-group]")
        .into_iter()
        .map(Group::new)
        .collect::<Vec<_>>();
    let state = LocalSignal::new(restore());
    let last_order = std::cell::RefCell::new("featured".to_owned());
    create_effect(move || {
        let s = state.get();
        let terms = s.terms();
        let input = search();
        if input.value() != s.query {
            input.set_value(&s.query)
        }
        order().set_value(&s.order);
        let mut count = 0;
        let mut grids = 0;
        for group in &groups {
            if *last_order.borrow() != s.order {
                group.sort(&s)
            }
            let n = group.show(&s, &terms);
            count += n;
            if group.grid.is_some() {
                grids += n
            }
        }
        last_order.replace(s.order.clone());
        for b in all("[data-filter]") {
            b.set("aria-pressed", b.attr("data-filter") == s.filter)
        }
        let next = if s.list { "grid" } else { "list" };
        let switcher = one(".view-switch");
        switcher.flag("hidden", grids == 0);
        switcher.set("data-view", next);
        switcher.set("title", format!("Switch to {next}"));
        switcher.set("aria-label", switcher.attr("title"));
        one("#result-count").write(format!(
            "{count} result{}",
            if count == 1 { "" } else { "s" }
        ));
        one(".no-results").flag("hidden", count > 0);
        persist(&s);
    });
    on(&document(), "click", move |e| {
        let Some(button) = target(&e).and_then(|t| t.parent("button")) else {
            return;
        };
        if button.has_attribute("data-filter") {
            state.with_mut(|s| {
                s.filter = button.attr("data-filter");
                s.limit = PAGE_SIZE
            })
        } else if button.has_attribute("data-view") {
            state.with_mut(|s| s.list = !s.list)
        } else if button.id() == "more" {
            let next = get("#own-projects [data-project][hidden]");
            state.with_mut(|s| s.limit = s.limit.saturating_add(12));
            if let Some(n) = next {
                n.focus_here();
                scroll(&n, ScrollLogicalPosition::Nearest)
            }
        } else if button.has_attribute("data-reset") {
            state.with_mut(|s| {
                s.query.clear();
                s.filter = "All".into();
                s.limit = PAGE_SIZE
            });
            let _ = search().focus();
        }
    });
    on(&search(), "input", move |_| {
        state.with_mut(|s| {
            s.query = search().value();
            s.limit = PAGE_SIZE
        })
    });
    on(&order(), "change", move |_| {
        state.with_mut(|s| s.order = order().value());
        if one(".contribution-list").get_bounding_client_rect().top() < 0. {
            scroll(&one(".contributions"), ScrollLogicalPosition::Start)
        }
    });
    on(&document(), "keydown", move |e| {
        let Some(t) = target(&e) else { return };
        let k = e.unchecked_into::<KeyboardEvent>();
        if k.key() == "/"
            && !k.ctrl_key()
            && !k.meta_key()
            && !k.alt_key()
            && t.parent("input,textarea,select,[contenteditable]")
                .is_none()
        {
            k.prevent_default();
            let _ = search().focus();
            search().select();
        }
        if k.key() == "Escape"
            && t.parent(".catalog-search").is_some()
            && !search().value().is_empty()
        {
            k.prevent_default();
            state.with_mut(|s| {
                s.query.clear();
                s.limit = PAGE_SIZE
            });
        }
    });
    on(&window(), "pageshow", move |e| {
        if e.unchecked_into::<PageTransitionEvent>().persisted() {
            state.set(restore())
        }
    });
}

use super::dom::*;
use crate::{
    activity::{
        Activity, Options, RANGES,
        charts::{self, UNITS},
        history::METRICS,
        html,
    },
    screen::STATS,
};
use chrono::Datelike;
use nativeview_reactive::LocalSignal;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    CustomEvent, Element, HtmlSelectElement, KeyboardEvent, PointerEvent, ScrollLogicalPosition,
};

fn point(plot: &Element, next: Element) {
    if next.has_attribute("data-current") {
        return;
    }
    if let Some(old) = plot.find("[data-current]") {
        old.flag("data-current", false)
    }
    next.flag("data-current", true);
    plot.set(
        "aria-valuenow",
        next.attr("data-point").parse::<usize>().unwrap() + 1,
    );
    plot.set("aria-valuetext", next.attr("data-text"));
    if let Some(card) = plot.parent(".stat-card") {
        card.child("[data-reading]").write(next.attr("data-text"))
    }
}
fn plots(region: &Element) {
    for event in ["pointerdown", "pointermove"] {
        on(region, event, move |e| {
            let p = e.unchecked_into::<PointerEvent>();
            if event == "pointermove"
                && p.pointer_type() == "mouse"
                && p.movement_x() == 0
                && p.movement_y() == 0
            {
                return;
            }
            let el = if p.pointer_type() == "touch" {
                document().element_from_point(p.client_x() as f32, p.client_y() as f32)
            } else {
                target(&p)
            };
            if let Some(next) = el.and_then(|el| el.parent("[data-point]"))
                && let Some(plot) = next.parent("[data-plot]")
            {
                point(&plot, next)
            }
        })
    }
    on(region, "keydown", move |e| {
        let Some(plot) = target(&e).and_then(|el| el.parent("[data-plot]")) else {
            return;
        };
        let k = e.unchecked_into::<KeyboardEvent>();
        let at = plot.attr("aria-valuenow").parse::<i32>().unwrap() - 1;
        let last = plot.attr("aria-valuemax").parse::<i32>().unwrap() - 1;
        let month = plot.attr("data-plot") == "calendar";
        let step = if month { 7 } else { 1 };
        let next = match k.key().as_str() {
            "ArrowLeft" => at - step,
            "ArrowRight" => at + step,
            "ArrowUp" => at + if month { -1 } else { 1 },
            "ArrowDown" => at + if month { 1 } else { -1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        }
        .clamp(0, last);
        k.prevent_default();
        let node = plot.child(&format!("[data-point=\"{next}\"]"));
        if month {
            scroll(&node, ScrollLogicalPosition::Nearest)
        }
        point(&plot, node)
    });
}

const PERIOD: u8 = 1;
const YEAR: u8 = 2;
const HISTORY: u8 = 4;
const ALL: u8 = PERIOD | YEAR | HISTORY;

struct Panel {
    key: String,
    base: String,
    current: Option<(Activity, Options)>,
    pending: u8,
}
impl Panel {
    fn markup(&self, m: maud::Markup) -> String {
        let text = m.into_string();
        if !portable() {
            return text;
        }
        crate::links::localized_links(&text, &self.base)
    }
    fn paint(&mut self, data: Activity) {
        let first = self.current.is_none();
        let region = one("[data-activity]");
        let old = self.current.take();
        let history_changed = old.as_ref().is_some_and(|(a, _)| a.github != data.github);
        let fresh = old.as_ref().map_or_else(
            || region.attr("data-version") != data.collected,
            |(a, _)| a.collected != data.collected || history_changed,
        );
        let mut state = old.map_or_else(|| selected(&data), |(_, s)| s);
        if history_changed
            && (!url().search_params().has("year") || !data.github.years.contains_key(&state.year))
        {
            state.year = data.github.through.year()
        }
        self.current = Some((data, state));
        if self.key == "dashboard" {
            if first {
                self.pending = ALL
            } else if fresh {
                self.pending |= if history_changed { ALL } else { PERIOD }
            }
            self.update();
            self.sync();
            if first {
                self.reveal()
            }
        } else if fresh {
            let a = &self.current.as_ref().unwrap().0;
            let open = region.find("details[open]").is_some();
            let focus = region.contains_focus().then(|| {
                document()
                    .active_element()
                    .unwrap()
                    .tag_name()
                    .to_lowercase()
            });
            let m = if self.key == "about" {
                Some(html::summary(a, STATS))
            } else {
                html::project_stats(a, &self.key, STATS)
            };
            if let Some(m) = m {
                region.set_inner_html(&self.markup(m))
            } else {
                region.set_inner_html("")
            }
            if open && let Some(details) = region.find("details") {
                details.flag("open", true)
            }
            if let Some(tag) = focus
                && let Some(button) = region.find(&tag)
            {
                button.focus_here()
            }
        }
    }
    fn sync(&self) {
        if let Some((a, _)) = &self.current
            && let Some(badge) = get("[data-sync]")
        {
            badge.set_outer_html(&html::sync_time(a, js_sys::Date::now() as i64).into_string())
        }
    }
    fn update(&mut self) {
        if self.pending == 0 {
            return;
        }
        for (mask, sel, action) in [
            (PERIOD, "[data-metrics]", "period"),
            (HISTORY, "[data-history]", "history"),
            (YEAR, "[data-github]", "year"),
        ] {
            if self.pending & mask != 0 && !one(sel).contains_focus() {
                self.draw(action);
                self.pending &= !mask;
            }
        }
    }
    fn draw(&self, action: &str) {
        let Some((a, s)) = &self.current else { return };
        let w = &a.windows[&s.period];
        match action {
            "period" => {
                for b in all("[data-stat-action=period]") {
                    b.set("aria-pressed", b.attr("value") == s.period)
                }
                one("[data-metrics]").set_inner_html(&self.markup(html::metrics(a, s)))
            }
            "year" => {
                one("[data-github]")
                    .set_inner_html(&charts::calendar(&a.github, s.year).into_string());
                let x = one(".stat-grid-scroll");
                x.set_scroll_left(x.scroll_width());
            }
            "history" | "view" => one("[data-history]")
                .set_inner_html(&charts::history_chart(&a.github, s).into_string()),
            "metric" => {
                one("[data-trend]").set_inner_html(&charts::trend(w, &s.metric).into_string())
            }
            "order" | "more" => one("[data-project-table]")
                .set_inner_html(&self.markup(html::project_table(a, w, s))),
            _ => {}
        }
    }
    fn change(&mut self, action: &str, v: String) {
        let Some((a, s)) = &mut self.current else {
            return;
        };
        match action {
            "period" => s.period = v,
            "order" => s.order = v,
            "metric" => s.metric = v,
            "more" => s.all_projects = !s.all_projects,
            "history" => s.history = v,
            "view" => s.view = v,
            "year" => s.year = v.parse().unwrap_or(a.github.through.year()),
            _ => return,
        }
        let u = url();
        for (k, val, default) in [
            ("period", &s.period, "all"),
            ("order", &s.order, "tokens"),
            ("metric", &s.metric, "tokens"),
            ("history", &s.history, "private"),
            ("view", &s.view, "cumulative"),
        ] {
            param(&u, k, val, default)
        }
        param(
            &u,
            "year",
            &s.year.to_string(),
            &a.github.through.year().to_string(),
        );
        if u.hash().starts_with("#project-") {
            u.set_hash("")
        }
        replace_url(&u, &JsValue::NULL);
        self.draw(action)
    }
    fn reveal(&mut self) {
        let hash = url().hash();
        if self.key != "dashboard" || !hash.starts_with("#project-") {
            return;
        }
        if let Some((_, s)) = &mut self.current {
            if !s.all_projects {
                s.all_projects = true;
                self.draw("more")
            }
            if let Some(row) = document().get_element_by_id(&hash[1..]) {
                frame(move || scroll(&row, ScrollLogicalPosition::Center))
            }
        }
    }
}
fn selected(data: &Activity) -> Options {
    let mut s = Options::new(data);
    let u = url();
    for (name, target, allowed) in [
        ("period", &mut s.period, &RANGES[..]),
        ("metric", &mut s.metric, &UNITS[..]),
        ("order", &mut s.order, &UNITS[..]),
        ("history", &mut s.history, &METRICS[..]),
        (
            "view",
            &mut s.view,
            &[("cumulative", ""), ("monthly", "")][..],
        ),
    ] {
        let v = query(&u, name);
        if allowed.iter().any(|(id, _)| *id == v) {
            *target = v
        }
    }
    if let Ok(year) = query(&u, "year").parse()
        && data.github.years.contains_key(&year)
    {
        s.year = year
    }
    s.all_projects = u.hash().starts_with("#project-");
    s
}
fn activity_source() -> Option<String> {
    if let Some(link) = get("[data-activity-source]") {
        let href = link.attr("href");
        if !href.is_empty() {
            return Some(href);
        }
    }
    get("meta[name=activity-source]")
        .map(|m| m.attr("content"))
        .filter(|s| !s.is_empty())
}
fn request(initial: bool) {
    if get("#new-sample").is_some() {
        return;
    }
    let Some(src) = activity_source() else {
        return;
    };
    let script = document().create_element("script").unwrap();
    script.set_id("new-sample");
    let sep = if src.contains('?') { '&' } else { '?' };
    let url = if initial {
        src
    } else {
        format!(
            "{src}{sep}sample={}",
            (js_sys::Date::now() / 20000.).floor()
        )
    };
    script.set("src", url);
    let done = wasm_bindgen::closure::Closure::once_into_js(|e: web_sys::Event| {
        if let Some(script) = target(&e) {
            script.remove()
        }
    });
    // A script load completes with exactly one load or error event.
    for event in ["load", "error"] {
        let _ = script.add_event_listener_with_callback(event, done.unchecked_ref());
    }
    let _ = document().head().unwrap().append_child(&script);
}
pub fn mount() {
    let Some(region) = get("[data-activity]") else {
        return;
    };
    let Some(source) = activity_source() else {
        return;
    };
    let base = source.split("activity-data.js").next().unwrap().to_string();
    let panel = LocalSignal::new(Panel {
        key: region.attr("data-activity"),
        base,
        current: None,
        pending: 0,
    });
    plots(&region);
    on(&region, "click", move |e| {
        let Some(b) = target(&e).and_then(|t| t.parent("[data-stat-action]")) else {
            return;
        };
        let action = b.attr("data-stat-action");
        let v = b.attr("value");
        panel.with_mut(|p| p.change(&action, v.clone()));
        let selector = if action == "more" {
            "[data-stat-action=more]".into()
        } else {
            format!("[data-stat-action='{action}'][value='{v}']")
        };
        if let Some(next) = get(&selector) {
            next.focus_here()
        }
    });
    on(&region, "change", move |e| {
        if let Some(t) = target(&e).filter(|t| t.has_attribute("data-stat-year")) {
            let value = t.unchecked_into::<HtmlSelectElement>().value();
            panel.with_mut(|p| p.change("year", value));
            one("[data-stat-year]").focus_here();
        }
    });
    on(&region, "focusout", move |_| {
        soon(move || panel.with_mut(Panel::update))
    });
    on(&window(), "hashchange", move |_| {
        panel.with_mut(Panel::reveal)
    });
    on(&window(), "scheit-activity", move |e| {
        let Ok(payload) = js_sys::JSON::stringify(&e.unchecked_into::<CustomEvent>().detail())
        else {
            return;
        };
        if let Ok(data) = serde_json::from_str::<Activity>(&String::from(payload))
            && data.version == 1
            && data.github.validate().is_ok()
            && RANGES.iter().all(|(k, _)| data.windows.contains_key(*k))
            && chrono::DateTime::parse_from_rfc3339(&data.collected).is_ok()
        {
            panel.with_mut(|p| p.paint(data))
        }
    });
    let checked = LocalSignal::new(js_sys::Date::now());
    let refresh = move || {
        panel.with(Panel::sync);
        let now = js_sys::Date::now();
        if !document().hidden() && now - checked.get() >= 15000. {
            checked.set(now);
            request(false)
        }
    };
    on(&document(), "visibilitychange", move |_| refresh());
    on(&window(), "pageshow", move |_| refresh());
    let interval =
        wasm_bindgen::closure::Closure::wrap(Box::new(move || run(refresh)) as Box<dyn Fn()>);
    let _ = window().set_interval_with_callback_and_timeout_and_arguments_0(
        interval.as_ref().unchecked_ref(),
        if portable() { 20000 } else { 60000 },
    );
    let _ = interval.into_js_value();
    request(true)
}

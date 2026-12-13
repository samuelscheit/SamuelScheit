//! One native route tree, rendered by NVE's platform hosts.
mod experiments;
mod home;
mod inbox;
mod kit;
mod media;
mod projects;
mod reader;
mod stats;
use crate::{catalog::*, screen::*};
use kit::*;
use nativeview::{
    abi::{ColorRgba, FlexAlign, FlexJustify, SurfaceId},
    app::{ReactiveAppSpec, ReactiveSurfaceApp},
    interop::traits::{SizeClass, use_trait},
    reactive::LocalSignal,
    style::TypedStyle,
    tables::{
        StylePatchExt,
        tables::{AriaRole, CursorKind, FlexWrap, Overflow, OverflowWrap},
    },
    ui::ThemeProvider,
    view::{
        AnyView, AriaProps, KeyedRemount, Node, ReactiveSurface, ScrollProps, Text, TextView, View,
        component, view,
    },
};
use std::rc::Rc;
pub struct Spec;
pub type App = ReactiveSurfaceApp<Spec>;

impl ReactiveAppSpec for Spec {
    fn create_surface(id: SurfaceId) -> ReactiveSurface {
        ReactiveSurface::new(id, Root::new)
    }
}

#[derive(Clone, Copy)]
struct Navigation {
    page: LocalSignal<Route>,
    back: LocalSignal<Vec<Route>>,
    dark: LocalSignal<bool>,
    inbox: inbox::Desk,
    search: LocalSignal<search::Search>,
    stats: LocalSignal<crate::activity::Options>,
}
impl Navigation {
    fn go(self, r: Route) {
        self.inbox.panel.set(inbox::Panel::Closed);
        let current = self.page.peek();
        if current == r {
            return;
        }
        self.back.with_mut(|stack| stack.push(current));
        self.page.set(r)
    }
    fn previous(self) {
        if let Some(r) = self.back.with_mut(|s| s.pop()) {
            self.page.set(r)
        }
    }
}
#[derive(Clone)]
struct Ui {
    app: Rc<Portfolio>,
    state: Navigation,
    ink: Palette,
    width: SizeClass,
}
impl Ui {
    fn compact(&self) -> bool {
        self.width == SizeClass::Compact
    }
}
fn connect_links(app: Rc<Portfolio>, state: Navigation) {
    use nativeview::{
        app::{use_direct_event, use_direct_host},
        modules::linking::{EVENT_URL_RECEIVED, NV_MOD_LINKING_SERVICE_ID},
    };
    let host = use_direct_host();
    let drain = move || {
        if !host.is_bound() {
            return;
        }
        for url in nativeview::router::drain_pending_urls(Some(&host), None) {
            if let Some(route) = app.catalog.deep_link(&url) {
                state.go(route)
            }
        }
    };
    let on_bind = drain.clone();
    nativeview::reactive::create_effect(on_bind);
    use_direct_event(NV_MOD_LINKING_SERVICE_ID, EVENT_URL_RECEIVED, move |_| {
        drain()
    });
}
#[component]
fn Root() -> impl View {
    let app = Rc::new(Portfolio::embedded().expect("public data validated at build time"));
    let state = Navigation {
        page: LocalSignal::new(Route::Home),
        back: LocalSignal::new(Vec::new()),
        dark: LocalSignal::new(false),
        inbox: inbox::Desk::new(),
        search: LocalSignal::new(search::Search::default()),
        stats: LocalSignal::new(crate::activity::Options::new(&app.activity)),
    };
    connect_links(app.clone(), state);
    let launch = app.clone();
    let props = nativeview::app::use_host_props();
    nativeview::reactive::create_effect(move || {
        if let Some(path) = props.get_str("path") {
            state.go(launch.catalog.route(&path))
        }
        if let Some(value) = props.get_str("theme") {
            state.dark.set(value == "dark")
        }
    });
    let theme = move || {
        nativeview::ui::ThemeConfig::new(nativeview::ui::AppBrand::Default).resolve(
            if state.dark.get() {
                nativeview::ui::Appearance::DARK
            } else {
                nativeview::ui::Appearance::LIGHT
            },
        )
    };
    let body = KeyedRemount::new(
        move || {
            (
                state.page.get(),
                state.dark.get(),
                use_trait::<SizeClass>(),
                state.inbox.panel.get(),
            )
        },
        move |&(route, dark, width, panel)| {
            let ui = Ui {
                app: app.clone(),
                state,
                ink: Palette::new(dark),
                width,
            };
            if panel == inbox::Panel::Closed {
                app.view(route, &ui)
            } else {
                ui.inbox(panel)
            }
        },
    );
    view! { ThemeProvider(theme: theme) { {body} } }
}
impl Host for Ui {
    fn section(&self, app: &Portfolio, part: &Section<'_>) -> AnyView {
        match part {
            Section::Intro => any(self.hero()),
            Section::Featured => any(self.selected(&app.catalog)),
            Section::ActivitySummary => any(self.summary()),
            Section::Reading {
                heading,
                link,
                items,
            } => any(self.reading(heading, *link, items)),
            Section::About(chapters) => any(self.about(chapters)),
            Section::Archive => any(self.archive()),
            Section::Dashboard => any(self.dashboard()),
            Section::Story { project, next } => any(self.story(project, next)),
            Section::Post { article, next } => any(self.post(article, next)),
            Section::Missing => any(self.link("Back to Samuel Scheit", "/")),
        }
    }
    fn frame(&self, page: &Page<'_>, parts: Vec<AnyView>) -> AnyView {
        let compact = self.compact();
        let reader = page.article() || page.route == Route::About;
        let intro = (page.route == Route::Writing)
            .then(|| node(col(10.)).children((self.page_title("Writing."), self.body(WRITING))));
        let max_width = if reader { 812. } else { 1080. };
        let pad = match self.width {
            SizeClass::Compact => 20.,
            SizeClass::Medium => 32.,
            SizeClass::Expanded => 50.,
        };
        let page_style = col(if compact { 30. } else { 42. })
            .width_pct(100.)
            .max_width_px(max_width)
            .padding_xy(pad, if compact { 22. } else { 38. });
        let content = node(page_style).children((intro, parts, self.footer()));
        self.window(self.navigation(page), content, "page-scroll")
    }
}
impl Ui {
    /// Keep the route header outside the scroll view. The keyboard and bottom
    /// safe area overlap, so their effective inset must only be consumed once.
    fn window(&self, header: Node, content: Node, id: &'static str) -> AnyView {
        use nativeview::ui::KeyboardAvoidingView;
        use nativeview::view::{SafeArea, SafeAreaEdges};
        let scroll = node(
            col(0.)
                .flex_grow(1.)
                .flex_shrink(1.)
                .flex_basis_pct(0.)
                .min_height_px(0.)
                .width_pct(100.)
                .align_items(FlexAlign::Center)
                .overflow_y(Overflow::Auto),
        )
        .test_id(id)
        .with(ScrollProps::new())
        .child(content);
        let frame = KeyboardAvoidingView::new()
            .nv_style(
                col(0.)
                    .width_pct(100.)
                    .height_pct(100.)
                    .align_items(FlexAlign::Center),
            )
            .children((header, line(self.ink.line), scroll));
        any(SafeArea::new()
            .edges(SafeAreaEdges::TOP | SafeAreaEdges::HORIZONTAL)
            .nv_style(col(0.).width_pct(100.).height_pct(100.).bg(self.ink.paper))
            .child(frame))
    }
    fn navigation(&self, page: &Page<'_>) -> Node {
        let state = self.state;
        let c = self.ink;
        let compact = self.compact();
        let gap = if compact { 3. } else { 16. };
        let back = !state.back.with_untracked(Vec::is_empty);
        let mark = if back {
            icon("back", 22., c.blue)
        } else {
            let svg = nativeview_svg_macros::svg_picture!("media/brand/personal.svg");
            vector(svg, col(0.).width_px(26.).height_px(26.), Some(c.blue))
        };
        let start = tap(
            if back { "Go back" } else { "Home" },
            row(4.).padding(5.),
            mark,
            move || {
                if back {
                    state.previous()
                } else {
                    state.go(Route::Home)
                }
            },
        )
        .test_id(if compact && !back { "nav-home" } else { "back" });
        let nav = NAV
            .into_iter()
            .skip(usize::from(compact))
            .map(|(name, path)| {
                let active = name == page.nav;
                let s = col(5.).padding_xy(if compact { 3. } else { 8. }, 9.);
                let label = text(
                    name,
                    if compact { 13. } else { 15. },
                    if active { 650 } else { 480 },
                    if active { c.ink } else { c.mid },
                );
                let border = node(
                    col(0.)
                        .height_px(2.)
                        .bg(if active { c.blue } else { c.paper })
                        .border_radius(1.),
                );
                self.go(name, path, s, (label, border))
                    .test_id(format!("nav-{}", name.to_lowercase()))
            })
            .collect::<Vec<_>>();
        let inbox = tap(
            "Inbox",
            col(5.).padding_xy(if compact { 3. } else { 11. }, 9.),
            (
                text("Inbox", if compact { 13. } else { 15. }, 600, c.blue),
                node(col(0.).height_px(2.)),
            ),
            move || state.inbox.open(),
        )
        .test_id("inbox");
        let theme = tap(
            "Toggle theme",
            row(0.).padding(8.),
            icon(if state.dark.peek() { "sun" } else { "moon" }, 19., c.ink),
            move || state.dark.set(!state.dark.peek()),
        )
        .test_id("theme");
        let email =
            (!compact).then(|| self.link("Get in touch", &format!("mailto:{}", crate::MAIL)));
        let bar = node(spread().max_width_px(1080.).width_pct(100.).padding_xy(
            if compact { 11. } else { 34. },
            if compact { 7. } else { 13. },
        ))
        .children((
            start,
            node(row(gap)).children((nav, inbox)),
            node(row(14.)).children((theme, email)),
        ));
        node(col(0.).width_pct(100.).align_items(FlexAlign::Center)).child(bar)
    }
    fn footer(&self) -> Node {
        node(col(14.).padding_y(20.)).children((
            line(self.ink.line),
            self.section_title(SIGN_OFF),
            self.body(CONTACT),
            self.link(crate::MAIL, &format!("mailto:{}", crate::MAIL)),
        ))
    }
}
#[cfg(test)]
mod tests;

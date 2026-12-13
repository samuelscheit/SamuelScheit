//! One NativeView route tree, rendered by NVE's native hosts and Web SSR + hydration.
mod experiments;
mod home;
#[cfg(feature = "inbox")]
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
    reactive::LocalSignal,
    style::TypedStyle,
    tables::{
        StylePatchExt,
        media::MediaQuery,
        tables::{AriaRole, CursorKind, Display, FlexWrap, Overflow, OverflowWrap},
    },
    ui::ThemeProvider,
    view::{
        AnyView, AriaProps, KeyedRemount, Node, ReactiveSurface, ScrollProps, Text, TextView, View,
        component, view,
    },
};
use std::rc::Rc;

#[cfg(feature = "web")]
pub fn register_web_systems(registry: &mut nativeview::web::WebTableRegistry) {
    nativeview::modules::web_html_web::register_web_html_systems(registry);
    nativeview_accessibility_web::register_accessibility_web_tables(registry);
    nativeview_linking_web::register_linking_web_tables(registry);
    nativeview_video_web::register_video_web_tables(registry);
    registry.register(nativeview_image_web::ImageWebSystem);
    registry.register(nativeview_svg_web::SvgWebSystem);
    registry.register(nativeview::modules::button_web::ButtonWebSystem);
    registry.register(nativeview::modules::button_web::PressableWebSystem);
    registry.register(nativeview::modules::text_input_web::TextInputWebSystem::new());
    registry.register(nativeview::modules::slider_web::SliderWebSystem::new());
}

#[cfg(feature = "web")]
pub fn ssr_store(route: Route, dark: bool) -> nativeview::store::NodeStore {
    ReactiveSurface::render_to_store(move || root_view(route, dark))
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = "__nvLoadChunk")]
    fn nv_load_chunk(name: &str) -> js_sys::Promise;
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn route_chunk(r: Route) -> Option<&'static str> {
    match r {
        Route::Projects => Some("projects"),
        Route::Activity => Some("stats"),
        Route::About | Route::Story(_) | Route::Post(_) => Some("reader"),
        Route::Home | Route::Writing | Route::Missing => None,
    }
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn nv_start() {
    use nativeview::backends::web_runtime::{
        DEFAULT_SURFACE_ID, MountMode, SurfaceRuntimeHooks, WebAppSession,
        start_surface_app_with_mode,
    };
    let hooks = SurfaceRuntimeHooks {
        on_pre_boot_session: Some(Box::new(|session, _should_hydrate| {
            session
                .backend_mut()
                .set_css_class_naming(nativeview::web::CssClassNaming::Compact);
        })),
        on_boot_ready: Some(Box::new(|_session, window, _should_hydrate| {
            // Remove SSR dark-mode overrides once Frame 0 has hydrated live theme styles.
            if let Some(doc) = window.document()
                && let Ok(Some(el)) = doc.query_selector("style[data-nv-appearance]")
            {
                el.remove();
            }
            Ok(())
        })),
        ..Default::default()
    };
    let _ = start_surface_app_with_mode(
        "app",
        DEFAULT_SURFACE_ID,
        nativeview::web::PAGE_MOUNT_ID,
        None,
        true,
        MountMode::Standalone,
        move |sid, backend, vp| {
            WebAppSession::new_reactive(
                sid,
                nativeview::app::ReactiveRuntimeApp::from_view(sid, Root::new),
                register_web_systems,
                backend,
                vp,
            )
        },
        hooks,
    );
}
pub struct Spec;
pub type App = ReactiveSurfaceApp<Spec>;

impl ReactiveAppSpec for Spec {
    fn create_surface(id: SurfaceId) -> ReactiveSurface {
        ReactiveSurface::new(id, Root::new)
    }
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
use nativeview::reactive::{SharedSignal, StoredValue, use_shared_signal};

#[derive(Clone, Copy)]
struct Navigation {
    page: LocalSignal<Route>,
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    page_bridge: StoredValue<SharedSignal<Route>>,
    back: LocalSignal<Vec<Route>>,
    dark: LocalSignal<bool>,
    #[cfg(feature = "inbox")]
    inbox: inbox::Desk,
    search: LocalSignal<search::Search>,
    stats: LocalSignal<crate::activity::Options>,
}
impl Navigation {
    fn set_route(self, r: Route, push_back: bool) {
        let current = self.page.peek();
        if current == r {
            return;
        }
        if push_back {
            self.back.with_mut(|stack| stack.push(current));
        }
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        if let Some(chunk) = route_chunk(r) {
            use wasm_bindgen::{JsValue, closure::Closure};
            let shared = self.page_bridge.with(Clone::clone);
            let cb = Closure::once(move |_: JsValue| {
                shared.set(r);
            });
            let _ = nv_load_chunk(chunk).then(&cb);
            cb.forget();
            return;
        }
        self.page.set(r);
    }
    fn go(self, r: Route) {
        #[cfg(feature = "inbox")]
        self.inbox.panel.set(inbox::Panel::Closed);
        self.set_route(r, true)
    }
    fn previous(self) {
        if let Some(r) = self.back.with_mut(|s| s.pop()) {
            self.set_route(r, false)
        }
    }
}
#[derive(Clone)]
struct Ui {
    app: Rc<Portfolio>,
    state: Navigation,
    ink: Palette,
}
#[cfg(feature = "native")]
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
#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn browser_initial(app: &Portfolio) -> (Route, bool) {
    let Some(win) = web_sys::window() else {
        return (Route::Home, false);
    };
    let path = win.location().pathname().unwrap_or_else(|_| "/".into());
    let route = app.catalog.route(&path);
    let dark = win
        .document()
        .and_then(|d| d.document_element())
        .and_then(|el| el.get_attribute("data-theme"))
        .is_some_and(|v| v == "dark");
    (route, dark)
}
#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn connect_browser(app: Rc<Portfolio>, state: Navigation) {
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    let Some(win) = web_sys::window() else {
        return;
    };
    let app_sync = app.clone();
    let win_sync = win.clone();
    nativeview::reactive::create_effect(move || {
        let route = state.page.get();
        let page = app_sync.catalog.page(route);
        let path = app_sync.catalog.path(route);
        if let Some(doc) = win_sync.document() {
            let title = if page.title == crate::AUTHOR {
                crate::AUTHOR.to_owned()
            } else {
                format!("{} · {}", page.title, crate::AUTHOR)
            };
            doc.set_title(&title);
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("lang", page.lang);
            }
        }
        let current = win_sync.location().pathname().unwrap_or_default();
        if current != path
            && win_sync.location().protocol().as_deref() != Ok("file:")
            && let Ok(h) = win_sync.history()
        {
            let _ = h.push_state_with_url(&JsValue::NULL, "", Some(path));
        }
    });
    let win_theme = win.clone();
    nativeview::reactive::create_effect(move || {
        let dark = state.dark.get();
        let value = if dark { "dark" } else { "light" };
        if let Some(root) = win_theme.document().and_then(|d| d.document_element()) {
            let _ = root.set_attribute("data-theme", value);
            let _ = root.set_attribute("data-nv-appearance", value);
        }
        if let Ok(Some(storage)) = win_theme.local_storage() {
            let _ = storage.set_item("scheit.theme", value);
        }
    });
    let shared_for_effect = state.page_bridge.with(Clone::clone);
    let shared_handle = use_shared_signal(&shared_for_effect);
    nativeview::reactive::create_effect(move || {
        let r = shared_handle.get();
        if state.page.peek() != r {
            state.page.set(r);
        }
    });
    let app_pop = app.clone();
    let win_pop = win.clone();
    let page_shared = state.page_bridge.with(Clone::clone);
    let cb = Closure::wrap(Box::new(move |_e: web_sys::Event| {
        let path = win_pop.location().pathname().unwrap_or_else(|_| "/".into());
        let r = app_pop.catalog.route(&path);
        if let Some(chunk) = route_chunk(r) {
            let s = page_shared.clone();
            let done = Closure::once(move |_: JsValue| {
                s.set(r);
            });
            let _ = nv_load_chunk(chunk).then(&done);
            done.forget();
        } else {
            page_shared.set(r);
        }
    }) as Box<dyn FnMut(web_sys::Event)>);
    let _ = win.add_event_listener_with_callback("popstate", cb.as_ref().unchecked_ref());
    cb.forget();
}
fn root_view(initial_route: Route, initial_dark: bool) -> impl View {
    let app = Rc::new(Portfolio::embedded().expect("public data validated at build time"));
    let state = Navigation {
        page: LocalSignal::new(initial_route),
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        page_bridge: StoredValue::new(SharedSignal::new(initial_route)),
        back: LocalSignal::new(Vec::new()),
        dark: LocalSignal::new(initial_dark),
        #[cfg(feature = "inbox")]
        inbox: inbox::Desk::new(),
        search: LocalSignal::new(search::Search::default()),
        stats: LocalSignal::new(crate::activity::Options::new(&app.activity)),
    };
    #[cfg(feature = "native")]
    {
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
    }
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    connect_browser(app.clone(), state);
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
            #[cfg(feature = "inbox")]
            let panel = state.inbox.panel.get();
            #[cfg(not(feature = "inbox"))]
            let panel = ();
            (state.page.get(), state.dark.get(), panel)
        },
        move |&(route, dark, _panel)| {
            let ui = Ui {
                app: app.clone(),
                state,
                ink: Palette::new(dark),
            };
            #[cfg(feature = "inbox")]
            if _panel != inbox::Panel::Closed {
                return ui.inbox(_panel);
            }
            app.view(route, &ui)
        },
    );
    view! { ThemeProvider(theme: theme) { {body} } }
}
#[component]
fn Root() -> impl View {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    let (route, dark) = {
        let app = Portfolio::embedded().expect("public data validated at build time");
        browser_initial(&app)
    };
    #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
    let (route, dark) = (Route::Home, false);
    root_view(route, dark)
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
        let intro = (page.route == Route::Writing)
            .then(|| node(col(10.)).children((self.page_title("Writing."), self.body(WRITING))));
        let max_width = if page.route == Route::About {
            812.
        } else {
            1120.
        };
        let page_style = col(58.)
            .width_pct(100.)
            .max_width_px(max_width)
            .padding_xy(48., 28.)
            .at_with(MediaQuery::medium(), |m| m.padding_x(32.))
            .at_with(MediaQuery::compact(), |m| m.gap(36.).padding_xy(20., 20.));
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
            .children((header, scroll));
        any(SafeArea::new()
            .edges(SafeAreaEdges::TOP | SafeAreaEdges::HORIZONTAL)
            .nv_style(col(0.).width_pct(100.).height_pct(100.).bg(self.ink.paper))
            .child(frame))
    }
    fn navigation(&self, page: &Page<'_>) -> Node {
        let state = self.state;
        let c = self.ink;
        let back = !state.back.with_untracked(Vec::is_empty);
        let mark = if back {
            icon("back", 22., c.blue)
        } else {
            let svg = nativeview_svg_macros::svg_picture!("media/brand/personal.svg");
            vector(
                svg,
                col(0.)
                    .width_px(39.)
                    .height_px(39.)
                    .at_with(MediaQuery::compact(), |m| m.width_px(28.).height_px(28.)),
                Some(c.blue),
            )
        };
        let start = tap(
            if back { "Go back" } else { "Home" },
            row(0.)
                .width_px(45.)
                .height_px(45.)
                .justify_content(FlexJustify::Center)
                .transition_transform()
                .duration_ms(400)
                .on_hover_with(|h| h.rotate(-8.)),
            mark,
            move || {
                if back {
                    state.previous()
                } else {
                    state.go(Route::Home)
                }
            },
        )
        .test_id(if back { "back" } else { "nav-home" });
        let nav = NAV
            .into_iter()
            .enumerate()
            .map(|(i, (name, path))| {
                let active = name == page.nav;
                let mut s = col(6.)
                    .padding_xy(2., 10.)
                    .at_with(MediaQuery::compact(), |m| m.padding_x(4.))
                    .transition_colors()
                    .duration_ms(150);
                if i == 0 {
                    s = s.show_on(MediaQuery::not_compact());
                }
                let label = responsive_text(
                    name,
                    15.,
                    14.,
                    if active { 620 } else { 500 },
                    if active { c.ink } else { c.mid },
                );
                let border = node(
                    col(0.)
                        .height_px(2.)
                        .bg(if active {
                            c.ink
                        } else {
                            ColorRgba::TRANSPARENT
                        })
                        .border_radius(2.),
                );
                self.go(name, path, s, (label, border)).test_id(if i == 0 {
                    "nav-home-link".to_owned()
                } else {
                    format!("nav-{}", name.to_lowercase())
                })
            })
            .collect::<Vec<_>>();
        #[cfg(all(feature = "inbox", not(feature = "web")))]
        let inbox = Some(
            tap(
                "Inbox",
                col(6.)
                    .padding_xy(2., 10.)
                    .at_with(MediaQuery::compact(), |m| m.padding_x(4.)),
                (
                    responsive_text("Inbox", 15., 14., 600, c.blue),
                    node(col(0.).height_px(2.)),
                ),
                move || state.inbox.open(),
            )
            .test_id("inbox"),
        );
        #[cfg(not(all(feature = "inbox", not(feature = "web"))))]
        let inbox: Option<Node> = None;
        let dark = state.dark.peek();
        let theme = tap(
            "Toggle theme",
            row(0.)
                .width_px(40.)
                .height_px(40.)
                .justify_content(FlexJustify::Center)
                .border_radius(20.)
                .transition_colors()
                .duration_ms(150)
                .on_hover_with(move |h| h.bg(c.surface))
                .on_active_with(|a| a.scale_xy(0.92, 0.92)),
            (
                icon_with(
                    "moon",
                    19.,
                    c.mid,
                    col(0.).display(if dark { Display::None } else { Display::Block }),
                ),
                icon_with(
                    "sun",
                    19.,
                    c.mid,
                    col(0.).display(if dark { Display::Block } else { Display::None }),
                ),
            ),
            move || state.dark.set(!state.dark.peek()),
        )
        .test_id("theme");
        let email = node(row(0.).show_on(MediaQuery::not_compact()))
            .child(self.pill_link("Get in touch", &format!("mailto:{}", crate::MAIL)));
        let left_group = node(row(44.).at_with(MediaQuery::compact(), |m| m.gap(10.))).children((
            start,
            node(row(34.).at_with(MediaQuery::compact(), |m| m.gap(8.))).children((nav, inbox)),
        ));
        let bar = node(
            spread()
                .max_width_px(1120.)
                .width_pct(100.)
                .height_px(94.)
                .padding_x(48.)
                .at_with(MediaQuery::medium(), |m| m.padding_x(32.))
                .at_with(MediaQuery::compact(), |m| m.height_px(60.).padding_x(16.)),
        )
        .children((left_group, node(row(16.)).children((theme, email))));
        node(col(0.).width_pct(100.).align_items(FlexAlign::Center)).child(bar)
    }
    fn footer(&self) -> Node {
        node(col(18.).padding_y(36.)).children((
            line(self.ink.line),
            node(col(14.).padding_top(24.)).children((
                self.section_title(SIGN_OFF),
                self.body(CONTACT),
                node(row(0.).padding_top(6.))
                    .child(self.pill_link(crate::MAIL, &format!("mailto:{}", crate::MAIL))),
            )),
        ))
    }
}
#[cfg(all(test, feature = "native", feature = "inbox"))]
mod tests;

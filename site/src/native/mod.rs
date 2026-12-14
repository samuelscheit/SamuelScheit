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
    router::{Navigator, Outlet, QueryParams, RetentionPolicy, Routable, RouterProvider},
    style::TypedStyle,
    tables::{
        StylePatchExt,
        media::MediaQuery,
        tables::{AriaRole, CursorKind, Display, FlexWrap, Overflow, OverflowWrap},
    },
    ui::ThemeProvider,
    view::{
        AnyView, AriaProps, KeyedRemount, Node, ReactiveSurface, ScrollProps, Show, Text, TextView,
        View, component, view,
    },
};
use std::rc::Rc;

#[cfg(any(feature = "web", feature = "browser"))]
pub fn register_web_systems(registry: &mut nativeview::web::WebTableRegistry) {
    nativeview::web::register_default_web_systems(registry);
    nativeview_video_web::register_video_web_tables(registry);
}

#[cfg(feature = "web")]
pub fn ssr_store(route: Route, dark: bool) -> nativeview::store::NodeStore {
    ReactiveSurface::render_to_store(move || root_view(route, dark, true))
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

fn shared_catalog() -> &'static Catalog {
    static CATALOG: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| Catalog::embedded().expect("public data validated at build time"))
}
impl Routable for Route {
    fn parse_path(path: &str, _query: &QueryParams) -> Option<Self> {
        Some(shared_catalog().route(path))
    }
    fn to_path(&self) -> String {
        shared_catalog().path(*self).to_owned()
    }
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
#[derive(Clone, Copy, PartialEq, Eq)]
enum NavCommand {
    Push(Route, u64),
    PopState(u64),
}

#[derive(Clone, Copy)]
struct Navigation {
    nav: Navigator<Route>,
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    nav_cmd: StoredValue<SharedSignal<Option<NavCommand>>>,
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    nav_seq: StoredValue<std::cell::Cell<u64>>,
    menu_open: LocalSignal<bool>,
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    menu_close_tick: StoredValue<SharedSignal<u64>>,
    dark: LocalSignal<bool>,
    #[cfg(feature = "inbox")]
    inbox: inbox::Desk,
    search: LocalSignal<search::Search>,
    stats: LocalSignal<crate::activity::Options>,
}
impl Navigation {
    fn go(self, r: Route) {
        #[cfg(feature = "inbox")]
        self.inbox.panel.set(inbox::Panel::Closed);
        self.menu_open.set(false);
        if nativeview::reactive::untrack(|| self.nav.current_route()) == r {
            return;
        }
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        if let Some(chunk) = route_chunk(r) {
            use wasm_bindgen::{JsValue, closure::Closure};
            let shared = self.nav_cmd.with(Clone::clone);
            let seq = self.nav_seq.with(|c| {
                let next = c.get().wrapping_add(1).max(1);
                c.set(next);
                next
            });
            let cb = Closure::once(move |_: JsValue| {
                shared.set(Some(NavCommand::Push(r, seq)));
            });
            let _ = nv_load_chunk(chunk).then(&cb);
            cb.forget();
            return;
        }
        let _ = self.nav.push(r);
    }
    fn previous(self) {
        self.menu_open.set(false);
        let _ = self.nav.pop();
    }
    fn can_go_back(self) -> bool {
        nativeview::reactive::untrack(|| self.nav.can_go_back())
    }
}
#[derive(Clone)]
struct Ui {
    app: Rc<Portfolio>,
    state: Navigation,
    ink: Palette,
    web_shell: bool,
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
        let route = state.nav.current_route();
        let page = app_sync.catalog.page(route);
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
    let cmd_for_effect = state.nav_cmd.with(Clone::clone);
    let cmd_handle = use_shared_signal(&cmd_for_effect);
    nativeview::reactive::create_effect(move || {
        let Some(cmd) = cmd_handle.get() else {
            return;
        };
        match cmd {
            NavCommand::Push(r, _) => {
                let _ = state.nav.push(r);
            }
            NavCommand::PopState(_) => {
                let _ = state.nav.handle_popstate();
            }
        }
    });
    let app_pop = app.clone();
    let win_pop = win.clone();
    let cmd_shared = state.nav_cmd.with(Clone::clone);
    let pop_seq = Rc::new(std::cell::Cell::new(0u64));
    let cb = Closure::wrap(Box::new(move |_e: web_sys::Event| {
        let path = win_pop.location().pathname().unwrap_or_else(|_| "/".into());
        let r = app_pop.catalog.route(&path);
        let seq = pop_seq.get().wrapping_add(1).max(1);
        pop_seq.set(seq);
        if let Some(chunk) = route_chunk(r) {
            let s = cmd_shared.clone();
            let done = Closure::once(move |_: JsValue| {
                s.set(Some(NavCommand::PopState(seq)));
            });
            let _ = nv_load_chunk(chunk).then(&done);
            done.forget();
        } else {
            cmd_shared.set(Some(NavCommand::PopState(seq)));
        }
    }) as Box<dyn FnMut(web_sys::Event)>);
    let _ = win.add_event_listener_with_callback("popstate", cb.as_ref().unchecked_ref());
    cb.forget();
    let close_shared = state.menu_close_tick.with(Clone::clone);
    let close_handle = use_shared_signal(&close_shared);
    nativeview::reactive::create_effect(move || {
        if close_handle.get() > 0 {
            state.menu_open.set(false);
        }
    });
    let esc_cb = Closure::wrap(Box::new(move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            let next = close_shared.get().wrapping_add(1);
            close_shared.set(next);
        }
    }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
    let _ = win.add_event_listener_with_callback("keydown", esc_cb.as_ref().unchecked_ref());
    esc_cb.forget();
}
#[derive(Clone, Copy)]
struct ShellSignals {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    nav_cmd: StoredValue<SharedSignal<Option<NavCommand>>>,
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    nav_seq: StoredValue<std::cell::Cell<u64>>,
    menu_open: LocalSignal<bool>,
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    menu_close_tick: StoredValue<SharedSignal<u64>>,
    dark: LocalSignal<bool>,
    #[cfg(feature = "inbox")]
    inbox: inbox::Desk,
    search: LocalSignal<search::Search>,
    stats: LocalSignal<crate::activity::Options>,
}
impl ShellSignals {
    fn into_navigation(self, nav: Navigator<Route>) -> Navigation {
        Navigation {
            nav,
            #[cfg(all(feature = "browser", target_arch = "wasm32"))]
            nav_cmd: self.nav_cmd,
            #[cfg(all(feature = "browser", target_arch = "wasm32"))]
            nav_seq: self.nav_seq,
            menu_open: self.menu_open,
            #[cfg(all(feature = "browser", target_arch = "wasm32"))]
            menu_close_tick: self.menu_close_tick,
            dark: self.dark,
            #[cfg(feature = "inbox")]
            inbox: self.inbox,
            search: self.search,
            stats: self.stats,
        }
    }
}
struct RouterShell {
    app: Rc<Portfolio>,
    signals: ShellSignals,
    web_shell: bool,
}
impl View for RouterShell {
    fn mount(
        self,
        cx: &mut nativeview::view::MountCx<'_>,
        target: &mut nativeview::view::ChildTarget<'_>,
    ) {
        let nav = nativeview::router::use_router::<Route>();
        let state = self.signals.into_navigation(nav);
        #[cfg(feature = "native")]
        {
            connect_links(self.app.clone(), state);
            let launch = self.app.clone();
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
        connect_browser(self.app.clone(), state);
        #[cfg(feature = "inbox")]
        {
            let app = self.app;
            let web_shell = self.web_shell;
            let body = KeyedRemount::new(
                move || state.inbox.panel.get(),
                move |&panel| {
                    if panel != inbox::Panel::Closed {
                        let app_inner = app.clone();
                        return any(KeyedRemount::new(
                            move || state.dark.get(),
                            move |&dark| {
                                let ui = Ui {
                                    app: app_inner.clone(),
                                    state,
                                    ink: Palette::new(dark),
                                    web_shell,
                                };
                                ui.inbox(panel)
                            },
                        ));
                    }
                    any(Outlet::new())
                },
            );
            body.mount(cx, target);
        }
        #[cfg(not(feature = "inbox"))]
        {
            let _ = (&state, &self.app, self.web_shell);
            Outlet::new().mount(cx, target);
        }
    }
}
fn root_view(initial_route: Route, initial_dark: bool, web_shell: bool) -> impl View {
    let app = Rc::new(Portfolio::embedded().expect("public data validated at build time"));
    let signals = ShellSignals {
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        nav_cmd: StoredValue::new(SharedSignal::new(None)),
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        nav_seq: StoredValue::new(std::cell::Cell::new(0)),
        menu_open: LocalSignal::new(false),
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        menu_close_tick: StoredValue::new(SharedSignal::new(0)),
        dark: LocalSignal::new(initial_dark),
        #[cfg(feature = "inbox")]
        inbox: inbox::Desk::new(),
        search: LocalSignal::new(search::Search::default()),
        stats: LocalSignal::new(crate::activity::Options::new(&app.activity)),
    };
    let theme = move || {
        nativeview::ui::ThemeConfig::new(nativeview::ui::AppBrand::Default).resolve(
            if signals.dark.get() {
                nativeview::ui::Appearance::DARK
            } else {
                nativeview::ui::Appearance::LIGHT
            },
        )
    };
    let app_for_route = app.clone();
    let mut router = RouterProvider::new(initial_route, move |&route| {
        let nav = nativeview::router::use_router::<Route>();
        let state = signals.into_navigation(nav);
        let app_inner = app_for_route.clone();
        KeyedRemount::new(
            move || state.dark.get(),
            move |&dark| {
                let ui = Ui {
                    app: app_inner.clone(),
                    state,
                    ink: Palette::new(dark),
                    web_shell,
                };
                app_inner.view(route, &ui)
            },
        )
    })
    .child(RouterShell {
        app,
        signals,
        web_shell,
    });
    if web_shell {
        router = router.retention(RetentionPolicy::Unmount);
    }
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    if web_sys::window().is_some_and(|w| w.location().protocol().as_deref() != Ok("file:"))
        && let Ok(backend) = nativeview::router::BrowserHistoryBackend::new()
    {
        router = router.with_history(nativeview::router::WebHistoryAdapter::new("", backend));
    }
    view! { ThemeProvider(theme: theme) { {router} } }
}
#[component]
fn Root() -> impl View {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    let (route, dark, web_shell) = {
        let app = Portfolio::embedded().expect("public data validated at build time");
        let (route, dark) = browser_initial(&app);
        (route, dark, true)
    };
    #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
    let (route, dark, web_shell) = (Route::Home, false, false);
    root_view(route, dark, web_shell)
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
            Section::Missing => any(node(col(20.)).children((
                self.page_title("Page not found."),
                self.link("Back to Samuel Scheit", "/"),
            ))),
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
        let monogram = || {
            let svg = nativeview_svg_macros::svg_picture!("media/brand/personal.svg");
            vector(
                svg,
                col(0.)
                    .width_px(39.)
                    .height_px(39.)
                    .at_with(MediaQuery::compact(), |m| m.width_px(32.).height_px(32.))
                    .transition_transform()
                    .duration_ms(450)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_group_hover_with(|h| h.rotate(45.)),
                Some(c.blue),
            )
        };
        let start = if self.web_shell {
            self.go(
                "Samuel Scheit, home",
                "/",
                row(0.)
                    .width_px(45.)
                    .height_px(45.)
                    .justify_content(FlexJustify::Center)
                    .group(),
                monogram(),
            )
            .test_id("nav-home")
        } else {
            let back = state.can_go_back();
            let mark = if back {
                icon("back", 22., c.blue)
            } else {
                monogram()
            };
            tap(
                if back { "Go back" } else { "Home" },
                row(0.)
                    .width_px(45.)
                    .height_px(45.)
                    .justify_content(FlexJustify::Center)
                    .group(),
                mark,
                move || {
                    if back {
                        state.previous()
                    } else {
                        state.go(Route::Home)
                    }
                },
            )
            .test_id(if back { "back" } else { "nav-home" })
        };
        let nav = NAV
            .into_iter()
            .enumerate()
            .map(|(i, (name, path))| {
                let active = name == page.nav;
                let mut s = col(6.)
                    .padding_xy(2., 10.)
                    .at_with(MediaQuery::compact(), |m| m.padding_x(4.))
                    .group();
                if i == 0 {
                    s = s.show_on(MediaQuery::not_compact());
                }
                let label = Text(name.to_owned()).style(
                    responsive_style(
                        15.,
                        14.,
                        if active { 620 } else { 500 },
                        if active { c.ink } else { c.mid },
                    )
                    .transition_colors()
                    .duration_ms(150)
                    .on_group_hover_with(move |h| h.text_color(c.blue)),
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
                .text_color(c.mid)
                .transition_all()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_hover_with(move |h| h.bg(c.surface).text_color(c.ink))
                .on_active_with(|a| a.scale_xy(0.96, 0.96)),
            (
                icon_inherit_with(
                    "moon",
                    19.,
                    col(0.).display(if dark { Display::None } else { Display::Block }),
                ),
                icon_inherit_with(
                    "sun",
                    19.,
                    col(0.).display(if dark { Display::Block } else { Display::None }),
                ),
            ),
            move || state.dark.set(!state.dark.peek()),
        )
        .test_id("theme");
        let email = node(row(0.).show_on(MediaQuery::not_compact()))
            .child(self.pill_link("Get in touch", &format!("mailto:{}", crate::MAIL)));
        let compact_email = self.web_shell.then(|| {
            let hover_bg = mix(c.ink, c.paper, 0.86);
            let compact_pill = self.go(
                "Get in touch",
                &format!("mailto:{}", crate::MAIL),
                row(7.)
                    .padding_xy(14., 10.)
                    .min_height_px(38.)
                    .border_radius(50.)
                    .bg(c.ink)
                    .text_color(c.paper)
                    .group()
                    .transition_all()
                    .duration_ms(180)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_hover_with(move |h| h.bg(hover_bg))
                    .on_active_with(|a| a.scale_xy(0.96, 0.96)),
                (
                    text("Get in touch", 13., 560, c.paper),
                    node(
                        row(0.)
                            .text_color(c.paper)
                            .transition_transform()
                            .duration_ms(180)
                            .ease_cubic_bezier(0.2, 0., 0., 1.)
                            .on_group_hover_with(|h| h.translate(1.5, -1.5)),
                    )
                    .child(icon_inherit("external", 14.)),
                ),
            );
            node(row(0.).show_on(MediaQuery::compact())).child(compact_pill)
        });
        let mobile_toggle = self.web_shell.then(|| {
            let open_icon = Show::new(
                move || state.menu_open.get(),
                move || icon_inherit("close", 21.),
            );
            let closed_icon = Show::new(
                move || !state.menu_open.get(),
                move || icon_inherit("menu", 21.),
            );
            tap(
                "Menu",
                row(0.)
                    .width_px(40.)
                    .height_px(40.)
                    .justify_content(FlexJustify::Center)
                    .border_radius(20.)
                    .text_color(c.mid)
                    .show_on(MediaQuery::compact())
                    .transition_all()
                    .duration_ms(150)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_hover_with(move |h| h.bg(c.surface).text_color(c.ink))
                    .on_active_with(|a| a.scale_xy(0.96, 0.96)),
                (open_icon, closed_icon),
                move || state.menu_open.set(!state.menu_open.peek()),
            )
            .test_id("mobile-menu")
        });
        let nav_row_style = if self.web_shell {
            row(34.).show_on(MediaQuery::not_compact())
        } else {
            row(34.).at_with(MediaQuery::compact(), |m| m.gap(8.))
        };
        let left_group = node(row(44.).at_with(MediaQuery::compact(), |m| m.gap(10.)))
            .children((start, node(nav_row_style).children((nav, inbox))));
        let actions = node(row(16.).at_with(MediaQuery::compact(), |m| m.gap(7.))).children((
            theme,
            email,
            compact_email,
            mobile_toggle,
        ));
        let bar = node(
            spread()
                .max_width_px(1120.)
                .width_pct(100.)
                .height_px(94.)
                .padding_x(48.)
                .at_with(MediaQuery::medium(), |m| m.padding_x(32.))
                .at_with(MediaQuery::compact(), |m| m.height_px(72.).padding_x(18.)),
        )
        .children((left_group, actions));
        let drawer = self.web_shell.then(|| {
            let ui = self.clone();
            let active_nav = page.nav.to_owned();
            Show::new(
                move || state.menu_open.get(),
                move || {
                    let items = NAV
                        .into_iter()
                        .enumerate()
                        .map(|(i, (name, path))| {
                            let active = name == active_nav;
                            let link = ui.go(
                                name,
                                path,
                                row(0.)
                                    .width_pct(100.)
                                    .min_height_px(48.)
                                    .padding_xy(5., 13.)
                                    .group(),
                                Text(name.to_owned()).style(
                                    style(
                                        15.,
                                        if active { 620 } else { 500 },
                                        if active { c.blue } else { c.mid },
                                    )
                                    .transition_colors()
                                    .duration_ms(150)
                                    .on_group_hover_with(move |h| h.text_color(c.blue)),
                                ),
                            );
                            if i == 0 {
                                node(col(0.).width_pct(100.)).child(link)
                            } else {
                                node(col(0.).width_pct(100.)).children((line(c.line), link))
                            }
                        })
                        .collect::<Vec<_>>();
                    node(
                        col(0.)
                            .width_pct(100.)
                            .padding_x(18.)
                            .padding_bottom(10.)
                            .show_on(MediaQuery::compact()),
                    )
                    .child(
                        node(
                            col(0.)
                                .width_pct(100.)
                                .padding_xy(16., 8.)
                                .bg(c.paper)
                                .border(1., c.line)
                                .border_radius(15.)
                                .box_shadows([nativeview::tables::tables::BoxShadow {
                                    offset_x: 0.,
                                    offset_y: 10.,
                                    blur_radius: 22.,
                                    spread_radius: 0.,
                                    color: rgba(0x111111, 34).into(),
                                    inset: false,
                                }]),
                        )
                        .children(items),
                    )
                },
            )
        });
        node(col(0.).width_pct(100.).align_items(FlexAlign::Center)).children((bar, drawer))
    }
    fn footer(&self) -> Node {
        let c = self.ink;
        let sign_off_heading = Text(SIGN_OFF.to_owned())
            .style(
                responsive_style(48., 31., 580, c.ink)
                    .letter_spacing(-48. * 0.064)
                    .at_with(MediaQuery::compact(), |m| m.letter_spacing(-31. * 0.064)),
            )
            .aria(AriaProps::new().role(AriaRole::Heading).level(2u8));
        let email_link = self.go(
            crate::MAIL,
            &format!("mailto:{}", crate::MAIL),
            row(6.).padding_y(4.).group(),
            (
                text(crate::MAIL, 17., 500, c.blue),
                node(
                    row(0.)
                        .text_color(c.blue)
                        .transition_transform()
                        .duration_ms(180)
                        .ease_cubic_bezier(0.2, 0., 0., 1.)
                        .on_group_hover_with(|h| h.translate(1.5, -1.5)),
                )
                .child(icon_inherit("external", 17.)),
            ),
        );
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        let copy_btn = {
            let copied_shared = SharedSignal::new(false);
            let copied_sig = use_shared_signal(&copied_shared);
            let copied_for_check = copied_sig.clone();
            let copied_for_copy = copied_sig;
            let check_icon = Show::new(
                move || copied_for_check.get(),
                move || icon_inherit("check", 16.),
            );
            let copy_icon = Show::new(
                move || !copied_for_copy.get(),
                move || icon_inherit("copy", 16.),
            );
            let shared_click = copied_shared.clone();
            tap(
                "Copy email address",
                row(0.)
                    .width_px(34.)
                    .height_px(34.)
                    .border_radius(17.)
                    .justify_content(FlexJustify::Center)
                    .text_color(c.muted)
                    .transition_all()
                    .duration_ms(150)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_hover_with(move |h| h.bg(c.surface).text_color(c.ink))
                    .on_active_with(|a| a.scale_xy(0.96, 0.96)),
                (check_icon, copy_icon),
                move || {
                    use wasm_bindgen::{JsCast, closure::Closure};
                    if let Some(win) = web_sys::window() {
                        let _ = win.navigator().clipboard().write_text(crate::MAIL);
                        shared_click.set(true);
                        let reset = shared_click.clone();
                        let cb = Closure::once(move || {
                            reset.set(false);
                        });
                        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                            cb.as_ref().unchecked_ref(),
                            1700,
                        );
                        cb.forget();
                    }
                },
            )
            .test_id("copy-email")
        };
        #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
        let copy_btn = {
            let copied = LocalSignal::new(false);
            let check_icon = Show::new(move || copied.get(), move || icon_inherit("check", 16.));
            let copy_icon = Show::new(move || !copied.get(), move || icon_inherit("copy", 16.));
            tap(
                "Copy email address",
                row(0.)
                    .width_px(34.)
                    .height_px(34.)
                    .border_radius(17.)
                    .justify_content(FlexJustify::Center)
                    .text_color(c.muted)
                    .transition_all()
                    .duration_ms(150)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_hover_with(move |h| h.bg(c.surface).text_color(c.ink))
                    .on_active_with(|a| a.scale_xy(0.96, 0.96)),
                (check_icon, copy_icon),
                move || {
                    #[cfg(feature = "native")]
                    {
                        use nativeview_clipboard::{ClipboardBackend, DirectClipboardClient};
                        if let Some(client) =
                            nativeview::app::use_direct_host().client::<DirectClipboardClient>()
                        {
                            let _ = client.write_text(crate::MAIL);
                        }
                    }
                    copied.set(true);
                },
            )
            .test_id("copy-email")
        };
        let colophon_icon_style = || {
            row(0.)
                .padding(7.)
                .text_color(c.mid)
                .transition_colors()
                .duration_ms(150)
                .on_hover_with(move |h| h.text_color(c.blue))
                .on_active_with(|a| a.scale_xy(0.96, 0.96))
        };
        let social_icons = crate::SOCIAL
            .map(|(id, name, url)| self.go(name, url, colophon_icon_style(), icon_inherit(id, 18.)))
            .into_iter()
            .collect::<Vec<_>>();
        let rss_link = self.go(
            "RSS feed",
            "/feed.xml",
            colophon_icon_style(),
            icon_inherit("rss", 18.),
        );
        let top_link = tap(
            "Back to top",
            colophon_icon_style()
                .margin_left(8.)
                .at_with(MediaQuery::compact(), |m| m.margin_left(0.)),
            icon_inherit("up", 19.),
            move || {
                #[cfg(all(feature = "browser", target_arch = "wasm32"))]
                if let Some(win) = web_sys::window() {
                    win.scroll_to_with_x_and_y(0., 0.);
                    if let Some(doc) = win.document()
                        && let Ok(Some(el)) = doc.query_selector(
                            "[data-nv-test-id=\"page-scroll\"], [data-testid=\"page-scroll\"]",
                        )
                    {
                        el.set_scroll_top(0);
                    }
                }
            },
        )
        .with(nativeview::ui::link_href_modifier("#top".to_owned()));
        let colophon = node(
            spread()
                .flex_wrap(FlexWrap::Wrap)
                .gap(12.)
                .padding_top(22.)
                .padding_bottom(36.),
        )
        .children((
            responsive_text(format!("© 2026 {}", crate::AUTHOR), 14., 13., 460, c.muted),
            node(row(14.).at_with(MediaQuery::compact(), |m| m.gap(5.))).children((
                social_icons,
                rss_link,
                top_link,
            )),
        ));
        node(col(0.).width_pct(100.).padding_top(24.)).children((
            line(c.line),
            node(
                col(14.)
                    .padding_y(44.)
                    .at_with(MediaQuery::compact(), |m| m.padding_y(36.)),
            )
            .children((
                sign_off_heading,
                self.body(CONTACT),
                node(row(8.).padding_top(4.)).children((email_link, copy_btn)),
            )),
            line(c.line),
            colophon,
        ))
    }
}
#[cfg(all(test, feature = "native", feature = "inbox"))]
mod tests;

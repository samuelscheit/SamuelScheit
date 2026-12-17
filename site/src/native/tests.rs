use super::App;
use nativeview::{
    abi::{EventBatchBuf, FrameId, NodeId, ScrollEventInput, SurfaceId, TimestampUs},
    engine::{NvApp, StoreBackend, Viewport},
    headless::HeadlessBackend,
    interop::traits::SafeAreaInsets,
    modules::{slider::SliderEventBufExt, text_input::TextInputEventBufExt},
    tables::tables::{DebugId, Scroll, TextContent, Visibility},
};
struct Harness {
    app: App,
    backend: HeadlessBackend,
    n: u64,
}
impl Harness {
    fn new(width: f32) -> Self {
        let mut h = Self {
            app: App::create(SurfaceId::ROOT),
            backend: HeadlessBackend::new(),
            n: 0,
        };
        h.resize(width);
        h
    }
    fn resize(&mut self, width: f32) {
        self.backend.set_viewport(
            SurfaceId::ROOT,
            Viewport {
                width,
                height: 840.,
                scale_factor: 1.,
            },
        );
        let traits = self.app.runtime_app().traits().clone();
        self.app.surface().run_in_runtime(|| {
            traits.update_viewport(width, 840.);
            traits.set::<SafeAreaInsets>(SafeAreaInsets {
                top: 52.,
                bottom: 34.,
                left: 0.,
                right: 0.,
            });
        });
        self.commit();
    }
    fn commit(&mut self) {
        self.n += 1;
        self.app
            .commit_to(FrameId(self.n), &mut self.backend)
            .unwrap();
    }
    /// Not rendered: `display: none` (e.g. a suspended route the router keeps alive) or
    /// `visibility: hidden`, as the engine's semantic oracle resolves it.
    fn is_hidden(store: &nativeview::store::NodeStore, node: NodeId) -> bool {
        use nativeview::tables::semantics::{SemanticStyleOracle, StaticSemanticOracle};
        StaticSemanticOracle.is_display_none(store, node)
            || StaticSemanticOracle.visibility(store, node) == Visibility::Hidden
    }
    fn find(&self, key: &str) -> Option<NodeId> {
        let store = self.app.surface().store();
        let mut todo = vec![NodeId::ROOT];
        while let Some(node) = todo.pop() {
            if Self::is_hidden(store, node) {
                continue;
            }
            if store
                .try_row::<DebugId>(node)
                .is_some_and(|t| t.test_id() == key)
            {
                return Some(node);
            }
            todo.extend(store.children(node).iter().copied().rev());
        }
        None
    }
    fn id(&self, key: &str) -> NodeId {
        self.find(key)
            .unwrap_or_else(|| panic!("missing visible {key}"))
    }
    fn visible(&self, key: &str) {
        let rect = self.backend.layout_of(self.id(key)).unwrap();
        assert!(rect.width > 0. && rect.height > 0., "empty {key} {rect:?}")
    }
    fn event(&mut self, make: impl FnOnce(&mut EventBatchBuf, TimestampUs)) {
        let mut b = EventBatchBuf::new();
        make(&mut b, TimestampUs(self.n * 16000));
        assert!(self.app.dispatch_events(b.as_validated()));
        self.commit();
    }
    fn press(&mut self, id: &str) {
        self.visible(id);
        let target = self.id(id);
        let rect = self.backend.layout_of(target).unwrap();
        self.event(|b, t| {
            b.push_press(SurfaceId::ROOT, target, t, rect.x + 2., rect.y + 2.);
        });
    }
    fn text(&self) -> String {
        let mut out = String::new();
        let store = self.app.surface().store();
        let mut todo = vec![NodeId::ROOT];
        while let Some(node) = todo.pop() {
            if Self::is_hidden(store, node) {
                continue;
            }
            if let Some(t) = store.try_row::<TextContent>(node) {
                out += t.text();
                out.push('\n')
            }
            todo.extend(store.children(node).iter().copied().rev());
        }
        out
    }
}
#[test]
fn shared_navigation_preserves_state_and_safe_area() {
    let mut h = Harness::new(390.);
    for width in [320., 390., 620., 900., 1080., 1440., 390.] {
        h.resize(width);
        for id in [
            "nav-home",
            "nav-projects",
            "nav-writing",
            "nav-about",
            "theme",
            "tile-tenorm",
            "tile-myrodex",
        ] {
            h.visible(id);
            let r = h.backend.layout_of(h.id(id)).unwrap();
            assert!(
                r.x >= -0.1 && r.x + r.width <= width + 0.5,
                "{id} at {width} {r:?}"
            );
        }
        let nav = h.backend.layout_of(h.id("nav-home")).unwrap();
        assert!(nav.y >= 52., "status bar overlap {nav:?}");
        let portrait = h.backend.layout_of(h.id("portrait")).unwrap();
        let accent = h.backend.layout_of(h.id("portrait-accent")).unwrap();
        assert!(
            (portrait.x - accent.x).abs() <= 8.5 && (portrait.y - accent.y).abs() <= 5.5,
            "portrait accent detached at width {width}: {portrait:?} {accent:?}"
        );
        assert!(h.text().contains(crate::SUBTITLE));
    }
    h.press("tile-myrodex");
    assert!(h.find("tile-myrodex").is_none());
    h.visible("example-match");
    h.press("back");
    h.press("theme");
    h.visible("home-intro");
    h.press("nav-projects");
    h.visible("project-search");
    let search = h.id("project-search");
    h.event(|b, t| {
        b.push_text_change(SurfaceId::ROOT, search, t, "WhatsApp Baileys");
    });
    assert!(h.text().contains("Baileys") && h.text().contains("1 result"));
    h.press("nav-writing");
    h.press("back");
    assert!(h.text().contains("1 result"));
    h.press("nav-about");
    h.press("open-activity");
    assert!(h.text().contains("GitHub history"));
    h.press("back");
    h.visible("about-school");
}
#[test]
fn native_slider_updates_the_same_math_as_the_article() {
    let mut h = Harness::new(390.);
    h.press("nav-writing");
    h.press("read-birthday-problem");
    assert!(h.text().contains("50.73%"));
    let slider = h.id("birthday");
    for n in [1., 2., 23., 90.] {
        h.event(|b, t| {
            b.push_slider_change(SurfaceId::ROOT, slider, t, n);
        });
        let expected = crate::demos::example("birthday")
            .unwrap()
            .evaluate(n.into());
        assert!(
            h.text().contains(&expected.note),
            "unexpected result for {n}"
        );
    }
}

#[test]
fn the_native_writing_list_opens_every_reviewed_article() {
    let catalog = crate::catalog::Catalog::embedded().unwrap();
    for width in [375., 1040.] {
        let mut h = Harness::new(width);
        h.press("nav-writing");
        for route in catalog.routes() {
            let page = catalog.page(route);
            if !page.article() {
                continue;
            }
            let slug = page.path.trim_matches('/').rsplit('/').next().unwrap();
            let id = format!("read-{slug}");
            h.press(&id);
            let text = h.text();
            assert!(
                text.contains(page.title),
                "missing {} at {width}",
                page.title
            );
            assert!(
                !text.contains("<video")
                    && !text.contains("<!-- demo:")
                    && !text.contains("<figure"),
                "raw markup on {slug}"
            );
            #[cfg(not(feature = "web"))]
            if slug == "react-native-skia-list" {
                assert_eq!(text.matches("Play video").count(), 3)
            }
            if slug == "bundestagswahl" {
                let target = h.id("district");
                h.event(|b, t| {
                    b.push_text_change(SurfaceId::ROOT, target, t, "Aschaffenburg SPD");
                });
                assert!(h.text().contains("Aschaffenburg\nSPD"));
            }
            h.press("back");
            h.visible(&id);
        }
    }
}

#[test]
fn back_navigation_restores_scroll_position_even_after_eviction() {
    let mut h = Harness::new(390.);
    let home_scroll = h.id("page-scroll");
    // Scroll down on Home, push into a story, then navigate back.
    h.event(|b, t| {
        b.push_scroll(ScrollEventInput {
            surface: SurfaceId::ROOT,
            node: home_scroll,
            timestamp: t,
            x: 0.,
            y: 420.,
            content_width: 390.,
            content_height: 2400.,
        });
    });
    h.press("tile-myrodex");
    assert!(h.find("tile-myrodex").is_none());
    let story_scroll = h.id("page-scroll");
    assert_ne!(
        home_scroll, story_scroll,
        "pushed route mounts its own scroll container"
    );
    h.event(|b, t| {
        b.push_scroll(ScrollEventInput {
            surface: SurfaceId::ROOT,
            node: story_scroll,
            timestamp: t,
            x: 0.,
            y: 260.,
            content_width: 390.,
            content_height: 2400.,
        });
    });
    h.press("back");
    // Under native KeepStack, Home's live scroll container is resumed directly.
    assert_eq!(h.id("page-scroll"), home_scroll);
    // Push > DEFAULT_KEEP_STACK_MAX_ALIVE (8) routes to force Home to dehydrate into StateSlab LRU,
    // then pop all the way back to verify StateSlab scroll restoration on remount.
    let targets = [
        "nav-projects",
        "nav-writing",
        "nav-about",
        "nav-projects",
        "nav-writing",
        "nav-about",
        "nav-projects",
        "nav-writing",
        "nav-about",
    ];
    for id in targets {
        h.press(id);
    }
    for _ in 0..targets.len() {
        h.press("back");
    }
    let restored_scroll = h.id("page-scroll");
    let scroll_row = h
        .app
        .surface()
        .store()
        .try_row::<Scroll>(restored_scroll)
        .expect("restored page-scroll must have Scroll row");
    assert_eq!(
        scroll_row.requested_scroll_y(),
        Some(420.),
        "dehydrated Home route must restore saved scroll_y from StateSlab on remount"
    );
    assert!(scroll_row.requested_scroll_seq() > 0);
}

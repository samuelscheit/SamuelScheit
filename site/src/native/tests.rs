use super::{
    App,
    clock::{Moment, TODAY},
};
use nativeview::{
    abi::{
        EventBatchBuf, EventFlags, FrameId, InteractionEvent, KeyEventInput, LayoutEventInput,
        NodeId, PointerEventInput, ScrollEventInput, SurfaceId, TimestampUs,
    },
    engine::{NvApp, StoreBackend, TickDemand, Viewport},
    headless::HeadlessBackend,
    interop::traits::SafeAreaInsets,
    modules::{slider::SliderEventBufExt, text_input::TextInputEventBufExt},
    tables::tables::{
        Accessibility, AriaTriState, DebugId, Scroll, TextContent, Transform, Visibility, Visual,
    },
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
    /// `visibility: hidden`, as the engine's semantic oracle resolves it. Also what is fading out,
    /// as no host is here to play that to its end.
    fn is_hidden(store: &nativeview::store::NodeStore, node: NodeId) -> bool {
        use nativeview::engine::semantics::{SemanticStyleOracle, StaticSemanticOracle};
        StaticSemanticOracle.is_display_none(store, node)
            || StaticSemanticOracle.visibility(store, node) == Visibility::Hidden
            || nativeview::modules::motion::read_presence_motion(store, node)
                .is_some_and(|motion| motion.exiting.is_some())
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
    /// A key pressed on the page and not in anything on it.
    fn key(&mut self, key: &str) {
        let root = self.app.surface().store().children(NodeId::ROOT)[0];
        self.event(|b, t| b.push_key_down(KeyEventInput::new(SurfaceId::ROOT, root, t, key)));
    }
    fn aria_pressed(&self, key: &str) -> Option<AriaTriState> {
        let node = self.id(key);
        self.app
            .surface()
            .store()
            .try_row::<Accessibility>(node)
            .and_then(|a| a.pressed())
    }
    fn aria_checked(&self, key: &str) -> Option<AriaTriState> {
        let node = self.id(key);
        self.app
            .surface()
            .store()
            .try_row::<Accessibility>(node)
            .and_then(|a| a.checked())
    }
    fn opacity(&self, key: &str) -> f32 {
        let node = self.id(key);
        self.app
            .surface()
            .store()
            .try_row::<Visual>(node)
            .map_or(1., |v| v.opacity())
    }
    /// One mouse event on `target`, `at` of the way across the box of `within`, returning whether
    /// any listener handled it.
    fn try_mouse(
        &mut self,
        target: &str,
        within: &str,
        kind: InteractionEvent,
        at: (f32, f32),
    ) -> bool {
        let (target, r) = (
            self.id(target),
            self.backend.layout_of(self.id(within)).unwrap(),
        );
        let mut b = EventBatchBuf::new();
        b.push_pointer(PointerEventInput {
            surface: SurfaceId::ROOT,
            node: target,
            timestamp: TimestampUs(self.n * 16000),
            event: kind,
            x: r.x + at.0 * r.width,
            y: r.y + at.1 * r.height,
            pointer_id: 1,
            buttons: 1,
            pointer_type: 0,
            primary: true,
            flags: Default::default(),
            norm: Some(at),
        });
        let handled = self.app.dispatch_events(b.as_validated());
        self.commit();
        handled
    }
    /// One mouse event on `target`, `at` of the way across the box of `within`.
    fn mouse(&mut self, target: &str, within: &str, kind: InteractionEvent, at: (f32, f32)) {
        assert!(self.try_mouse(target, within, kind, at));
    }
    /// Reports the box of `node` as a host does after layout.
    fn laid_out_node(&mut self, node: NodeId) {
        let r = self.backend.layout_of(node).unwrap();
        self.event(|b, timestamp| {
            b.push_layout(LayoutEventInput {
                surface: SurfaceId::ROOT,
                node,
                timestamp,
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
            });
        });
    }
    /// Reports the box of `id` as a host does after layout.
    fn laid_out(&mut self, id: &str) {
        self.laid_out_node(self.id(id));
    }
    /// Runs frames until nothing asks for another one, and returns how many it took.
    fn settle(&mut self) -> u32 {
        for frame in 0..3_000 {
            let now = self.n * 16;
            if self.app.surface().tick_demand(now) == TickDemand::Idle {
                return frame;
            }
            self.app.surface_mut().tick(now);
            self.commit();
        }
        panic!("it never comes to rest");
    }
    /// Runs the frames of `seconds`, for a page on which something always moves.
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 62.5) as u32 {
            self.app.surface_mut().tick(self.n * 16);
            self.commit();
        }
    }
    fn badge(&self) -> (f32, f32, f32) {
        let hit = self.id("myrodex-badge");
        let store = self.app.surface().store();
        let body = store.parent(hit).unwrap();
        let t = store.try_row::<Transform>(body).unwrap();
        (t.translate_x(), t.translate_y(), t.rotate_y())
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

#[test]
fn the_badge_swings_in_is_dragged_and_turned() {
    use InteractionEvent::{PointerDown, PointerMove, PointerUp};
    for width in [390., 1080.] {
        let mut h = Harness::new(width);
        assert!(h.settle() > 30, "it is swinging when you arrive");
        let (x, y, _) = h.badge();
        assert!(x.abs() < 1. && (y - 63.).abs() < 1.5, "{x} {y}");

        h.laid_out("lanyard");
        h.mouse("myrodex-badge", "lanyard", PointerDown, (0.755, 0.6));
        for step in 1..=20 {
            let at = 0.6 + step as f32 * 0.1;
            h.mouse("lanyard", "lanyard", PointerMove, (0.755, at));
            let now = h.n * 16;
            h.app.surface_mut().tick(now);
        }
        assert!(h.badge().1 > 150., "it leaves the card: {:?}", h.badge());
        h.mouse("lanyard", "lanyard", PointerUp, (0.755, 2.6));
        h.settle();
        let (x, y, turned) = h.badge();
        assert!(
            x.abs() < 1. && (y - 63.).abs() < 1.5 && turned.abs() < 1.,
            "{x} {y} {turned}"
        );

        // A click turns it over, and so does the keyboard.
        h.mouse("myrodex-badge", "lanyard", PointerDown, (0.755, 0.6));
        h.mouse("lanyard", "lanyard", PointerUp, (0.757, 0.6));
        // The click the host reports for the same finger must not turn it back.
        h.press("myrodex-badge");
        h.settle();
        assert!((h.badge().2 - 180.).abs() < 1.);
        h.press("myrodex-badge");
        h.settle();
        assert!(h.badge().2.abs() < 1.);
        h.visible("tile-myrodex");
    }
}

#[test]
fn a_badge_taken_from_the_hand_falls_back_without_turning() {
    use InteractionEvent::{PointerCancel, PointerDown};
    let mut h = Harness::new(1080.);
    h.settle();
    h.laid_out("lanyard");
    h.mouse("myrodex-badge", "lanyard", PointerDown, (0.755, 0.6));
    h.mouse("lanyard", "lanyard", PointerCancel, (0.755, 0.6));
    h.settle();
    assert!(h.badge().2.abs() < 1.);
}

#[test]
fn a_contribution_has_room_for_its_history_at_every_width() {
    let mut h = Harness::new(390.);
    h.press("nav-projects");
    for width in [320., 390., 620., 900., 1080., 1440.] {
        h.resize(width);
        let credits = h.id("credits");
        let store = h.app.surface().store();
        let links = store.children(credits).to_vec();
        assert!(!links.is_empty());
        for link in links {
            let r = h.backend.layout_of(link).unwrap();
            assert!(r.width > 70. && r.height < 40., "broken at {width}: {r:?}");
            assert!(r.x + r.width <= width, "cut off at {width}: {r:?}");
        }
    }
}

#[test]
fn an_ordinary_page_has_no_rocket_and_shows_the_year_it_was_published() {
    let h = Harness::new(1080.);
    assert!(
        h.text()
            .contains(&format!("© {} {}", crate::YEAR, crate::AUTHOR))
    );
    assert!(
        h.find("new-year").is_none(),
        "a page without a date has no celebration"
    );
}

#[cfg(all(feature = "native", not(feature = "web"), feature = "embedded-media"))]
#[test]
fn factoring_diagrams_compile_with_text_outlines() {
    for (path, w, h) in [
        ("/media/factoring/00-prime-ruler.svg", 820., 230.),
        ("/media/factoring/00-prime-ruler-dark.svg", 820., 230.),
        ("/media/factoring/01-complexity-reductions.svg", 960., 424.),
        (
            "/media/factoring/01-complexity-reductions-dark.svg",
            960.,
            424.,
        ),
    ] {
        let Some(super::kit::Asset::Vector(pic)) = super::kit::asset(path) else {
            panic!("missing baked vector {path}");
        };
        assert_eq!(pic.view_box, (0., 0., w, h), "{path}");
        assert!(
            pic.shape_count() >= 40,
            "{path} should include outlined text glyphs, got {} shapes",
            pic.shape_count()
        );
    }
}

#[test]
fn lead_is_poured_on_new_years_day_and_put_away_again() {
    TODAY.set(Some(Moment::noon(2027)));
    for width in [390., 1080.] {
        let mut h = Harness::new(width);
        h.run(3.);
        let page = h.text();
        assert!(h.find("lead").is_none() && h.find("fortune").is_none());
        for escape in [false, true] {
            h.press("new-year");
            h.visible("lead");
            h.visible("fortune");
            let lead = h.backend.layout_of(h.id("lead")).unwrap();
            assert!(lead.x >= 0. && lead.x + lead.width <= width, "{lead:?}");
            assert!(h.text().len() > page.len());
            h.run(3.);
            if escape {
                h.key("a");
                h.visible("lead");
                h.key("Escape");
            } else {
                h.press("lead-close");
            }
            h.run(1.);
            assert!(h.find("lead").is_none() && h.find("lead-close").is_none());
            assert_eq!(h.text(), page);
        }
    }
}

#[test]
fn the_rocket_flies_on_new_years_eve_and_brings_the_year() {
    TODAY.set(Some(Moment {
        month: 12,
        day: 31,
        ..Moment::noon(2026)
    }));
    let mut h = Harness::new(1080.);
    h.run(0.1);
    let copyright = |year| format!("© {year} {}", crate::AUTHOR);
    assert!(h.text().contains(&copyright(crate::YEAR.max(2026))));
    h.press("new-year");
    assert!(h.find("lead").is_none());
    assert!(h.text().contains(&copyright(2027)));
    h.run(5.2);
    assert!(h.find("new-year").is_some(), "it can be lit again");
}

#[test]
fn spacebar_keys_press_react_to_keyboard_and_toggle_sound() {
    use InteractionEvent::{
        LostPointerCapture, PointerCancel, PointerDown, PointerMove, PointerUp,
    };
    for width in [390., 1080.] {
        let mut h = Harness::new(width);
        h.settle();
        let stage_wrap = h
            .app
            .surface()
            .store()
            .parent(h.id("spacebar-toy"))
            .unwrap();
        h.laid_out_node(stage_wrap);

        for id in [
            "spacebar-toy",
            "spacebar-key-esc",
            "spacebar-key-dots",
            "spacebar-key-arrow",
            "spacebar-key-bar",
        ] {
            h.visible(id);
        }
        assert!(
            (h.opacity("spacebar-monolith") - 1.).abs() < 1e-4,
            "resting monolith must stay at opacity 1.0"
        );
        // Zero floating HTML sound pill or mounted FX shaders at museum rest.
        let rest_text = h.text();
        assert!(
            !rest_text.contains("Muted") && !rest_text.contains("Sound on"),
            "zero floating sound chrome text allowed"
        );
        for absent in [
            "spacebar-sound",
            "spacebar-stem-esc",
            "spacebar-stem-dots",
            "spacebar-stem-arrow",
            "spacebar-stem-bar",
            "spacebar-top-pcb-fx",
            "spacebar-pcb-fx",
            "spacebar-key-fx",
        ] {
            assert!(
                h.find(absent).is_none(),
                "{absent} must be hidden/unmounted at museum rest"
            );
        }

        // Pressing Spacebar mounts `spacebar-key-fx` and settles cleanly back to museum rest.
        h.mouse(
            "spacebar-key-bar",
            "spacebar-toy",
            PointerDown,
            (0.35, 0.60),
        );
        h.mouse(
            "spacebar-key-bar",
            "spacebar-toy",
            PointerMove,
            (0.36, 0.60),
        );
        assert_eq!(h.aria_pressed("spacebar-key-bar"), Some(AriaTriState::True));
        h.run(0.05);
        h.visible("spacebar-key-fx");
        assert!(h.opacity("spacebar-monolith") < 0.05);
        h.mouse("spacebar-key-bar", "spacebar-toy", PointerUp, (0.36, 0.60));
        assert!(h.settle() > 3);
        assert_eq!(
            h.aria_pressed("spacebar-key-bar"),
            Some(AriaTriState::False)
        );
        assert!(h.find("spacebar-key-fx").is_none());
        assert!((h.opacity("spacebar-monolith") - 1.).abs() < 1e-4);

        // Steep vertical touch drag (`pointer_type: 2`) on seated Spacebar yields cleanly so
        // mobile vertical scrolling stays unblocked.
        {
            let target = h.id("spacebar-key-bar");
            let r = h.backend.layout_of(h.id("spacebar-toy")).unwrap();
            for (kind, y_frac, buttons) in [
                (PointerDown, 0.56, 1),
                (PointerMove, 0.78, 1),
                (PointerUp, 0.78, 0),
            ] {
                let mut b = EventBatchBuf::new();
                b.push_pointer(PointerEventInput {
                    surface: SurfaceId::ROOT,
                    node: target,
                    timestamp: TimestampUs(h.n * 16000),
                    event: kind,
                    x: r.x + r.width * 0.50,
                    y: r.y + r.height * y_frac,
                    pointer_id: 4,
                    buttons,
                    pointer_type: 2,
                    primary: true,
                    flags: Default::default(),
                    norm: Some((0.5, 0.5)),
                });
                let _ = h.app.dispatch_events(b.as_validated());
                h.commit();
            }
            assert_eq!(
                h.aria_pressed("spacebar-key-bar"),
                Some(AriaTriState::False)
            );
            h.settle();
            assert!(h.find("spacebar-pcb-fx").is_none());
        }

        // Upward mouse drag (`dy < -30px`) on Spacebar unseats it, mounting `spacebar-pcb-fx` and
        // exposing the physical `spacebar-sound` DIP switch & `spacebar-stem-bar`.
        {
            let target = h.id("spacebar-key-bar");
            let r = h.backend.layout_of(h.id("spacebar-toy")).unwrap();
            let x = r.x + r.width * 0.50;
            let y0 = r.y + r.height * 0.62;
            for (kind, dy, buttons) in [
                (PointerDown, 0., 1),
                (PointerMove, -20., 1),
                (PointerMove, -40., 1),
                (PointerUp, -40., 0),
            ] {
                let mut b = EventBatchBuf::new();
                b.push_pointer(PointerEventInput {
                    surface: SurfaceId::ROOT,
                    node: target,
                    timestamp: TimestampUs(h.n * 16000),
                    event: kind,
                    x,
                    y: y0 + dy,
                    pointer_id: 1,
                    buttons,
                    pointer_type: 0,
                    primary: true,
                    flags: Default::default(),
                    norm: Some((0.5, 0.5)),
                });
                assert!(h.app.dispatch_events(b.as_validated()));
                h.commit();
            }
        }
        h.settle();
        h.visible("spacebar-pcb-fx");
        h.visible("spacebar-sound");
        h.visible("spacebar-stem-bar");
        assert_eq!(h.aria_pressed("spacebar-key-bar"), Some(AriaTriState::True));

        // Flip physical SND DIP switch ON -> OFF via valid ARIA switch `aria-checked` with zero
        // HTML chrome text, and verify card layers shifted upward so parked Spacebar stays inside!
        assert_eq!(h.aria_checked("spacebar-sound"), Some(AriaTriState::False));
        assert_eq!(h.aria_pressed("spacebar-sound"), None);
        let layers_ty = h
            .app
            .surface()
            .store()
            .try_row::<Transform>(h.id("spacebar-layers"))
            .map_or(0., |t| t.translate_y());
        assert!(
            layers_ty < -25.,
            "card layers must glide upward when Spacebar unseats so parked keycap stays unclipped, got ty={layers_ty}"
        );
        h.press("spacebar-sound");
        h.settle();
        assert_eq!(h.aria_checked("spacebar-sound"), Some(AriaTriState::True));
        assert!(!h.text().contains("Sound on") && !h.text().contains("Muted"));
        h.press("spacebar-sound");
        h.settle();
        assert_eq!(h.aria_checked("spacebar-sound"), Some(AriaTriState::False));

        // Clicking exposed bare MX stem fires switch pulse while staying unseated.
        h.press("spacebar-stem-bar");
        h.run(0.05);
        h.visible("spacebar-pcb-fx");
        assert!(h.settle() > 3);
        h.visible("spacebar-sound");

        // Touch vertical swipe on an unseated keycap yields to scrolling and must NOT re-seat it.
        {
            let target = h.id("spacebar-key-bar");
            let r = h.backend.layout_of(h.id("spacebar-toy")).unwrap();
            for (kind, y_frac, buttons) in [
                (PointerDown, 0.72, 1),
                (PointerMove, 0.94, 1),
                (PointerUp, 0.94, 0),
            ] {
                let mut b = EventBatchBuf::new();
                b.push_pointer(PointerEventInput {
                    surface: SurfaceId::ROOT,
                    node: target,
                    timestamp: TimestampUs(h.n * 16000),
                    event: kind,
                    x: r.x + r.width * 0.50,
                    y: r.y + r.height * y_frac,
                    pointer_id: 9,
                    buttons,
                    pointer_type: 2,
                    primary: true,
                    flags: Default::default(),
                    norm: Some((0.5, 0.5)),
                });
                let _ = h.app.dispatch_events(b.as_validated());
                h.commit();
            }
            h.settle();
            h.visible("spacebar-sound");
        }

        // Clicking parked Spacebar re-seats it cleanly back to museum rest.
        h.press("spacebar-key-bar");
        h.settle();
        assert_eq!(
            h.aria_pressed("spacebar-key-bar"),
            Some(AriaTriState::False)
        );
        assert!(h.find("spacebar-sound").is_none());
        assert!(h.find("spacebar-stem-bar").is_none());
        assert!(h.find("spacebar-pcb-fx").is_none());
        assert!(h.find("spacebar-top-pcb-fx").is_none());
        assert!(h.find("spacebar-key-fx").is_none());
        assert!((h.opacity("spacebar-monolith") - 1.).abs() < 1e-4);

        // Rapid mouse double-clicking stays pure mechanical typing and must NOT unseat the bar.
        for _ in 0..2 {
            h.mouse("spacebar-key-bar", "spacebar-toy", PointerDown, (0.5, 0.6));
            h.mouse("spacebar-key-bar", "spacebar-toy", PointerUp, (0.5, 0.6));
        }
        h.settle();
        assert!(h.find("spacebar-sound").is_none());
        assert!(h.find("spacebar-pcb-fx").is_none());

        // Touch double-tap (`pointer_type: 2`) cleanly pops a seated keycap off its MX stem, and
        // unseating a top-row key mounts Pass 0 (`spacebar-top-pcb-fx`) strictly below top caps.
        {
            let target = h.id("spacebar-key-dots");
            let r = h.backend.layout_of(h.id("spacebar-toy")).unwrap();
            for tap in 0..2_u64 {
                for (kind, buttons, dt_us) in [(PointerDown, 1, 0_u64), (PointerUp, 0, 40_000)] {
                    let mut b = EventBatchBuf::new();
                    b.push_pointer(PointerEventInput {
                        surface: SurfaceId::ROOT,
                        node: target,
                        timestamp: TimestampUs(h.n * 16_000 + tap * 120_000 + dt_us),
                        event: kind,
                        x: r.x + r.width * 0.56,
                        y: r.y + r.height * 0.38,
                        pointer_id: 11 + tap as u32,
                        buttons,
                        pointer_type: 2,
                        primary: true,
                        flags: Default::default(),
                        norm: Some((0.5, 0.5)),
                    });
                    assert!(h.app.dispatch_events(b.as_validated()));
                    h.commit();
                }
            }
            h.settle();
            h.visible("spacebar-top-pcb-fx");
            h.visible("spacebar-stem-dots");
            h.press("spacebar-key-dots");
            h.settle();
            assert!(h.find("spacebar-top-pcb-fx").is_none());
            assert!(h.find("spacebar-stem-dots").is_none());
        }

        // PointerCancel & LostPointerCapture release cleanly without deadlocking subsequent presses.
        for end_evt in [PointerCancel, LostPointerCapture] {
            h.mouse("spacebar-key-bar", "spacebar-toy", PointerDown, (0.5, 0.6));
            assert_eq!(h.aria_pressed("spacebar-key-bar"), Some(AriaTriState::True));
            h.mouse("spacebar-key-bar", "spacebar-toy", end_evt, (0.5, 0.6));
            assert_eq!(
                h.aria_pressed("spacebar-key-bar"),
                Some(AriaTriState::False)
            );
            h.settle();
        }
        h.mouse("spacebar-key-bar", "spacebar-toy", PointerDown, (0.5, 0.6));
        assert_eq!(h.aria_pressed("spacebar-key-bar"), Some(AriaTriState::True));
        h.mouse("spacebar-key-bar", "spacebar-toy", PointerUp, (0.5, 0.6));
        h.settle();

        // Real physical keyboard presses animate keycaps & optical pulses and settle cleanly.
        h.key(" ");
        assert_eq!(h.aria_pressed("spacebar-key-bar"), Some(AriaTriState::True));
        h.run(0.05);
        h.visible("spacebar-key-fx");
        h.settle();
        assert_eq!(
            h.aria_pressed("spacebar-key-bar"),
            Some(AriaTriState::False)
        );
        assert!(h.find("spacebar-key-fx").is_none());

        h.key("a");
        assert_eq!(
            h.aria_pressed("spacebar-key-dots"),
            Some(AriaTriState::True)
        );
        h.run(0.032);
        h.visible("spacebar-key-fx");
        h.settle();
        assert_eq!(
            h.aria_pressed("spacebar-key-dots"),
            Some(AriaTriState::False)
        );

        // Shift+Space toggles hot-swap extraction & re-seating both unfocused AND while focused on
        // `spacebar-key-bar`, while plain Space/Enter on an external interactive button is ignored!
        let send_shift_space_on = |h: &mut Harness, target: NodeId| {
            h.event(|b, t| {
                let mut input = KeyEventInput::new(SurfaceId::ROOT, target, t, " ");
                input.flags = EventFlags::MOD_SHIFT;
                b.push_key_down(input);
            });
        };
        let bar_node = h.id("spacebar-key-bar");
        let root_node = h.app.surface().store().children(NodeId::ROOT)[0];
        send_shift_space_on(&mut h, bar_node);
        h.settle();
        h.visible("spacebar-sound");
        h.visible("spacebar-pcb-fx");
        send_shift_space_on(&mut h, root_node);
        h.settle();
        assert!(h.find("spacebar-sound").is_none());
        assert!(h.find("spacebar-pcb-fx").is_none());

        // Plain Space or Enter focused on an external button (`theme`) must not fire Spacebar keys.
        let theme_btn = h.id("theme");
        h.event(|b, t| b.push_key_down(KeyEventInput::new(SurfaceId::ROOT, theme_btn, t, " ")));
        assert_eq!(
            h.aria_pressed("spacebar-key-bar"),
            Some(AriaTriState::False)
        );
        assert_eq!(h.app.surface().tick_demand(h.n * 16), TickDemand::Idle);

        // Unrelated keys must wake zero animation frames.
        for ignored in ["Shift", "Tab"] {
            h.key(ignored);
            assert_eq!(
                h.app.surface().tick_demand(h.n * 16),
                TickDemand::Idle,
                "unrelated key {ignored:?} must not wake frames"
            );
        }

        h.visible("tile-spacebar");
    }
}

#[test]
fn nativeview_polarizing_lens_slides_across_quadrants_toggles_blocks_and_pulses_without_chrome() {
    use InteractionEvent::{
        LostPointerCapture, PointerCancel, PointerDown, PointerEnter, PointerLeave, PointerMove,
        PointerUp,
    };
    for width in [390., 1080.] {
        let mut h = Harness::new(width);
        h.settle();
        let stage_wrap = h
            .app
            .surface()
            .store()
            .parent(h.id("nativeview-toy"))
            .unwrap();
        h.laid_out_node(stage_wrap);
        h.visible("nativeview-toy");
        h.visible("nativeview-lens");
        for idx in 0..6 {
            h.visible(&format!("nv-block-{idx}"));
            assert_eq!(
                h.aria_pressed(&format!("nv-block-{idx}")),
                Some(AriaTriState::False)
            );
        }
        // Zero HTML platform chrome, zero hidden drag handle, zero mounted shaders at museum rest.
        for legacy in [
            "nv-btn-ios",
            "nv-btn-android",
            "nv-btn-windows",
            "nv-btn-web",
            "nv-lens-handle",
            "nv-pulse-fx",
            "nv-lens-fx",
        ] {
            assert!(h.find(legacy).is_none(), "{legacy} must not exist at rest");
        }
        assert_eq!(h.aria_pressed("nativeview-lens"), Some(AriaTriState::False));

        // Touch PointerEnter must NOT wake hover-peek (`nv-monolith` stays at opacity 1.0).
        {
            let target = h.id("nativeview-lens");
            let r = h.backend.layout_of(h.id("nativeview-toy")).unwrap();
            let mut b = EventBatchBuf::new();
            b.push_pointer(PointerEventInput {
                surface: SurfaceId::ROOT,
                node: target,
                timestamp: TimestampUs(h.n * 16000),
                event: PointerEnter,
                x: r.x + r.width * 0.5,
                y: r.y + r.height * 0.5,
                pointer_id: 2,
                buttons: 0,
                pointer_type: 2,
                primary: true,
                flags: Default::default(),
                norm: None,
            });
            let _ = h.app.dispatch_events(b.as_validated());
            h.commit();
            h.settle();
            assert!(
                (h.opacity("nv-monolith") - 1.).abs() < 1e-4,
                "touch PointerEnter must not wake hover-peek"
            );
            assert!(h.find("nv-lens-fx").is_none());
        }

        // Steep vertical touch drag while docked yields to page scroll without engaging the lens.
        {
            let target = h.id("nativeview-lens");
            let r = h.backend.layout_of(h.id("nativeview-toy")).unwrap();
            for (kind, y_frac, buttons) in [
                (PointerDown, 0.45, 1),
                (PointerMove, 0.62, 1),
                (PointerUp, 0.62, 0),
            ] {
                let mut b = EventBatchBuf::new();
                b.push_pointer(PointerEventInput {
                    surface: SurfaceId::ROOT,
                    node: target,
                    timestamp: TimestampUs(h.n * 16000),
                    event: kind,
                    x: r.x + r.width * 0.50,
                    y: r.y + r.height * y_frac,
                    pointer_id: 4,
                    buttons,
                    pointer_type: 2,
                    primary: true,
                    flags: Default::default(),
                    norm: None,
                });
                let _ = h.app.dispatch_events(b.as_validated());
                h.commit();
            }
            h.settle();
            assert_eq!(h.aria_pressed("nativeview-lens"), Some(AriaTriState::False));
            assert!((h.opacity("nv-monolith") - 1.).abs() < 1e-4);
        }

        // Uncaptured touch PointerDown + PointerLeave must clear `hand` cleanly (no deadlock).
        {
            let target = h.id("nv-block-3");
            let r = h.backend.layout_of(h.id("nativeview-toy")).unwrap();
            for (kind, buttons) in [(PointerDown, 1), (PointerLeave, 0)] {
                let mut b = EventBatchBuf::new();
                b.push_pointer(PointerEventInput {
                    surface: SurfaceId::ROOT,
                    node: target,
                    timestamp: TimestampUs(h.n * 16000),
                    event: kind,
                    x: r.x + r.width * 0.30,
                    y: r.y + r.height * 0.40,
                    pointer_id: 3,
                    buttons,
                    pointer_type: 2,
                    primary: true,
                    flags: Default::default(),
                    norm: None,
                });
                let _ = h.app.dispatch_events(b.as_validated());
                h.commit();
            }
        }

        // Rapid double-tap on the rim starting from rest cycles `Rest -> iOS -> Material 3`
        // rather than immediately collapsing back to rest.
        h.mouse(
            "nativeview-lens",
            "nativeview-toy",
            PointerDown,
            (0.18, 0.22),
        );
        h.mouse("nativeview-lens", "nativeview-toy", PointerUp, (0.18, 0.22));
        h.mouse(
            "nativeview-lens",
            "nativeview-toy",
            PointerDown,
            (0.18, 0.22),
        );
        h.mouse("nativeview-lens", "nativeview-toy", PointerUp, (0.18, 0.22));
        h.settle();
        assert_eq!(h.aria_pressed("nativeview-lens"), Some(AriaTriState::True));
        let lbl = h
            .app
            .surface()
            .store()
            .try_row::<Accessibility>(h.id("nativeview-lens"))
            .map(|a| a.label().to_owned())
            .unwrap_or_default();
        assert!(
            lbl.contains("Material 3"),
            "second quick rim tap from rest should advance to Material 3, got: {lbl}"
        );
        h.visible("nv-lens-fx");
        h.visible("nv-lens-handle");

        // Hover move with `norm: None` (matching Web uncaptured hover) updates `uLens.zw` in the
        // live `nv-lens-fx` shader uniforms rather than returning early.
        {
            let target = h.id("nativeview-lens");
            let r = h.backend.layout_of(h.id("nativeview-toy")).unwrap();
            let read_u_lens = |h: &Harness| {
                let fx = h.id("nv-lens-fx");
                let store = h.app.surface().store();
                let sh = store
                    .try_row::<nativeview_shader::Shader>(fx)
                    .expect("nv-lens-fx shader row");
                let uview = store
                    .resource::<nativeview_shader::ShaderUniforms>(sh.uniforms())
                    .expect("nv-lens-fx uniforms resource");
                match uview.get("uLens") {
                    Some(nativeview_shader::ShaderUniformValue::Vec4(a)) => a,
                    other => panic!("expected uLens Vec4, got {other:?}"),
                }
            };
            let before = read_u_lens(&h);
            let mut b = EventBatchBuf::new();
            b.push_pointer(PointerEventInput {
                surface: SurfaceId::ROOT,
                node: target,
                timestamp: TimestampUs(h.n * 16000),
                event: PointerMove,
                x: r.x + r.width * 0.32,
                y: r.y + r.height * 0.44,
                pointer_id: 1,
                buttons: 0,
                pointer_type: 0,
                primary: true,
                flags: Default::default(),
                norm: None,
            });
            assert!(h.app.dispatch_events(b.as_validated()));
            h.commit();
            let after = read_u_lens(&h);
            assert!(
                (after[2] - before[2]).hypot(after[3] - before[3]) > 0.2,
                "norm:None hover must update uLens.zw pointer_xy: before={before:?} after={after:?}"
            );
        }

        // Steep 58° touch drag (`pointer_type: 2`) on the active `nv-lens-handle` glides cleanly
        // from NE (Material 3) down to SE (Taffy) without being rejected as vertical scroll!
        {
            let target = h.id("nv-lens-handle");
            let r = h.backend.layout_of(h.id("nativeview-toy")).unwrap();
            let send_touch = |h: &mut Harness, kind, u: f32, v: f32, buttons: u16| {
                let mut b = EventBatchBuf::new();
                b.push_pointer(PointerEventInput {
                    surface: SurfaceId::ROOT,
                    node: target,
                    timestamp: TimestampUs(h.n * 16000),
                    event: kind,
                    x: r.x + r.width * u,
                    y: r.y + r.height * v,
                    pointer_id: 5,
                    buttons,
                    pointer_type: 2,
                    primary: true,
                    flags: Default::default(),
                    norm: Some((0.5, 0.5)),
                });
                assert!(h.app.dispatch_events(b.as_validated()));
                h.commit();
            };
            send_touch(&mut h, PointerDown, 0.58, 0.34, 1);
            for step in 1..=6 {
                let u = 0.58 - step as f32 * 0.014;
                let v = 0.34 + step as f32 * 0.024; // |dv|/|du| = 1.71 > 1.15
                send_touch(&mut h, PointerMove, u, v, 1);
                h.app.surface_mut().tick(h.n * 16);
                h.commit();
            }
            send_touch(&mut h, PointerUp, 0.496, 0.484, 0);
            h.settle();
            let lbl_se = h
                .app
                .surface()
                .store()
                .try_row::<Accessibility>(h.id("nativeview-lens"))
                .map(|a| a.label().to_owned())
                .unwrap_or_default();
            assert!(
                lbl_se.contains("Taffy"),
                "steep touch drag on nv-lens-handle should reach Taffy SE, got: {lbl_se}"
            );
        }

        // Drag crystal lens via active handle toward SW (Windows Fluent).
        h.mouse(
            "nv-lens-handle",
            "nativeview-toy",
            PointerDown,
            (0.58, 0.48),
        );
        for step in 1..=6 {
            let x = 0.58 - step as f32 * 0.045;
            let y = 0.48 - step as f32 * 0.012;
            h.mouse("nv-lens-handle", "nativeview-toy", PointerMove, (x, y));
            h.app.surface_mut().tick(h.n * 16);
            h.commit();
        }
        h.mouse("nv-lens-handle", "nativeview-toy", PointerUp, (0.31, 0.408));
        h.settle();
        let lbl_sw = h
            .app
            .surface()
            .store()
            .try_row::<Accessibility>(h.id("nativeview-lens"))
            .map(|a| a.label().to_owned())
            .unwrap_or_default();
        assert!(
            lbl_sw.contains("Fluent"),
            "expected Fluent SW, got: {lbl_sw}"
        );

        // PointerCancel & LostPointerCapture mid-drag clear `self.hand` cleanly (staying inside
        // Fluent SW on leftward nudge) — proven by a subsequent `PointerDown` drag moving from
        // Fluent SW back to iOS NW!
        for end_evt in [PointerCancel, LostPointerCapture] {
            h.mouse("nv-block-1", "nativeview-toy", PointerDown, (0.44, 0.42));
            h.mouse("nv-block-1", "nativeview-toy", PointerMove, (0.38, 0.44));
            h.mouse("nv-block-1", "nativeview-toy", end_evt, (0.38, 0.44));
            h.settle();
        }
        h.mouse(
            "nv-lens-handle",
            "nativeview-toy",
            PointerDown,
            (0.36, 0.46),
        );
        for step in 1..=6 {
            let x = 0.36 + step as f32 * 0.016;
            let y = 0.46 - step as f32 * 0.024;
            h.mouse("nv-lens-handle", "nativeview-toy", PointerMove, (x, y));
            h.app.surface_mut().tick(h.n * 16);
            h.commit();
        }
        h.mouse(
            "nv-lens-handle",
            "nativeview-toy",
            PointerUp,
            (0.456, 0.316),
        );
        h.settle();
        let lbl_nw = h
            .app
            .surface()
            .store()
            .try_row::<Accessibility>(h.id("nativeview-lens"))
            .map(|a| a.label().to_owned())
            .unwrap_or_default();
        assert!(
            lbl_nw.contains("iOS"),
            "subsequent drag after LostPointerCapture must succeed, got: {lbl_nw}"
        );

        // Tapping block 2 toggles it in lockstep AND fires the isolated vertical indigo pulse.
        h.press("nv-block-2");
        assert_eq!(h.aria_pressed("nv-block-2"), Some(AriaTriState::True));
        assert_eq!(h.aria_pressed("nv-block-1"), Some(AriaTriState::False));
        h.visible("nv-pulse-fx");
        h.settle();
        assert!(
            h.find("nv-pulse-fx").is_none(),
            "pulse shader unmounts once vertical signal finishes"
        );

        // Tapping block 2 again toggles it back off.
        h.press("nv-block-2");
        h.settle();
        assert_eq!(h.aria_pressed("nv-block-2"), Some(AriaTriState::False));

        // Cycling the lens via keyboard steps cleanly through remaining platforms back to rest.
        for _ in 0..8 {
            if h.aria_pressed("nativeview-lens") == Some(AriaTriState::False) {
                break;
            }
            h.press("nativeview-lens");
            h.settle();
        }
        assert_eq!(h.aria_pressed("nativeview-lens"), Some(AriaTriState::False));
        assert!(h.find("nv-lens-fx").is_none());
        assert!(h.find("nv-lens-handle").is_none());
        assert!(h.find("nv-pulse-fx").is_none());
        h.visible("tile-nativeview");
    }
}

#[test]
fn respond_magsafe_pill_peels_liquefies_metaballs_and_converges_without_chrome() {
    use InteractionEvent::{
        LostPointerCapture, PointerCancel, PointerDown, PointerMove, PointerUp,
    };
    for width in [390., 1080.] {
        let mut h = Harness::new(width);
        h.settle();
        let stage_wrap = h.app.surface().store().parent(h.id("respond-toy")).unwrap();
        h.laid_out_node(stage_wrap);
        h.visible("respond-toy");
        h.visible("respond-icon");
        h.visible("respond-badge");
        assert_eq!(h.aria_pressed("respond-icon"), Some(AriaTriState::False));
        assert_eq!(h.aria_pressed("respond-badge"), Some(AriaTriState::False));
        assert!((h.opacity("respond-monolith") - 1.).abs() < 1e-4);

        // Zero legacy HTML bubble chrome, zero mounted shaders at museum rest.
        for i in 0..6 {
            assert!(
                h.find(&format!("respond-bubble-{i}")).is_none(),
                "legacy HTML bubble {i} must not exist"
            );
        }
        assert!(
            h.find("respond-fx").is_none(),
            "respond shader must stay unmounted at museum rest"
        );

        // Steep vertical touch drag on the seated coral pill yields to mobile page scrolling
        // (asserted immediately BEFORE settle, with zero frames scheduled!).
        {
            let target = h.id("respond-badge");
            let r = h.backend.layout_of(h.id("respond-toy")).unwrap();
            for (kind, y_frac, buttons) in [
                (PointerDown, 0.28, 1),
                (PointerMove, 0.46, 1),
                (PointerUp, 0.46, 0),
            ] {
                let mut b = EventBatchBuf::new();
                b.push_pointer(PointerEventInput {
                    surface: SurfaceId::ROOT,
                    node: target,
                    timestamp: TimestampUs(h.n * 16000),
                    event: kind,
                    x: r.x + r.width * 0.78,
                    y: r.y + r.height * y_frac,
                    pointer_id: 4,
                    buttons,
                    pointer_type: 2,
                    primary: true,
                    flags: Default::default(),
                    norm: None,
                });
                let _ = h.app.dispatch_events(b.as_validated());
                h.commit();
                assert_eq!(h.aria_pressed("respond-badge"), Some(AriaTriState::False));
                assert!(h.find("respond-fx").is_none());
            }
            assert_eq!(
                h.settle(),
                0,
                "yielded vertical touch drag must not wake any animation frames"
            );
        }

        // Peel & drag coral `•••` pill off the golden MagSafe cradle -> mounts WESL metaballs!
        h.mouse("respond-badge", "respond-toy", PointerDown, (0.78, 0.29));
        for step in 1..=6 {
            let x = 0.78 - step as f32 * 0.055;
            let y = 0.29 + step as f32 * 0.042;
            h.mouse("respond-badge", "respond-toy", PointerMove, (x, y));
            h.run(0.032);
        }
        h.visible("respond-fx");
        assert_eq!(h.aria_pressed("respond-badge"), Some(AriaTriState::True));
        assert!(
            h.opacity("respond-monolith") < 0.05,
            "monolith should crossfade to active MagSafe dock & metaballs when peeled"
        );

        // Releasing snaps pill home, fires golden convergence wave, and unmounts shader at rest.
        h.mouse("respond-badge", "respond-toy", PointerUp, (0.45, 0.542));
        assert!(h.settle() > 12);
        assert_eq!(h.aria_pressed("respond-badge"), Some(AriaTriState::False));
        assert!(
            h.find("respond-fx").is_none(),
            "respond shader must unmount once convergence settles"
        );

        // PointerCancel & LostPointerCapture mid-drag clear `self.hand` cleanly — proven by a
        // subsequent `PointerDown` drag peeling the coral pill cleanly again.
        for end_evt in [PointerCancel, LostPointerCapture] {
            h.mouse("respond-badge", "respond-toy", PointerDown, (0.78, 0.29));
            h.mouse("respond-badge", "respond-toy", PointerMove, (0.62, 0.38));
            h.run(0.032);
            h.mouse("respond-badge", "respond-toy", end_evt, (0.62, 0.38));
            h.settle();
        }
        h.mouse("respond-badge", "respond-toy", PointerDown, (0.78, 0.29));
        h.mouse("respond-badge", "respond-toy", PointerMove, (0.58, 0.42));
        h.run(0.08);
        h.visible("respond-fx");
        assert_eq!(h.aria_pressed("respond-badge"), Some(AriaTriState::True));
        h.mouse("respond-badge", "respond-toy", PointerUp, (0.58, 0.42));
        h.settle();
        assert!(h.find("respond-fx").is_none());

        // Press held >= 400ms before release does not double-fire via synthetic `Press`:
        // verify live `uState` shows pill peeled (`uState.x > 0.4`) with NO premature convergence
        // wave (`uState.z == 0.0`), and the full auto-pulse + wave takes > 60 frames to settle.
        h.mouse("respond-icon", "respond-toy", PointerDown, (0.50, 0.50));
        h.run(0.40);
        h.mouse("respond-icon", "respond-toy", PointerUp, (0.50, 0.50));
        h.press("respond-icon");
        h.run(0.25);
        assert_eq!(h.aria_pressed("respond-icon"), Some(AriaTriState::True));
        h.visible("respond-fx");
        {
            let fx = h.id("respond-fx");
            let store = h.app.surface().store();
            let sh = store
                .try_row::<nativeview_shader::Shader>(fx)
                .expect("respond-fx shader row");
            let uview = store
                .resource::<nativeview_shader::ShaderUniforms>(sh.uniforms())
                .expect("respond-fx uniforms resource");
            let u_state = match uview.get("uState") {
                Some(nativeview_shader::ShaderUniformValue::Vec4(a)) => a,
                other => panic!("expected uState Vec4, got {other:?}"),
            };
            assert!(
                u_state[0] > 0.4 && u_state[2] == 0.0,
                "400ms hold must peel once without premature double-fire wave: uState={u_state:?}"
            );
        }
        assert!(h.settle() > 60);
        assert_eq!(h.aria_pressed("respond-icon"), Some(AriaTriState::False));
        assert!(h.find("respond-fx").is_none());
        h.visible("tile-respond");
    }
}

#[test]
fn tenorm_column_balances_cantilevers_topples_past_fulcrum_and_reassembles_without_chrome() {
    use InteractionEvent::{PointerCancel, PointerDown, PointerMove, PointerUp};
    for width in [390., 1080.] {
        let mut h = Harness::new(width);
        h.settle();
        let stage_wrap = h.app.surface().store().parent(h.id("tenorm-toy")).unwrap();
        h.laid_out_node(stage_wrap);
        for id in [
            "tenorm-toy",
            "tenorm-drum-1",
            "tenorm-drum-2",
            "tenorm-drum-3",
        ] {
            h.visible(id);
        }
        assert!(
            h.find("tenorm-capital").is_none(),
            "capital reset target must stay hidden at museum rest"
        );
        assert!(
            h.find("tenorm-back-fx").is_none(),
            "back shadow shader must stay unmounted at museum rest"
        );
        assert!(
            h.find("tenorm-dust-fx").is_none(),
            "dust shader must stay unmounted at museum rest"
        );

        // Balanced partial pull on drum-1 holds equilibrium and exposes base shadow + capital reset.
        h.mouse("tenorm-drum-1", "tenorm-toy", PointerDown, (0.5, 0.72));
        h.mouse("tenorm-drum-1", "tenorm-toy", PointerMove, (0.62, 0.745));
        h.mouse("tenorm-drum-1", "tenorm-toy", PointerUp, (0.62, 0.745));
        // Synthetic click right after pointerup must not double-trigger a tap step.
        h.press("tenorm-drum-1");
        h.settle();
        assert_eq!(h.aria_pressed("tenorm-drum-1"), Some(AriaTriState::True));
        h.visible("tenorm-capital");
        h.visible("tenorm-back-fx");
        assert!(
            h.find("tenorm-dust-fx").is_none(),
            "dust shader must unmount once dust settles"
        );

        // PointerCancel mid-drag releases cleanly without getting stuck.
        h.mouse("tenorm-drum-2", "tenorm-toy", PointerDown, (0.5, 0.56));
        h.mouse("tenorm-drum-2", "tenorm-toy", PointerMove, (0.56, 0.57));
        h.mouse("tenorm-drum-2", "tenorm-toy", PointerCancel, (0.56, 0.57));
        h.settle();

        // Pulling drum-1 past equilibrium topples the whole column onto the floor.
        h.mouse("tenorm-drum-1", "tenorm-toy", PointerDown, (0.62, 0.745));
        for step in 1..=6 {
            let x = 0.62 + step as f32 * 0.045;
            let y = 0.745 + step as f32 * 0.009;
            h.mouse("tenorm-drum-1", "tenorm-toy", PointerMove, (x, y));
            h.app.surface_mut().tick(h.n * 16);
            h.commit();
        }
        h.mouse("tenorm-drum-1", "tenorm-toy", PointerUp, (0.89, 0.799));
        h.press("tenorm-drum-1");
        h.settle();
        // Verify genuine collapse: drum-2 fell and now carries the rebuild ARIA label.
        let drum2_label = h
            .app
            .surface()
            .store()
            .try_row::<Accessibility>(h.id("tenorm-drum-2"))
            .map(|a| a.label().to_owned());
        assert_eq!(drum2_label.as_deref(), Some("Rebuild Tenorm column"));
        h.visible("tenorm-capital");
        h.visible("tenorm-back-fx");

        // Tapping the fallen `§` capital reassembles the column bottom-to-top back to museum rest.
        // A stray mouse-down + drag-off on the capital or a fallen drum must never brick drags.
        assert!(!h.try_mouse("tenorm-capital", "tenorm-toy", PointerDown, (0.55, 0.70)));
        h.mouse("tenorm-drum-2", "tenorm-toy", PointerDown, (0.50, 0.80));
        h.press("tenorm-capital");
        h.settle();
        assert_eq!(h.aria_pressed("tenorm-drum-1"), Some(AriaTriState::False));
        assert!(h.find("tenorm-capital").is_none());
        assert!(h.find("tenorm-back-fx").is_none());
        assert!(h.find("tenorm-dust-fx").is_none());

        // Subsequent drum drag after a stray capital pointer-down still works cleanly.
        h.mouse("tenorm-drum-2", "tenorm-toy", PointerDown, (0.5, 0.56));
        h.mouse("tenorm-drum-2", "tenorm-toy", PointerMove, (0.62, 0.585));
        h.mouse("tenorm-drum-2", "tenorm-toy", PointerUp, (0.62, 0.585));
        h.settle();
        assert_eq!(h.aria_pressed("tenorm-drum-2"), Some(AriaTriState::True));
        h.press("tenorm-capital");
        h.settle();
        assert!(h.find("tenorm-capital").is_none());
        h.visible("tile-tenorm");
    }
}

#[test]
fn story_heroes_mount_interactive_project_objects_and_scope_keyboard() {
    let mut h = Harness::new(1080.);
    h.settle();
    for (tile, toy) in [
        ("tile-spacebar", "spacebar-toy"),
        ("tile-nativeview", "nativeview-toy"),
        ("tile-respond", "respond-toy"),
        ("tile-tenorm", "tenorm-toy"),
    ] {
        h.press(tile);
        assert!(
            h.find(tile).is_none(),
            "navigated away from home for {tile}"
        );
        h.visible(toy);
        if tile == "tile-tenorm" {
            // Suspended Home Spacebar must stay idle when typing on another route.
            h.settle();
            h.key(" ");
            assert_eq!(
                h.app.surface().tick_demand(h.n * 16),
                TickDemand::Idle,
                "suspended Home Spacebar should ignore keys on other routes"
            );
        }
        h.press("back");
        h.visible(tile);
    }
}

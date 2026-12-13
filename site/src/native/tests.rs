use super::App;
use nativeview::{
    abi::{EventBatchBuf, FrameId, NodeId, SurfaceId, TimestampUs},
    engine::{NvApp, StoreBackend, Viewport},
    headless::HeadlessBackend,
    interop::traits::SafeAreaInsets,
    modules::{slider::SliderEventBufExt, text_input::TextInputEventBufExt},
    tables::{TestIdExt, tables::TextContent},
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
    fn find(&self, key: &str) -> Option<NodeId> {
        self.app.surface().store().find_by_test_id(key)
    }
    fn id(&self, key: &str) -> NodeId {
        self.app
            .surface()
            .store()
            .get_by_test_id(key)
            .unwrap_or_else(|_| panic!("missing or duplicated {key}"))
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

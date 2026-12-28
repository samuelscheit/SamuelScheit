//! Interactive 3D project-card objects (Spacebar, NativeView, Respond, Tenorm).
//!
//! Each object composites tightly-cropped Blender Cycles renders from `site/artwork/parts.json`
//! inside a responsive square studio frame so the resting pose matches the cover art identically
//! on desktop tiles, compact phone tiles, and story hero posters, while letting pointer and
//! keyboard interactions drive real spring physics.

pub mod nativeview;
pub mod respond;
pub mod spacebar;
pub mod tenorm;

use super::*;
use ::nativeview::{
    abi::Dimension,
    interop::traits::{ReducedMotion, use_trait},
    modules::media_fit::ImageFit,
    reactive::untrack,
    tables::tables::PointerEvents,
    view::{EventCx, NodeRef},
};

/// A press that moves less than this distance (in logical pixels) counts as a click/tap.
pub const DRAG_FROM: f32 = 5.;

/// Hosts report a synthetic click shortly after `PointerUp`; ignore it so clicks don't double-fire.
pub const CLICK_AFTER_UP_US: u64 = 300_000;

/// Whether the user asked for reduced motion.
pub fn calm() -> bool {
    untrack(use_trait::<ReducedMotion>)
}

/// Covers the full bounds of its positioned parent.
pub fn fill() -> TypedStyle {
    TypedStyle::new()
        .position_absolute()
        .inset_top_px(0.)
        .inset_right_px(0.)
        .inset_bottom_px(0.)
        .inset_left_px(0.)
}

/// Where an interactive project object is mounted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Overlaid on a homepage project card (clicks outside hit targets still open the story).
    Card,
    /// Mounted inside the story page's hero poster frame.
    Hero,
}

/// Tightly cropped Blender part placed in normalized `[0..1]` studio-frame coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub path: &'static str,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Part {
    pub const fn new(path: &'static str, left: f32, top: f32, width: f32, height: f32) -> Self {
        Self {
            path,
            left,
            top,
            width,
            height,
        }
    }

    /// Percentage box inside the square studio frame.
    pub fn box_style(&self) -> TypedStyle {
        TypedStyle::new()
            .position_absolute()
            .inset_left(Dimension::Percent(self.left * 100.))
            .inset_top(Dimension::Percent(self.top * 100.))
            .width_pct(self.width * 100.)
            .height_pct(self.height * 100.)
            .pointer_events(PointerEvents::None)
    }

    /// Static non-moving image of this part.
    pub fn static_image(&self) -> ::nativeview::view::LeafNode {
        image(self.path, "", self.box_style(), ImageFit::Fill)
    }

    /// Image filling an animated wrapper positioned at `self.box_style()`.
    pub fn layer_image(&self) -> ::nativeview::view::LeafNode {
        image(
            self.path,
            "",
            fill()
                .width_pct(100.)
                .height_pct(100.)
                .pointer_events(PointerEvents::None),
            ImageFit::Fill,
        )
    }
}

/// Surface-space logical pixel coordinates of a pointer event.
///
/// Consistent across `PointerDown` (on a child hit target) and captured `PointerMove`/`PointerUp`
/// (on the capturing ancestor), with no dependency on layout-event timing.
pub fn pointer_xy(cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) -> (f32, f32) {
    (cx.event().x(), cx.event().y())
}

/// Deduplicates a synthetic `Press` that arrives right after `PointerUp`.
pub fn is_recent_pointer_up(up_at: Option<u64>, now: u64) -> bool {
    up_at.is_some_and(|up| now.saturating_sub(up) < CLICK_AFTER_UP_US)
}

/// Wraps a homepage `card` link with an interactive `stage` layer placed directly above it.
///
/// The `stage` keeps `pointer_events: none` on empty space so clicking anywhere on the card
/// outside the 3D object still navigates to the project story.
pub fn card_stage(card: Node, place: TypedStyle, stage: Node) -> Node {
    node(place.position_relative()).children((card, stage))
}

/// Active studio square side length in logical pixels (`min(width, height)`), matching
/// `ImageFit::Contain` for a `1:1` render.
pub fn studio_side(rect: Option<::nativeview::engine::LayoutRect>, fallback: f32) -> f32 {
    rect.filter(|r| r.width > 0. && r.height > 0.)
        .map_or(fallback, |r| r.width.min(r.height).max(1.))
}

/// Wrapper style for a toy stage overlay (`Card` sits above the tile link; `Hero` centers inside
/// the story poster frame).
pub fn stage_wrapper(placement: Placement) -> TypedStyle {
    match placement {
        Placement::Card => fill().pointer_events(PointerEvents::None).z_index(4),
        Placement::Hero => fill()
            .display(Display::Flex)
            .align_items(FlexAlign::Center)
            .justify_content(FlexJustify::Center)
            .pointer_events(PointerEvents::None),
    }
}

/// Builds the exact `1:1` contained square style inside a parent whose box is measured by
/// `outer_rect`.
///
/// On web (`web_shell == true`), CSS container query units (`min(100cqw, 100cqh)`) produce a
/// pixel-exact square on SSR Frame 0 with zero layout shift on hydration; on native hosts, Taffy
/// sizes the square from `outer_rect`.
pub fn square_node(
    outer_rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
    web_shell: bool,
    child: impl View + 'static,
) -> Node {
    if web_shell {
        node(
            TypedStyle::new()
                .position_relative()
                .width(Dimension::Cqw(100.))
                .max_width(Dimension::Cqh(100.))
                .height(Dimension::Cqh(100.))
                .max_height(Dimension::Cqw(100.))
                .pointer_events(PointerEvents::None),
        )
        .child(child)
    } else {
        Node::new()
            .style(move || {
                let base = TypedStyle::new()
                    .position_relative()
                    .pointer_events(PointerEvents::None);
                if let Some(r) = outer_rect.get()
                    && r.width > 0.
                    && r.height > 0.
                {
                    let side = r.width.min(r.height);
                    base.width_px(side).height_px(side)
                } else {
                    base.height_pct(100.).aspect_ratio(1.).max_width_pct(100.)
                }
            })
            .child(child)
    }
}

/// Square `1:1` studio container centered inside `outer`, guaranteed to match `ImageFit::Contain`
/// for a 1080×1080 render across every desktop, tablet, and phone aspect ratio.
pub fn studio_square(
    outer: TypedStyle,
    outer_ref: NodeRef,
    outer_rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
    web_shell: bool,
    test_id: &'static str,
    inner: Node,
) -> Node {
    let square = square_node(outer_rect, web_shell, inner).test_id(test_id);
    let mut wrap = outer
        .display(Display::Flex)
        .align_items(FlexAlign::Center)
        .justify_content(FlexJustify::Center)
        .pointer_events(PointerEvents::None);
    if web_shell {
        wrap = wrap.container_size();
    }
    node(wrap).node_ref(outer_ref).child(square)
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn browser_visible_rect(test_id: &str) -> Option<::nativeview::engine::LayoutRect> {
    use wasm_bindgen::JsCast;
    let doc = web_sys::window()?.document()?;
    let sel = format!(r#"[data-nv-test-id="{test_id}"], [data-testid="{test_id}"]"#);
    let list = doc.query_selector_all(&sel).ok()?;
    for i in 0..list.length() {
        let Some(el) = list
            .item(i)
            .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
        else {
            continue;
        };
        let r = el.get_bounding_client_rect();
        if r.width() > 0. && r.height() > 0. {
            // Walk up past owned `data-nv-id` nodes to the mount root so `(x, y)` matches
            // `Sample::new`'s post-scroll `client - root_origin` coordinates verbatim.
            let mut cur = el;
            while let Some(p) = cur.parent_element() {
                if p.has_attribute("data-nv-id") {
                    cur = p;
                } else {
                    let rr = p.get_bounding_client_rect();
                    return Some(::nativeview::engine::LayoutRect {
                        x: (r.left() - rr.left()) as f32,
                        y: (r.top() - rr.top()) as f32,
                        width: r.width() as f32,
                        height: r.height() as f32,
                    });
                }
            }
            return Some(::nativeview::engine::LayoutRect {
                x: r.left() as f32,
                y: r.top() as f32,
                width: r.width() as f32,
                height: r.height() as f32,
            });
        }
    }
    None
}

/// Resolves the live post-scroll bounding rect of a toy stage (`test_id`) in mount-root surface
/// space (`client - root_origin`).
///
/// On browsers (`wasm32`), `LayoutEvent::Layout` (`use_node_rect`) reports pre-scroll layout
/// coordinates while uncaptured hover `PointerMove`/`PointerEnter` carry `norm: None` and
/// post-scroll `client - root_origin` coordinates. Reading the visible element's live bounding
/// rect relative to the mount root keeps hover projection exact at any scroll offset; on native
/// and headless hosts `stage_rect` already shares pointer space.
pub fn live_stage_rect(
    test_id: &str,
    stage_rect: Option<::nativeview::engine::LayoutRect>,
) -> Option<::nativeview::engine::LayoutRect> {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    {
        if let Some(r) = browser_visible_rect(test_id) {
            return Some(r);
        }
    }
    let _ = test_id;
    stage_rect
}

/// One-shot calm inactivity timer shared across zero-chrome project cards.
///
/// Costs zero animation frames while waiting: uses a single reusable `Closure` with
/// `window.setTimeout` in browsers (zero leak across cancel/re-arm cycles),
/// `FrameJobHandle::request_after` (`TickDemand::AfterMs`) on native apps, and stays dormant in
/// headless tests (`cfg(test)`) so `Harness::settle()` observes true `TickDemand::Idle`.
#[derive(Clone)]
pub struct IdleTimer {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    inner: Rc<web_timer::WebIdleTimer>,
    #[cfg(all(
        not(all(feature = "browser", target_arch = "wasm32")),
        feature = "native"
    ))]
    job: Option<::nativeview::view::FrameJobHandle>,
}

impl IdleTimer {
    pub fn new(on_fire: impl Fn() + 'static) -> Self {
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        {
            Self {
                inner: web_timer::WebIdleTimer::new(on_fire),
            }
        }
        #[cfg(all(
            not(all(feature = "browser", target_arch = "wasm32")),
            feature = "native"
        ))]
        {
            struct Job(Box<dyn Fn()>);
            impl ::nativeview::view::FrameJob for Job {
                fn share(&self) -> ::nativeview::view::FrameShare {
                    ::nativeview::view::FrameShare {
                        budget_us: 2_000,
                        max_steps: 1,
                    }
                }
                fn step(
                    &self,
                    _cx: &mut ::nativeview::view::MountCx<'_>,
                ) -> ::nativeview::view::FrameStep {
                    (self.0)();
                    ::nativeview::view::FrameStep::Done
                }
            }
            // In headless `Harness` tests we keep the job dormant so `settle()` reaches `Idle`
            // immediately without waiting 6 real seconds; `idle_timer_native_api_is_safe` verifies
            // `IdleTimer::new`/`arm`/`cancel` under `cfg(test)`.
            let job = if cfg!(test) {
                None
            } else {
                ::nativeview::view::register_frame_job(Job(Box::new(on_fire)))
            };
            Self { job }
        }
        #[cfg(not(any(all(feature = "browser", target_arch = "wasm32"), feature = "native")))]
        {
            let _ = on_fire;
            Self {}
        }
    }

    pub fn arm(&self, delay_ms: u32) {
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        self.inner.arm(delay_ms);
        #[cfg(all(
            not(all(feature = "browser", target_arch = "wasm32")),
            feature = "native"
        ))]
        if let Some(job) = &self.job {
            // Cancel first so shortening an existing delay always wakes the host scheduler.
            job.cancel();
            job.request_after(delay_ms);
        }
        #[cfg(not(any(all(feature = "browser", target_arch = "wasm32"), feature = "native")))]
        let _ = delay_ms;
    }

    pub fn cancel(&self) {
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        self.inner.cancel();
        #[cfg(all(
            not(all(feature = "browser", target_arch = "wasm32")),
            feature = "native"
        ))]
        if let Some(job) = &self.job {
            job.cancel();
        }
    }
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
mod web_timer {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };
    use wasm_bindgen::{JsCast, closure::Closure};

    pub struct WebIdleTimer {
        handle: Cell<Option<i32>>,
        cb: RefCell<Option<Closure<dyn FnMut()>>>,
    }

    impl WebIdleTimer {
        pub fn new(on_fire: impl Fn() + 'static) -> Rc<Self> {
            let this = Rc::new(Self {
                handle: Cell::new(None),
                cb: RefCell::new(None),
            });
            // Single reusable JS callback owned by `WebIdleTimer` and dropped cleanly on scope
            // cleanup — zero Wasm closure leaks regardless of how often `arm`/`cancel` run.
            let weak = Rc::downgrade(&this);
            let closure = Closure::<dyn FnMut()>::new(move || {
                if let Some(live) = weak.upgrade() {
                    live.handle.set(None);
                    on_fire();
                }
            });
            *this.cb.borrow_mut() = Some(closure);
            let gone = Rc::downgrade(&this);
            ::nativeview::reactive::on_cleanup(move || {
                if let Some(live) = gone.upgrade() {
                    live.cancel();
                    *live.cb.borrow_mut() = None;
                }
            });
            this
        }

        pub fn cancel(&self) {
            if let Some(id) = self.handle.take()
                && let Some(win) = web_sys::window()
            {
                win.clear_timeout_with_handle(id);
            }
        }

        pub fn arm(&self, delay_ms: u32) {
            self.cancel();
            let Some(win) = web_sys::window() else {
                return;
            };
            let guard = self.cb.borrow();
            let Some(cb) = guard.as_ref() else {
                return;
            };
            if let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                delay_ms as i32,
            ) {
                self.handle.set(Some(id));
            }
        }
    }
}

#[cfg(all(test, feature = "native"))]
mod idle_timer_tests {
    use super::IdleTimer;

    #[test]
    fn idle_timer_native_api_is_safe() {
        let timer = IdleTimer::new(|| {});
        timer.arm(6_000);
        timer.arm(500);
        timer.cancel();
    }
}

/// Synthesize a crisp, quiet mechanical keycap click via Web Audio in the browser when sound is
/// explicitly turned on by the visitor. Zero audio files, zero `eval`, no-op on native/SSR.
pub fn play_key_thock(deep: bool) {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    web_audio::thock(deep);
    #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
    let _ = deep;
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
mod web_audio {
    use js_sys::{Array, Function, Reflect};
    use std::cell::{Cell, RefCell};
    use wasm_bindgen::{JsValue, closure::Closure};

    type ResumeCb = Closure<dyn FnMut(JsValue)>;

    thread_local! {
        static CTX: RefCell<Option<JsValue>> = const { RefCell::new(None) };
        static PENDING_DEEP: Cell<Option<bool>> = const { Cell::new(None) };
        static RESUME_OK: RefCell<Option<ResumeCb>> = const { RefCell::new(None) };
        static RESUME_ERR: RefCell<Option<ResumeCb>> = const { RefCell::new(None) };
    }

    fn state_str(ctx: &JsValue) -> Option<String> {
        Reflect::get(ctx, &JsValue::from_str("state"))
            .ok()
            .and_then(|v| v.as_string())
    }

    fn get_or_create_ctx() -> Option<JsValue> {
        CTX.with(|slot| {
            if let Some(existing) = slot.borrow().as_ref()
                && state_str(existing).as_deref() != Some("closed")
            {
                return Some(existing.clone());
            }
            let win = web_sys::window()?;
            let ctor = Reflect::get(&win, &JsValue::from_str("AudioContext"))
                .ok()
                .filter(|v| v.is_function())
                .or_else(|| {
                    Reflect::get(&win, &JsValue::from_str("webkitAudioContext"))
                        .ok()
                        .filter(|v| v.is_function())
                })?;
            let ctor_fn = Function::from(ctor);
            let ctx = Reflect::construct(&ctor_fn, &Array::new()).ok()?;
            *slot.borrow_mut() = Some(ctx.clone());
            Some(ctx)
        })
    }

    fn call(target: &JsValue, method: &str, args: &[JsValue]) -> Option<JsValue> {
        let f = Reflect::get(target, &JsValue::from_str(method)).ok()?;
        let func = Function::from(f);
        let arr = Array::new();
        for a in args {
            arr.push(a);
        }
        Reflect::apply(&func, target, &arr).ok()
    }

    #[allow(clippy::too_many_arguments)]
    fn schedule_layer(
        ctx: &JsValue,
        dest: &JsValue,
        wave: &str,
        f0: f64,
        f1: f64,
        peak: f64,
        attack: f64,
        decay: f64,
        start: f64,
    ) {
        let Some(osc) = call(ctx, "createOscillator", &[]) else {
            return;
        };
        let Some(gain) = call(ctx, "createGain", &[]) else {
            return;
        };
        let _ = Reflect::set(&osc, &JsValue::from_str("type"), &JsValue::from_str(wave));
        if let Ok(freq) = Reflect::get(&osc, &JsValue::from_str("frequency")) {
            let _ = call(
                &freq,
                "setValueAtTime",
                &[JsValue::from_f64(f0), JsValue::from_f64(start)],
            );
            let _ = call(
                &freq,
                "exponentialRampToValueAtTime",
                &[JsValue::from_f64(f1), JsValue::from_f64(start + decay)],
            );
        }
        if let Ok(g) = Reflect::get(&gain, &JsValue::from_str("gain")) {
            let _ = call(
                &g,
                "setValueAtTime",
                &[JsValue::from_f64(0.0001), JsValue::from_f64(start)],
            );
            let _ = call(
                &g,
                "exponentialRampToValueAtTime",
                &[JsValue::from_f64(peak), JsValue::from_f64(start + attack)],
            );
            let _ = call(
                &g,
                "exponentialRampToValueAtTime",
                &[JsValue::from_f64(0.0001), JsValue::from_f64(start + decay)],
            );
        }
        let _ = call(&osc, "connect", std::slice::from_ref(&gain));
        let _ = call(&gain, "connect", std::slice::from_ref(dest));
        let _ = call(&osc, "start", &[JsValue::from_f64(start)]);
        let _ = call(&osc, "stop", &[JsValue::from_f64(start + decay + 0.008)]);
    }

    fn schedule_click(ctx: &JsValue, deep: bool) {
        let now = Reflect::get(ctx, &JsValue::from_str("currentTime"))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.);
        let Some(dest) = Reflect::get(ctx, &JsValue::from_str("destination")).ok() else {
            return;
        };

        // 1. Tactile MX leaf transient (~2200 -> 850 Hz ultra-short 6ms sine tick).
        schedule_layer(
            ctx,
            &dest,
            "sine",
            2200.,
            850.,
            if deep { 0.048 } else { 0.056 },
            0.001,
            0.006,
            now,
        );

        // 2. Hollow PBT cavity body thock (deep Spacebar cavity vs crisp 1u keycap).
        let (body_f0, body_f1, body_peak, body_decay) = if deep {
            (175., 60., 0.145, 0.044)
        } else {
            (315., 125., 0.105, 0.032)
        };
        schedule_layer(
            ctx,
            &dest,
            "triangle",
            body_f0,
            body_f1,
            body_peak,
            0.0025,
            body_decay,
            now + 0.0015,
        );

        // 3. Subtle bottom-out / stabilizer wire shimmer harmonic.
        let (wire_f0, wire_f1, wire_peak, wire_decay) = if deep {
            (620., 280., 0.028, 0.024)
        } else {
            (760., 350., 0.018, 0.016)
        };
        schedule_layer(
            ctx,
            &dest,
            "sine",
            wire_f0,
            wire_f1,
            wire_peak,
            0.002,
            wire_decay,
            now + 0.004,
        );
    }

    fn resume_callbacks() -> (JsValue, JsValue) {
        let ok = RESUME_OK.with(|slot| {
            let mut slot = slot.borrow_mut();
            let cb = slot.get_or_insert_with(|| {
                Closure::wrap(Box::new(|_: JsValue| {
                    let Some(deep) = PENDING_DEEP.with(|p| p.take()) else {
                        return;
                    };
                    CTX.with(|c| {
                        if let Some(ctx) = c.borrow().as_ref() {
                            schedule_click(ctx, deep);
                        }
                    });
                }) as Box<dyn FnMut(JsValue)>)
            });
            let js: &JsValue = cb.as_ref();
            js.clone()
        });
        let err = RESUME_ERR.with(|slot| {
            let mut slot = slot.borrow_mut();
            let cb = slot.get_or_insert_with(|| {
                Closure::wrap(Box::new(|_: JsValue| {
                    PENDING_DEEP.with(|p| p.set(None));
                }) as Box<dyn FnMut(JsValue)>)
            });
            let js: &JsValue = cb.as_ref();
            js.clone()
        });
        (ok, err)
    }

    pub fn thock(deep: bool) {
        let Some(ctx) = get_or_create_ctx() else {
            return;
        };
        if state_str(&ctx).as_deref() == Some("running") {
            schedule_click(&ctx, deep);
            return;
        }
        PENDING_DEEP.with(|p| p.set(Some(deep)));
        if let Some(promise) = call(&ctx, "resume", &[]) {
            let (on_ok, on_err) = resume_callbacks();
            let _ = call(&promise, "then", &[on_ok, on_err]);
        }
    }
}

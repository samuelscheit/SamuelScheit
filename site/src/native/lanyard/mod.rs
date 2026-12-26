//! The Myrodex badge hanging in its project card: drag it, throw it, or press it to turn it over.
//! The motion is `nativeview::physics::Tether`; this module places it, draws it and feeds it input.
mod pass;
mod stamps;
mod strap;

use super::*;
use nativeview::{
    abi::{Dimension, InteractionEvent},
    interop::traits::{ReducedMotion, use_trait},
    modules::media_fit::ImageFit,
    physics::{Tether, TetherPose, TetherSpec},
    reactive::{Memo, untrack},
    tables::{
        TouchAction,
        paint::GradientStop,
        tables::{AriaTriState, PointerEvents, UserSelect},
    },
    view::{
        EventCx, FrameLoop, LeafNode, NodeRef, Prop, table_value, use_frame_loop, use_node_rect,
        use_node_ref,
    },
};
use nativeview_svg::SvgValue;
use pass::Pass;
use std::cell::{Cell, RefCell};
use strap::{SEGMENTS, Strap};

/// Both pictures of the badge are 780 × 1160 at this scale; the pivot is the top of the clip.
const SCALE: f32 = 0.21;
const PICTURE: (f32, f32) = (780. * SCALE, 1160. * SCALE);
const PIVOT_Y: f32 = 24. * SCALE;
/// Card, slot in the card, and the same on a phone. The badge is laid out for the large card.
const SLOT_X: f32 = 0.755;
const SLOT_Y: f32 = 13.;
const PHONE_SCALE: f32 = 0.714;
const PHONE_BELOW: f32 = 300.;
/// A press that moves less than this turns the badge over instead of dragging it.
const DRAG_FROM: f32 = 5.;
/// The click a host reports for a pointer that just went up comes within this time.
const CLICK_AFTER_UP_US: u64 = 300_000;

fn spec() -> TetherSpec {
    TetherSpec::new(63., 740. * SCALE, 1118. * SCALE)
}

#[derive(Clone, Copy, PartialEq)]
struct Scene {
    pose: TetherPose,
    strap: Strap,
}

impl Scene {
    fn of(tether: &Tether<SEGMENTS>) -> Self {
        let pose = tether.pose();
        let mut nodes = [(0., 0.); SEGMENTS + 1];
        nodes
            .iter_mut()
            .zip(tether.strap())
            .for_each(|(n, p)| *n = p);
        Self {
            pose,
            strap: Strap {
                nodes,
                swing: pose.rotate_deg,
                twist: pose.rotate_y_deg,
                stretch: tether.stretch(),
            },
        }
    }
}

/// A pointer that is down on the badge.
#[derive(Clone, Copy)]
struct Hand {
    pointer: u32,
    from: (f32, f32),
}

#[derive(Clone)]
struct Lanyard {
    tether: Rc<RefCell<Tether<SEGMENTS>>>,
    scene: LocalSignal<Scene>,
    held: LocalSignal<bool>,
    pass: LocalSignal<Option<Pass>>,
    frames: FrameLoop,
    hand: Rc<Cell<Option<Hand>>>,
    /// When a pointer last went up.
    up_at: Rc<Cell<Option<u64>>>,
    stage: NodeRef,
    size: nativeview::reactive::ReadSignal<Option<nativeview::engine::LayoutRect>>,
}

impl Lanyard {
    fn new() -> Self {
        let tether = Rc::new(RefCell::new(Tether::new(spec())));
        let scene = LocalSignal::new(Scene::of(&tether.borrow()));
        let moved = Rc::clone(&tether);
        let frames = use_frame_loop(move |dt| {
            let mut tether = moved.borrow_mut();
            let goes_on = tether.step(dt);
            scene.set_if_changed(Scene::of(&tether));
            goes_on
        });
        let stage = use_node_ref();
        let this = Self {
            tether,
            scene,
            held: LocalSignal::new(false),
            pass: LocalSignal::new(None),
            frames,
            hand: Rc::default(),
            up_at: Rc::default(),
            stage,
            size: use_node_rect(stage),
        };
        // Counted when the badge is there, not when its back is first looked at.
        Pass::issue();
        // It is still swinging when you arrive.
        this.nudge(-520.);
        this
    }

    fn change(&self, f: impl FnOnce(&mut Tether<SEGMENTS>)) {
        f(&mut self.tether.borrow_mut());
        self.frames.start();
    }

    fn nudge(&self, speed: f32) {
        if !calm() && !self.tether.borrow().is_held() {
            self.change(|t| t.push(speed, 0.));
        }
    }

    fn turn(&self) {
        let turned = !self.tether.borrow().is_turned();
        if turned {
            self.pass.set(Pass::now(self.pass.with(Option::is_some)));
        }
        self.change(|t| t.turn(turned));
        if calm() {
            self.tether.borrow_mut().settle();
            self.scene.set(Scene::of(&self.tether.borrow()));
        } else {
            self.nudge(if turned { 60. } else { -60. });
        }
    }

    /// Where the pointer is, relative to the slot and in the units of the badge. The stage takes
    /// the pointer, so its position is known however the badge is turned and the page scrolled.
    fn point(&self, cx: &EventCx<'_, nativeview::store::ValidatedEvent<'_>>) -> Option<(f32, f32)> {
        let (x, y) = (cx.event().target_norm_x()?, cx.event().target_norm_y()?);
        let size = self.size.peek()?;
        let scale = if size.height < PHONE_BELOW {
            PHONE_SCALE
        } else {
            1.
        };
        Some((
            (x - SLOT_X) * size.width / scale,
            (y * size.height - SLOT_Y) / scale,
        ))
    }

    fn down(&self, cx: &mut EventCx<'_, nativeview::store::ValidatedEvent<'_>>) {
        if cx.event().pointer_button() != 0 || self.hand.get().is_some() {
            return;
        }
        if let Some(from) = self.point(cx) {
            self.hand.set(Some(Hand {
                pointer: cx.event().pointer_id(),
                from,
            }));
        }
    }

    fn drag(&self, cx: &mut EventCx<'_, nativeview::store::ValidatedEvent<'_>>) {
        let Some(hand) = self
            .hand
            .get()
            .filter(|h| h.pointer == cx.event().pointer_id())
        else {
            return;
        };
        let Some((x, y)) = self.point(cx) else { return };
        if !self.held.peek() {
            if (x - hand.from.0).hypot(y - hand.from.1) < DRAG_FROM {
                return;
            }
            self.held.set(true);
            self.change(|t| t.grab(hand.from.0, hand.from.1));
        }
        self.change(|t| t.drag(x, y));
    }

    /// A press without a pointer: the keyboard, or an assistive technology.
    fn press(&self, now: u64) {
        let clicked = |up: u64| now.saturating_sub(up) < CLICK_AFTER_UP_US;
        if !self.up_at.take().is_some_and(clicked) {
            self.turn();
        }
    }

    /// The pointer went up, or was taken away.
    fn up(&self, cx: &EventCx<'_, nativeview::store::ValidatedEvent<'_>>, taken: bool) {
        let pointer = cx.event().pointer_id();
        if self.hand.get().is_none_or(|h| h.pointer != pointer) {
            return;
        }
        self.hand.set(None);
        self.up_at.set(Some(cx.event().timestamp().0));
        if self.held.peek() {
            self.held.set(false);
            self.change(Tether::release);
        } else if !taken {
            self.turn();
        }
    }
}

fn calm() -> bool {
    untrack(use_trait::<ReducedMotion>)
}

fn fill() -> TypedStyle {
    TypedStyle::new()
        .position_absolute()
        .inset_top_px(0.)
        .inset_right_px(0.)
        .inset_bottom_px(0.)
        .inset_left_px(0.)
}

impl Ui {
    /// `card` with the badge hanging in front of it. The badge can leave the card.
    pub fn with_lanyard(&self, card: Node, place: TypedStyle) -> Node {
        let l = Lanyard::new();
        let stage = {
            let [down, moved, up, cancel, lost] = std::array::from_fn(|_| l.clone());
            node(
                fill()
                    .pointer_events(PointerEvents::None)
                    .capture_on_primary_down()
                    .z_index(4),
            )
            .node_ref(l.stage)
            .test_id("lanyard")
            .on_pointer(InteractionEvent::PointerDown, move |cx| down.down(cx))
            .on_pointer(InteractionEvent::PointerMove, move |cx| moved.drag(cx))
            .on_pointer(InteractionEvent::PointerUp, move |cx| up.up(cx, false))
            .on_pointer(InteractionEvent::PointerCancel, move |cx| {
                cancel.up(cx, true)
            })
            .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
                lost.up(cx, true)
            })
            .child(self.hanging(&l))
        };
        let passed = l.clone();
        node(place.position_relative())
            .on_pointer(InteractionEvent::PointerEnter, move |_| passed.nudge(45.))
            .children((card, stage))
    }

    /// Everything that hangs from the slot, which is a point.
    fn hanging(&self, l: &Lanyard) -> Node {
        let slot = node(
            TypedStyle::new()
                .position_absolute()
                .inset_left_px(-23.)
                .inset_top_px(-3.5)
                .width_px(46.)
                .height_px(7.)
                .border_radius(4.)
                .bg(rgb(0x12062a)),
        );
        let scene = l.scene;
        let picture = Memo::new(move || scene.get().strap.picture());
        let strap = LeafNode::new()
            .aria(AriaProps::new().hidden(true))
            .with(table_value::<SvgValue, _>(Prop::Derived(Box::new(
                move || SvgValue {
                    picture: Some(picture.get()),
                    tint: None,
                    mirror_directional: false,
                },
            ))))
            .style(move || {
                let (x, y, w, h) = picture.with(|p| p.view_box);
                TypedStyle::new()
                    .position_absolute()
                    .inset_left_px(0.)
                    .inset_top_px(0.)
                    .width_px(w)
                    .height_px(h)
                    .translate(x, y)
            });
        node(
            TypedStyle::new()
                .position_absolute()
                .inset_left(Dimension::Percent(SLOT_X * 100.))
                .inset_top_px(SLOT_Y)
                .width_px(0.)
                .height_px(0.)
                .transform_origin(0., 0.)
                .at_with(MediaQuery::compact(), |m| {
                    m.scale_xy(PHONE_SCALE, PHONE_SCALE)
                }),
        )
        .children((
            slot,
            node(TypedStyle::new().width_px(0.).height_px(0.).drop_shadow(
                -6.,
                13.,
                11.,
                rgba(0x1e043f, 140),
            ))
            .children((
                strap,
                node(
                    TypedStyle::new()
                        .width_px(0.)
                        .height_px(0.)
                        .perspective(900.),
                )
                .child(self.badge(l)),
            )),
        ))
    }

    fn badge(&self, l: &Lanyard) -> Node {
        let scene = l.scene;
        let body = move |inset: f32| {
            TypedStyle::new()
                .position_absolute()
                .inset_left_px(20. * SCALE + inset)
                .inset_top_px(165. * SCALE + inset)
                .width_px(740. * SCALE - 2. * inset)
                .height_px(977. * SCALE - 2. * inset)
                .border_radius(64. * SCALE)
        };
        // The sides, seen while it turns.
        let edges = (-4..=4)
            .map(|z| node(body(0.8).bg(rgb(0x4a14b8)).translate_z(z as f32)))
            .collect::<Vec<_>>();
        let glare = move || {
            let light = move || {
                let p = scene.get().pose;
                let at = p.rotate_y_deg.to_radians().sin() * 75. + p.rotate_deg.to_radians() * 60.;
                fill()
                    .inset_left_px(-140.)
                    .inset_right_px(-140.)
                    .linear_gradient(
                        112.,
                        [
                            GradientStop::new(0.42, rgba(0xffffff, 0)),
                            GradientStop::new(0.49, rgba(0xffffff, 66)),
                            GradientStop::new(0.54, rgba(0xffffff, 18)),
                            GradientStop::new(0.60, rgba(0xffffff, 0)),
                        ],
                    )
                    .translate((at - 12.).clamp(-60., 60.) * 4.3, 0.)
            };
            node(body(0.).overflow_clip()).child(Node::new().style(light))
        };
        let side = |path: &str| {
            image(
                path,
                "",
                fill().width_pct(100.).height_pct(100.),
                ImageFit::Fill,
            )
        };
        let face =
            |style: TypedStyle| node(style.backface_hidden().pointer_events(PointerEvents::None));
        let back = face(fill().translate_z(-5.).rotate_y(180.)).children((
            side("/media/art/myrodex-badge-back.webp"),
            pass::panel(l.pass),
            glare(),
        ));
        let front =
            face(fill().translate_z(5.)).children((side("/media/art/myrodex-badge.webp"), glare()));
        let (held, pass, pressed) = (l.held, l.pass, l.clone());
        let turned = move || {
            if scene.get().pose.rotate_y_deg > 90. {
                AriaTriState::True
            } else {
                AriaTriState::False
            }
        };
        let hit = Node::new()
            .style(move || {
                fill()
                    .translate_z(6.)
                    .border_radius(14.)
                    .pointer_events(PointerEvents::Auto)
                    .user_select(UserSelect::None)
                    .touch_action(TouchAction::NONE)
                    .cursor(if held.get() {
                        CursorKind::Grabbing
                    } else {
                        CursorKind::Grab
                    })
            })
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label(move || match pass.get() {
                        Some(p) => format!("Access badge. {}", p.spoken()),
                        None => "Access badge. Turn it over to see your visitor pass".to_owned(),
                    })
                    .pressed(turned),
            )
            .on_press(move |cx| pressed.press(cx.event().timestamp().0))
            .test_id("myrodex-badge");
        let mut parts = edges;
        parts.extend([back, front, hit]);
        Node::new()
            .style(move || {
                let p = scene.get().pose;
                TypedStyle::new()
                    .position_absolute()
                    .inset_left_px(-PICTURE.0 / 2.)
                    .inset_top_px(-PIVOT_Y)
                    .width_px(PICTURE.0)
                    .height_px(PICTURE.1)
                    .preserve_3d()
                    .transform_origin(0.5, PIVOT_Y / PICTURE.1)
                    .translate(p.x, p.y)
                    .rotate(p.rotate_deg)
                    .rotate_x(p.rotate_x_deg)
                    .rotate_y(p.rotate_y_deg)
            })
            .children(parts)
    }
}

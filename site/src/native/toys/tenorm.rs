//! Interactive Tenorm column: grab and pull any fluted marble drum out of the column. Pull
//! partway and stone friction resists before snapping back; pull past the support threshold and
//! the drums above plus the `§` roof tip and collapse ("remove a fact and the claim collapses").

use super::*;
use ::nativeview::{
    abi::{Dimension, InteractionEvent},
    physics::{RubberBandSpec, SpringSpec, SpringState},
    tables::{
        TouchAction,
        tables::{AriaTriState, PointerEvents, UserSelect, Visibility},
    },
    view::{EventCx, FrameLoop, NodeRef, use_frame_loop, use_node_rect, use_node_ref},
};
use std::cell::{Cell, RefCell};

const BASE: Part = Part::new(
    "/media/art/tenorm-base.webp",
    0.24352,
    0.67222,
    0.43333,
    0.32778,
);
const DRUMS: [Part; 3] = [
    Part::new(
        "/media/art/tenorm-drum-1.webp",
        0.27315,
        0.54074,
        0.42593,
        0.32593,
    ),
    Part::new(
        "/media/art/tenorm-drum-2.webp",
        0.30648,
        0.41111,
        0.41111,
        0.31852,
    ),
    Part::new(
        "/media/art/tenorm-drum-3.webp",
        0.34167,
        0.29630,
        0.39444,
        0.29630,
    ),
];
const CAPITAL: Part = Part::new(
    "/media/art/tenorm-capital.webp",
    0.22870,
    0.05926,
    0.70926,
    0.42778,
);

/// Unit lateral pull axis projected from the leaned column's local X axis (`parts.json`).
const PULL_X: f32 = 0.892;
const PULL_Y: f32 = 0.452;

/// Normalized horizontal pull distance (fraction of studio side) that collapses the column.
const COLLAPSE_AT: f32 = 0.175;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PiecePose {
    pub dx: f32,
    pub dy: f32,
    pub rot_deg: f32,
}

impl PiecePose {
    const REST: Self = Self {
        dx: 0.,
        dy: 0.,
        rot_deg: 0.,
    };
}

/// Pure rigid-body / spring model for the Tenorm pullable-drum column.
#[derive(Clone, Copy, Debug)]
pub struct TenormModel {
    /// Horizontal slide along `PULL_X/Y` for each of the 3 removable drums (in studio fractions).
    drum_slide: [SpringState; 3],
    /// Collapse progress (`0.0` = standing intact, `1.0` = fallen & tipped over).
    collapse: SpringState,
    /// Subtle live roof wobble while pulling a drum before collapse.
    wobble: SpringState,
    /// Which drum is currently being dragged (`0..3`).
    dragging: Option<usize>,
    /// Which drum was pulled out to trigger collapse, and the direction (`-1.0` or `+1.0`).
    pulled_drum: Option<(usize, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TenormPose {
    pub drums: [PiecePose; 3],
    pub capital: PiecePose,
    pub collapsed: bool,
    pub dragging: Option<usize>,
    pub pulled_drum: Option<usize>,
}

fn stone_spring() -> SpringSpec {
    SpringSpec::new(310., 25., 1.).with_rest_thresholds(0.002, 0.01)
}

fn fall_spring() -> SpringSpec {
    SpringSpec::new(145., 13., 1.).with_rest_thresholds(0.002, 0.01)
}

impl Default for TenormModel {
    fn default() -> Self {
        Self::new()
    }
}

impl TenormModel {
    pub fn new() -> Self {
        Self {
            drum_slide: [SpringState::settled(0.); 3],
            collapse: SpringState::settled(0.),
            wobble: SpringState::settled(0.),
            dragging: None,
            pulled_drum: None,
        }
    }

    pub fn begin_drag(&mut self, idx: usize) {
        if self.pulled_drum.is_some() {
            return;
        }
        self.dragging = Some(idx);
        self.drum_slide[idx].velocity = 0.;
    }

    /// Drag drum `idx` by pointer delta `(dx, dy)` in pixels relative to studio square `side`.
    pub fn drag(&mut self, dx: f32, dy: f32, side: f32) {
        let Some(idx) = self.dragging else { return };
        let scale = side.max(80.);
        let along = (dx * PULL_X + dy * PULL_Y) / scale;
        // Weighty stone friction past the pull threshold.
        let sign = along.signum();
        let mag = along.abs();
        let slide = if mag <= COLLAPSE_AT {
            along
        } else {
            let over_px = (mag - COLLAPSE_AT) * scale;
            let damped = RubberBandSpec::APPLE.forward(over_px, scale * 0.45) / scale;
            sign * (COLLAPSE_AT + damped)
        };
        self.drum_slide[idx].value = slide;
        self.drum_slide[idx].target = slide;
        // Overhead roof begins tipping visibly as you approach the support edge.
        let tension = (mag / COLLAPSE_AT).clamp(0., 1.25);
        self.wobble.retarget(-sign * tension * tension * 11.);
    }

    pub fn end_drag(&mut self) {
        let Some(idx) = self.dragging.take() else {
            return;
        };
        let slide = self.drum_slide[idx].value;
        if slide.abs() >= COLLAPSE_AT {
            let dir = if slide >= 0. { 1. } else { -1. };
            self.trigger_collapse(idx, dir);
        } else {
            self.drum_slide[idx].retarget(0.);
            self.wobble.retarget(0.);
        }
    }

    /// Tap/click a drum (accessible alternative to dragging): pulls it out to collapse, or rebuilds
    /// the column if already collapsed.
    pub fn tap_drum(&mut self, idx: usize) {
        if self.pulled_drum.is_some() {
            self.rebuild();
        } else {
            // Pull left for bottom/top, right for middle — looks lively and natural.
            let dir = if idx == 1 { -1. } else { 1. };
            self.trigger_collapse(idx, dir);
        }
    }

    pub fn trigger_collapse(&mut self, idx: usize, dir: f32) {
        let dir = if dir >= 0. { 1. } else { -1. };
        self.dragging = None;
        self.pulled_drum = Some((idx, dir));
        for (i, s) in self.drum_slide.iter_mut().enumerate() {
            if i == idx {
                s.retarget(dir * 0.34);
                s.velocity += dir * 1.4;
            } else {
                s.retarget(0.);
            }
        }
        self.collapse.retarget(1.);
        self.collapse.velocity = self.collapse.velocity.max(2.4);
        self.wobble.retarget(0.);
    }

    pub fn rebuild(&mut self) {
        self.dragging = None;
        self.pulled_drum = None;
        for s in &mut self.drum_slide {
            s.retarget(0.);
        }
        self.collapse.retarget(0.);
        self.wobble.retarget(0.);
    }

    pub fn step(&mut self, dt: f32, instant: bool) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        let ss = stone_spring();
        let fs = fall_spring();
        let mut active = false;

        for (i, s) in self.drum_slide.iter_mut().enumerate() {
            if self.dragging != Some(i) && !s.step_or_snap(&ss, dt, instant) {
                active = true;
            }
        }
        if !self.collapse.step_or_snap(&fs, dt, instant) {
            active = true;
        }
        if !self.wobble.step_or_snap(&ss, dt, instant) {
            active = true;
        }
        active
    }

    pub fn pose(&self) -> TenormPose {
        let c = self.collapse.value.clamp(0., 1.12);
        let wob = self.wobble.value;
        let mut drums = [PiecePose::REST; 3];

        let (removed, dir) = match self.pulled_drum {
            Some((idx, d)) => (Some(idx), d),
            None => (None, 1.),
        };

        for (i, out) in drums.iter_mut().enumerate() {
            let s = self.drum_slide[i].value;
            let mut dx = s * PULL_X;
            let mut dy = s * PULL_Y;
            let mut rot_deg = if removed == Some(i) {
                dir * c * 14.
            } else {
                0.
            };
            // Drums above the removed drum drop down and tilt toward the unsupported gap.
            if let Some(rem) = removed
                && i > rem
            {
                let rank = (i - rem) as f32;
                dx += -dir * c * (0.045 * rank);
                dy += c * (0.115 + 0.015 * rank);
                rot_deg += -dir * c * (14. + 6. * rank);
            } else if let Some(drag_i) = self.dragging
                && i > drag_i
            {
                rot_deg += wob * 0.45;
            }
            *out = PiecePose { dx, dy, rot_deg };
        }

        // The § capital roof tips dramatically when any drum is pulled out.
        let capital = if let Some(rem) = removed {
            let extra = (2 - rem) as f32 * 0.025;
            PiecePose {
                dx: -dir * c * (0.13 + extra),
                dy: c * (0.17 + extra),
                rot_deg: -dir * c * (36. + extra * 120.),
            }
        } else {
            PiecePose {
                dx: wob * 0.0028,
                dy: wob.abs() * 0.0012,
                rot_deg: wob,
            }
        };

        TenormPose {
            drums,
            capital,
            collapsed: self.pulled_drum.is_some(),
            dragging: self.dragging,
            pulled_drum: removed,
        }
    }
}

#[derive(Clone)]
struct TenormState {
    model: Rc<RefCell<TenormModel>>,
    pose: LocalSignal<TenormPose>,
    frames: FrameLoop,
    hand: Rc<Cell<Option<(usize, DragHand)>>>,
    up_at: Rc<[Cell<Option<u64>>; 3]>,
    stage: NodeRef,
    rect: ::nativeview::reactive::ReadSignal<Option<::nativeview::engine::LayoutRect>>,
}

impl TenormState {
    fn new() -> Self {
        let model = Rc::new(RefCell::new(TenormModel::new()));
        let pose = LocalSignal::new(model.borrow().pose());
        let moved = Rc::clone(&model);
        let frames = use_frame_loop(move |dt| {
            let mut m = moved.borrow_mut();
            let goes = m.step(dt, calm());
            pose.set_if_changed(m.pose());
            goes
        });
        let stage = use_node_ref();
        Self {
            model,
            pose,
            frames,
            hand: Rc::default(),
            up_at: Rc::new(std::array::from_fn(|_| Cell::new(None))),
            stage,
            rect: use_node_rect(stage),
        }
    }

    fn mutate(&self, f: impl FnOnce(&mut TenormModel)) {
        let mut m = self.model.borrow_mut();
        f(&mut m);
        let instant = calm();
        if instant {
            m.step(0.016, true);
        }
        self.pose.set_if_changed(m.pose());
        drop(m);
        if !instant {
            self.frames.start();
        }
    }

    fn drum_down(&self, idx: usize, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        if cx.event().pointer_button() != 0 || self.hand.get().is_some() {
            return;
        }
        self.hand.set(Some((
            idx,
            DragHand {
                pointer: cx.event().pointer_id(),
                start: pointer_xy(cx),
                dragged: false,
            },
        )));
    }

    fn moved(&self, cx: &mut EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>) {
        if self.pose.peek().collapsed {
            return;
        }
        let Some((idx, mut hand)) = self
            .hand
            .get()
            .filter(|(_, h)| h.pointer == cx.event().pointer_id())
        else {
            return;
        };
        let pt = pointer_xy(cx);
        let dx = pt.0 - hand.start.0;
        let dy = pt.1 - hand.start.1;
        if !hand.dragged {
            if dx.hypot(dy) < DRAG_FROM {
                return;
            }
            hand.dragged = true;
            self.hand.set(Some((idx, hand)));
            self.mutate(|m| m.begin_drag(idx));
        }
        let side = studio_side(self.rect.peek(), 280.);
        self.mutate(|m| m.drag(dx, dy, side));
    }

    fn up(&self, cx: &EventCx<'_, ::nativeview::store::ValidatedEvent<'_>>, cancelled: bool) {
        if !cancelled && cx.event().pointer_button() != 0 {
            return;
        }
        let ptr = cx.event().pointer_id();
        let Some((idx, hand)) = self.hand.get().filter(|(_, h)| h.pointer == ptr) else {
            return;
        };
        self.hand.set(None);
        self.up_at[idx].set(Some(cx.event().timestamp().0));
        if hand.dragged {
            self.mutate(TenormModel::end_drag);
        } else if !cancelled {
            self.mutate(|m| m.tap_drum(idx));
        }
    }

    fn press(&self, idx: usize, now: u64) {
        if !is_recent_pointer_up(self.up_at[idx].take(), now) {
            self.mutate(|m| m.tap_drum(idx));
        }
    }
}

impl Ui {
    /// Homepage Tenorm card: base shaft clipped flush to the card's bottom edge, pullable drums
    /// and tipping `§` roof floating cleanly in front so collapsed parts can break the card edge.
    pub fn with_tenorm(&self, card: Node, place: TypedStyle) -> Node {
        let art_box = || {
            col(0.)
                .position_absolute()
                .width_pct(69.)
                .height_pct(90.)
                .inset_right(Dimension::Percent(-7.))
                .inset_top(Dimension::Percent(15.))
                .at_with(MediaQuery::compact(), |m| {
                    m.width_pct(66.).inset_top(Dimension::Percent(18.))
                })
                .drop_shadow(-12., 22., 18., rgba(0xaf4012, 41))
        };
        let stage = self.tenorm_stage(art_box(), art_box(), Placement::Card);
        card_stage(card, place, stage)
    }

    /// Story-hero interactive Tenorm column.
    pub fn tenorm_hero(&self) -> Node {
        let art_box = || {
            col(0.)
                .position_relative()
                .width_pct(94.)
                .height_pct(90.)
                .margin_top(16.)
                .drop_shadow(-12., 22., 18., rgba(0xaf4012, 41))
        };
        self.tenorm_stage(art_box(), art_box(), Placement::Hero)
    }

    fn tenorm_stage(
        &self,
        art_box: TypedStyle,
        clipped_base_box: TypedStyle,
        placement: Placement,
    ) -> Node {
        let tm = TenormState::new();
        let pose = tm.pose;
        let rect = tm.rect;

        let make_drum = |idx: usize| {
            let part = DRUMS[idx];
            let vis = Node::new()
                .style(move || {
                    let p = pose.get().drums[idx];
                    let side = studio_side(rect.get(), 280.);
                    part.box_style()
                        .translate(p.dx * side, p.dy * side)
                        .rotate(p.rot_deg)
                })
                .child(part.layer_image());

            let down = tm.clone();
            let pressed = tm.clone();
            let hit = Node::new()
                .style(move || {
                    let cur = pose.get();
                    let p = cur.drums[idx];
                    let side = studio_side(rect.get(), 280.);
                    TypedStyle::new()
                        .position_absolute()
                        .inset_left(Dimension::Percent((part.left + part.width * 0.08) * 100.))
                        .inset_top(Dimension::Percent((part.top + part.height * 0.36) * 100.))
                        .width_pct(part.width * 84.)
                        .height_pct(part.height * 56.)
                        .border_radius(12.)
                        .pointer_events(PointerEvents::Auto)
                        .user_select(UserSelect::None)
                        .touch_action(TouchAction::NONE)
                        .cursor(if cur.dragging == Some(idx) {
                            CursorKind::Grabbing
                        } else if cur.collapsed {
                            CursorKind::Pointer
                        } else {
                            CursorKind::Grab
                        })
                        .translate(p.dx * side, p.dy * side)
                        .rotate(p.rot_deg)
                })
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Button)
                        .label(move || {
                            if pose.get().collapsed {
                                "Rebuild Tenorm column".to_owned()
                            } else {
                                format!("Column drum {}. Drag or press to pull out a fact", idx + 1)
                            }
                        })
                        .pressed(move || {
                            if pose.get().pulled_drum == Some(idx) {
                                AriaTriState::True
                            } else {
                                AriaTriState::False
                            }
                        }),
                )
                .test_id(format!("tenorm-drum-{}", idx + 1))
                .on_pointer(InteractionEvent::PointerDown, move |cx| {
                    down.drum_down(idx, cx)
                })
                .on_press(move |cx| pressed.press(idx, cx.event().timestamp().0));

            (vis, hit)
        };

        let (d0_vis, d0_hit) = make_drum(0);
        let (d1_vis, d1_hit) = make_drum(1);
        let (d2_vis, d2_hit) = make_drum(2);

        let capital_vis = Node::new()
            .style(move || {
                let p = pose.get().capital;
                let side = studio_side(rect.get(), 280.);
                CAPITAL
                    .box_style()
                    .transform_origin(0.46, 0.78)
                    .translate(p.dx * side, p.dy * side)
                    .rotate(p.rot_deg)
            })
            .child(CAPITAL.layer_image());

        let rebuild_click = tm.clone();
        let rebuild_pill = Node::new()
            .style(move || {
                let collapsed = pose.get().collapsed;
                row(4.)
                    .position_absolute()
                    .inset_bottom_px(12.)
                    .inset_right_px(12.)
                    .padding_xy(9., 5.)
                    .border_radius(999.)
                    .bg(rgba(0x572414, 232))
                    .text_color(rgb(0xffebdc))
                    .opacity(if collapsed { 1. } else { 0. })
                    .visibility(if collapsed {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    })
                    .pointer_events(if collapsed {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    })
                    .cursor(CursorKind::Pointer)
                    .z_index(5)
            })
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .hidden(move || !pose.get().collapsed)
                    .label("Claim collapsed. Rebuild Tenorm column".to_owned()),
            )
            .test_id("tenorm-rebuild")
            .on_press(move |_| rebuild_click.mutate(TenormModel::rebuild))
            .child(text("Claim collapsed · Rebuild", 11., 580, rgb(0xffebdc)));

        let [moved, up, cancel, lost] = std::array::from_fn(|_| tm.clone());
        let inner = node(
            fill()
                .pointer_events(PointerEvents::None)
                .capture_on_primary_down(),
        )
        .on_pointer(InteractionEvent::PointerMove, move |cx| moved.moved(cx))
        .on_pointer(InteractionEvent::PointerUp, move |cx| up.up(cx, false))
        .on_pointer(InteractionEvent::PointerCancel, move |cx| {
            cancel.up(cx, true)
        })
        .on_pointer(InteractionEvent::LostPointerCapture, move |cx| {
            lost.up(cx, true)
        })
        .children((d0_vis, d1_vis, d2_vis, capital_vis, d0_hit, d1_hit, d2_hit));

        let square = studio_square(
            art_box,
            tm.stage,
            tm.rect,
            self.web_shell,
            "tenorm-toy",
            inner,
        );

        // Clip only the flat-cut stationary base flush with the rounded frame border while letting
        // pulled drums and the tipping `§` roof break out cleanly.
        let base_sq = square_node(tm.rect, self.web_shell, BASE.static_image());
        let mut base_wrap = clipped_base_box
            .display(Display::Flex)
            .align_items(FlexAlign::Center)
            .justify_content(FlexJustify::Center)
            .pointer_events(PointerEvents::None);
        if self.web_shell {
            base_wrap = base_wrap.container_size();
        }
        let positioned = node(base_wrap).child(base_sq);
        let clip = match placement {
            Placement::Card => fill()
                .border_radius(22.)
                .at_with(MediaQuery::compact(), |m| m.border_radius(18.))
                .overflow_clip()
                .pointer_events(PointerEvents::None),
            Placement::Hero => fill()
                .display(Display::Flex)
                .align_items(FlexAlign::Center)
                .justify_content(FlexJustify::Center)
                .border_radius(24.)
                .at_with(MediaQuery::max_width(750), |m| m.border_radius(19.))
                .overflow_clip()
                .pointer_events(PointerEvents::None),
        };
        let clipped_base = node(clip).child(positioned);

        node(stage_wrapper(placement)).children((clipped_base, square, rebuild_pill))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(m: &mut TenormModel, instant: bool) -> u32 {
        for step in 0..600 {
            if !m.step(1. / 60., instant) {
                return step;
            }
        }
        panic!("tenorm model failed to settle: {:?}", m.pose());
    }

    #[test]
    fn partial_pull_wobbles_roof_and_snaps_back() {
        let mut m = TenormModel::new();
        m.begin_drag(1);
        m.drag(22., 10., 280.);
        m.step(1. / 60., false);
        assert!(!m.pose().collapsed);
        assert!(m.pose().drums[1].dx > 0.03);
        m.end_drag();
        settle(&mut m, false);
        assert!(!m.pose().collapsed);
        assert!(m.pose().drums[1].dx.abs() < 0.005);
        assert!(m.pose().capital.rot_deg.abs() < 0.2);
    }

    #[test]
    fn pulling_past_threshold_collapses_upper_drums_and_roof_then_rebuilds() {
        let mut m = TenormModel::new();
        m.begin_drag(0);
        m.drag(80., 35., 280.);
        m.end_drag();
        settle(&mut m, false);
        let p = m.pose();
        assert!(p.collapsed);
        assert_eq!(p.pulled_drum, Some(0));
        assert!(p.drums[0].dx > 0.25);
        // Upper drums drop and tilt opposite the pulled drum.
        assert!(p.drums[1].dy > 0.10 && p.drums[2].dy > 0.12);
        assert!(p.capital.rot_deg.abs() > 30.);

        m.rebuild();
        settle(&mut m, false);
        let restored = m.pose();
        assert!(!restored.collapsed);
        assert!(restored.pulled_drum.is_none());
        assert!(
            restored
                .drums
                .iter()
                .all(|d| d.dx.abs() < 0.005 && d.dy.abs() < 0.005)
        );
        assert!(restored.capital.rot_deg.abs() < 0.2);
    }

    #[test]
    fn tap_and_reduced_motion_toggle_cleanly() {
        let mut m = TenormModel::new();
        m.tap_drum(1);
        assert!(!m.step(1. / 60., true));
        assert!(m.pose().collapsed);
        assert!(m.pose().capital.rot_deg.abs() > 30.);

        m.tap_drum(1);
        assert!(!m.step(1. / 60., true));
        assert!(!m.pose().collapsed);
        assert_eq!(m.pose().capital.rot_deg, 0.);
    }
}

//! The woven strap as a vector picture: a ribbon through the simulated nodes that narrows and
//! darkens where it is twisted, and gets thinner and lighter the further it is stretched.
use super::super::kit::{Color, mix, rgb};
use nativeview_svg::{StrokeCap, SvgPicture, VectorPathCmd, VectorShape};

/// Segments of the simulated strap.
pub const SEGMENTS: usize = 7;
const HALF_WIDTH: f32 = 15.1;
/// Points of the drawn curve between two nodes.
const SMOOTH: usize = 6;
/// The curve runs on behind the clip, along the badge, to just below its upper edge.
const BEHIND_CLIP: [f32; 2] = [17., 33.];
const RIBS: i32 = 8;

type Point = (f32, f32);

/// What the strap looks like in one frame. Coordinates are relative to the slot it hangs from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strap {
    /// The slot, the nodes and the pivot of the badge.
    pub nodes: [Point; SEGMENTS + 1],
    /// Clockwise swing of the badge in degrees.
    pub swing: f32,
    /// Twist of the badge around the strap in degrees.
    pub twist: f32,
    /// Length as a multiple of the resting length.
    pub stretch: f32,
}

/// One cross-section of the ribbon.
#[derive(Clone, Copy)]
struct Cut {
    at: Point,
    /// From the middle to the right edge; it flips where the back faces the viewer.
    edge: Point,
    /// `1` facing the viewer, `0` edge-on, `-1` showing the back.
    facing: f32,
}

impl Cut {
    fn point(&self, side: f32) -> Point {
        (
            self.at.0 + self.edge.0 * side,
            self.at.1 + self.edge.1 * side,
        )
    }
}

impl Strap {
    /// Catmull-Rom curve through the nodes, continued behind the clip.
    fn curve(&self) -> Vec<Point> {
        let (sin, cos) = self.swing.to_radians().sin_cos();
        let pivot = self.nodes[SEGMENTS];
        let mut through = self.nodes.to_vec();
        through.extend(BEHIND_CLIP.map(|d| (pivot.0 - sin * d, pivot.1 + cos * d)));
        let last = through.len() - 1;
        let mut out = Vec::with_capacity(last * SMOOTH + 1);
        for i in 0..last {
            let [a, b, c, d] = [
                through[i.saturating_sub(1)],
                through[i],
                through[i + 1],
                through[(i + 2).min(last)],
            ];
            for step in 0..SMOOTH {
                let t = step as f32 / SMOOTH as f32;
                let at = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2. * b
                        + (c - a) * t
                        + (2. * a - 5. * b + 4. * c - d) * t * t
                        + (3. * b - a - 3. * c + d) * t * t * t)
                };
                out.push((at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1)));
            }
        }
        out.push(through[last]);
        out
    }

    fn cuts(&self) -> Vec<Cut> {
        let curve = self.curve();
        let last = curve.len() - 1;
        let thin = self.stretch.max(1.).powf(-0.45).max(0.34);
        let mut along = (0., 1.);
        curve
            .iter()
            .enumerate()
            .map(|(i, &at)| {
                let (a, b) = (curve[i.saturating_sub(1)], curve[(i + 1).min(last)]);
                let d = (b.0 - a.0, b.1 - a.1);
                let len = d.0.hypot(d.1);
                if len > 0.01 {
                    along = (d.0 / len, d.1 / len);
                }
                // The twist builds up along the strap; the clip holds the rest of it flat.
                let u = (i as f32 / (SEGMENTS * SMOOTH) as f32).min(1.);
                let facing = (self.twist.to_radians() * u * u * (3. - 2. * u)).cos();
                let waist = (std::f32::consts::PI * (0.12 + u * 0.76)).sin();
                let seen = facing.abs().max(0.07).copysign(facing);
                let half = HALF_WIDTH * (1. - (1. - thin) * waist) * seen;
                Cut {
                    at,
                    edge: (along.1 * half, -along.0 * half),
                    facing,
                }
            })
            .collect()
    }

    fn color(&self, facing: f32) -> Color {
        let glow = ((self.stretch - 1.) / 5.).clamp(0., 1.);
        let [edge, flat, tense] = if facing >= 0. {
            [0x260c6c, 0x5220d0, 0x9660ff]
        } else {
            [0x1e0958, 0x3a149e, 0x7042d8]
        }
        .map(rgb);
        mix(mix(tense, flat, glow), edge, facing.abs())
    }

    /// The picture. Its view box is where to place it, in the coordinates of the slot.
    pub fn picture(&self) -> SvgPicture {
        let cuts = self.cuts();
        let mut shapes = Vec::new();
        // Neighbours of one color are one shape, so a strap that hangs flat is a single one.
        let mut from = 0;
        while from + 1 < cuts.len() {
            let color = |i: usize| self.color((cuts[i].facing + cuts[i + 1].facing) / 2.);
            let paint = color(from);
            let mut to = from + 1;
            while to + 1 < cuts.len() && color(to) == paint {
                to += 1;
            }
            let part = &cuts[from..=to];
            let mut outline = line(part.iter().map(|c| c.point(1.)));
            outline.extend(
                part.iter()
                    .rev()
                    .map(|c| c.point(-1.))
                    .map(|(x, y)| VectorPathCmd::LineTo(x, y)),
            );
            outline.push(VectorPathCmd::Close);
            // The thin stroke closes the seam to the next part.
            shapes.push(
                VectorShape::filled(outline, paint)
                    .with_stroke(paint, 0.7)
                    .with_stroke_cap(StrokeCap::Butt),
            );
            from = to;
        }
        let ribs = |sides: &[i32]| {
            sides
                .iter()
                .flat_map(|&r| {
                    line(
                        cuts.iter()
                            .map(move |c| c.point(r as f32 / (RIBS as f32 + 0.4))),
                    )
                })
                .collect::<Vec<_>>()
        };
        let inner: Vec<i32> = (1 - RIBS..RIBS).collect();
        shapes.push(VectorShape::stroked(
            ribs(&inner),
            Color::rgba(0xa8, 0x82, 0xff, 77),
            0.6,
        ));
        shapes.push(VectorShape::stroked(
            ribs(&[-RIBS, RIBS]),
            Color::rgba(0x14, 0x05, 0x42, 166),
            0.6,
        ));
        SvgPicture::new(self.bounds(&cuts), shapes)
    }

    /// `(x, y, width, height)` around the ribbon in whole pixels.
    fn bounds(&self, cuts: &[Cut]) -> (f32, f32, f32, f32) {
        let mut low = (0_f32, 0_f32);
        let mut high = (0_f32, 0_f32);
        for (x, y) in cuts.iter().flat_map(|c| [c.point(1.), c.point(-1.)]) {
            low = (low.0.min(x), low.1.min(y));
            high = (high.0.max(x), high.1.max(y));
        }
        // It comes out of the slot: as long as it leaves downwards, nothing shows above.
        let top = if self.nodes[1].1 > 0. {
            0.
        } else {
            low.1.floor() - 1.
        };
        let left = low.0.floor() - 1.;
        (
            left,
            top,
            high.0.ceil() + 1. - left,
            (high.1.ceil() + 1. - top).max(1.),
        )
    }
}

fn line(points: impl Iterator<Item = Point>) -> Vec<VectorPathCmd> {
    points
        .enumerate()
        .map(|(i, (x, y))| {
            if i == 0 {
                VectorPathCmd::MoveTo(x, y)
            } else {
                VectorPathCmd::LineTo(x, y)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hanging() -> Strap {
        Strap {
            nodes: std::array::from_fn(|i| (0., 63. * i as f32 / SEGMENTS as f32)),
            swing: 0.,
            twist: 0.,
            stretch: 1.,
        }
    }

    #[test]
    fn a_strap_at_rest_is_one_flat_band_below_the_slot() {
        let picture = hanging().picture();
        assert_eq!(picture.shape_count(), 3, "the band, its ribs and its edges");
        let (x, y, w, h) = picture.view_box;
        assert_eq!(y, 0.);
        assert!(
            (x + w / 2.).abs() < 1.5 && (30. ..36.).contains(&w),
            "{x} {w}"
        );
        assert!((95. ..100.).contains(&h), "{h}");
    }

    #[test]
    fn a_turned_badge_twists_the_strap_once() {
        let turned = Strap {
            twist: 180.,
            ..hanging()
        };
        let cuts = turned.cuts();
        assert!(cuts[0].facing > 0.99 && cuts.last().unwrap().facing < -0.99);
        let crossings = cuts
            .windows(2)
            .filter(|w| w[0].facing.signum() != w[1].facing.signum())
            .count();
        assert_eq!(crossings, 1);
        assert!(turned.picture().shape_count() > 10, "shaded along the turn");
    }

    #[test]
    fn stretching_makes_it_thinner_and_lighter() {
        let width = |stretch: f32| {
            let cuts = Strap {
                stretch,
                ..hanging()
            }
            .cuts();
            let edge = cuts[SEGMENTS * SMOOTH / 2].edge;
            edge.0.hypot(edge.1)
        };
        let light = |stretch: f32| {
            Strap {
                stretch,
                ..hanging()
            }
            .color(1.)
            .g
        };
        assert!(width(1.) > width(2.) && width(2.) > width(8.) && width(1e6) > 4.);
        assert!(light(1.) < light(3.) && light(3.) < light(9.));
    }

    #[test]
    fn nothing_shows_above_the_slot_unless_the_badge_is_up_there() {
        let mut strap = hanging();
        strap.nodes = std::array::from_fn(|i| (i as f32 * 20., i as f32 * 2.));
        assert_eq!(strap.picture().view_box.1, 0.);
        strap.nodes = std::array::from_fn(|i| (0., i as f32 * -9.));
        assert!(strap.picture().view_box.1 < -60.);
    }

    #[test]
    fn any_shape_the_simulation_can_take_has_finite_bounds() {
        for nodes in [
            [(0., 0.); SEGMENTS + 1],
            std::array::from_fn(|i| (if i % 2 == 0 { 0. } else { 9. }, 3.)),
            std::array::from_fn(|i| (i as f32 * 900., i as f32 * -900.)),
        ] {
            for twist in [-400., -90., 0., 90., 180., 720.] {
                let (x, y, w, h) = Strap {
                    nodes,
                    swing: 170.,
                    twist,
                    stretch: 40.,
                }
                .picture()
                .view_box;
                assert!([x, y, w, h].iter().all(|v| v.is_finite()) && w >= 1. && h >= 1.);
            }
        }
    }
}

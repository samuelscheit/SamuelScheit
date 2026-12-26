//! What the lead can turn into, and what that means. A figure is a few strokes with round ends, on
//! a square of 24 around its center, that flow into each other.

pub type Point = (f32, f32);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stroke {
    pub from: Point,
    pub to: Point,
    /// Radius at both ends.
    pub radius: (f32, f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub name: &'static str,
    pub fortune: &'static str,
    pub strokes: Vec<Stroke>,
    /// Center and radius of the dent for the eye.
    pub eye: Option<(Point, f32)>,
}

/// As many strokes as the shader takes.
pub const MOST: usize = 16;
pub const COUNT: usize = 9;

fn line(from: Point, to: Point, a: f32, b: f32) -> Stroke {
    Stroke {
        from,
        to,
        radius: (a, b),
    }
}

/// `n` strokes along a curve given by its points from `0` to `1`, from radius `a` to `b`.
fn curve(n: usize, a: f32, b: f32, at: impl Fn(f32) -> Point) -> impl Iterator<Item = Stroke> {
    let radius = move |t: f32| a + (b - a) * t;
    (0..n).map(move |i| {
        let (t, next) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        line(at(t), at(next), radius(t), radius(next))
    })
}

/// A point on a circle. `turn` counts clockwise from the right.
fn around(center: Point, radius: f32, turn: f32) -> Point {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    (center.0 + radius * cos, center.1 + radius * sin)
}

/// The same strokes with left and right exchanged.
fn mirrored(half: &[Stroke]) -> impl Iterator<Item = Stroke> {
    half.iter().map(|s| Stroke {
        from: (24. - s.from.0, s.from.1),
        to: (24. - s.to.0, s.to.1),
        ..*s
    })
}

fn turned(strokes: Vec<Stroke>, turn: f32) -> Vec<Stroke> {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    let point = |(x, y): Point| {
        let (x, y) = (x - 12., y - 12.);
        (12. + x * cos - y * sin, 12. + x * sin + y * cos)
    };
    let stroke = |s: Stroke| line(point(s.from), point(s.to), s.radius.0, s.radius.1);
    strokes.into_iter().map(stroke).collect()
}

/// The `i`th figure. The strokes are drawn on a square from 0 to 24.
pub fn figure(i: usize) -> Figure {
    let (name, fortune) = [
        ("An anchor.", "Something stays. Let it."),
        ("A bird.", "News from somebody you had stopped expecting."),
        ("A key.", "The door was never locked."),
        (
            "A tree.",
            "What you planted three years ago starts to give shade.",
        ),
        ("A fish.", "A quick catch. Look at it twice."),
        (
            "A crown.",
            "You’ll be right about something small, in front of everyone.",
        ),
        ("A pig.", "Luck, for those who had already started."),
        (
            "A feather.",
            "You’ll put down something heavy and not miss it.",
        ),
        ("A snail.", "The slow thing gets finished first."),
    ][i % COUNT];
    let (strokes, eye) = match i % COUNT {
        0 => (anchor(), None),
        1 => (bird(), Some(((17.9, 6.6), 0.62))),
        2 => (key(), None),
        3 => (tree(), None),
        4 => (fish(), Some(((4.9, 10.9), 0.7))),
        5 => (crown(), None),
        6 => (pig(), Some(((18.7, 10.), 0.55))),
        7 => (feather(), None),
        _ => (snail(), None),
    };
    let center = |(x, y): Point| (x - 12., y - 12.);
    Figure {
        name,
        fortune,
        strokes: strokes
            .into_iter()
            .map(|s| line(center(s.from), center(s.to), s.radius.0, s.radius.1))
            .collect(),
        eye: eye.map(|(at, radius)| (center(at), radius)),
    }
}

fn anchor() -> Vec<Stroke> {
    let mut all: Vec<_> = curve(6, 0.8, 0.8, |t| around((12., 3.6), 2.3, t)).collect();
    let half = [
        line((12., 20.6), (6.4, 18.6), 1.6, 1.3),
        line((6.4, 18.6), (3.2, 13.6), 1.3, 0.9),
        line((3.2, 12.8), (6., 14.6), 0.5, 0.8),
        line((3.2, 12.8), (1.2, 15.6), 0.5, 0.8),
    ];
    all.extend([
        line((12., 6.4), (12., 20.6), 1.1, 1.5),
        line((7.6, 9.4), (16.4, 9.4), 1.1, 1.1),
    ]);
    all.extend(mirrored(&half));
    all.extend(half);
    all
}

fn bird() -> Vec<Stroke> {
    vec![
        line((9.2, 13.4), (14., 11.4), 3.7, 3.3),
        line((14.5, 10.6), (17.3, 7.2), 2.6, 2.3),
        line((19., 7.), (22.4, 7.9), 1., 0.25),
        line((7.4, 14.6), (1.6, 19.6), 2.1, 0.9),
        line((8.4, 11.6), (4.8, 6.6), 2.2, 0.8),
        line((9.6, 11.), (7., 4.6), 2.3, 0.9),
        line((10.6, 10.6), (9.6, 3.4), 2.1, 0.8),
        line((10.4, 16.4), (9.8, 20.8), 0.6, 0.5),
        line((13.6, 15.), (13.8, 20.8), 0.6, 0.5),
        line((9., 21.), (11.4, 21.), 0.45, 0.45),
        line((13., 21.), (15.4, 21.), 0.45, 0.45),
    ]
}

fn key() -> Vec<Stroke> {
    let mut all: Vec<_> = curve(9, 1.4, 1.4, |t| around((5.6, 12.), 3.7, t)).collect();
    all.extend([
        line((9.6, 12.), (22.6, 12.), 1.25, 1.15),
        line((18.2, 12.), (18.2, 16.), 0.95, 0.95),
        line((21.8, 12.), (21.8, 16.8), 0.95, 0.95),
        line((10.8, 10.9), (10.8, 13.1), 0.9, 0.9),
    ]);
    turned(all, -0.125)
}

fn tree() -> Vec<Stroke> {
    let mut all = vec![
        line((11.6, 5.6), (12.6, 5.8), 3.6, 3.4),
        line((7.4, 9.), (7.8, 10.2), 3.2, 3.1),
        line((16.8, 9.2), (16.2, 10.2), 3.2, 3.1),
        line((10.6, 10.6), (13.2, 10.8), 3.8, 3.8),
        line((12., 13.), (12., 21.), 1.1, 1.4),
    ];
    let half = [
        line((12., 17.4), (8., 14.2), 0.8, 0.6),
        line((12., 21.), (8., 22.), 1.1, 0.5),
    ];
    all.extend(mirrored(&half));
    all.extend(half);
    all
}

fn fish() -> Vec<Stroke> {
    vec![
        line((3.4, 12.), (8.6, 12.), 1.9, 4.),
        line((8.6, 12.), (18.4, 12.), 4., 1.),
        line((18.4, 12.), (22.4, 7.4), 0.9, 0.9),
        line((18.4, 12.), (22.4, 16.6), 0.9, 0.9),
        line((19.4, 11.4), (22., 9.8), 0.8, 0.5),
        line((19.4, 12.6), (22., 14.2), 0.8, 0.5),
        line((8., 8.), (12.8, 6.), 1.1, 0.5),
        line((9., 7.8), (14.6, 8.), 1.1, 0.5),
        line((9., 16.), (12.4, 18.4), 1., 0.5),
        line((9.4, 12.6), (12.6, 13.8), 0.7, 0.4),
    ]
}

fn crown() -> Vec<Stroke> {
    let half = [
        line((4.6, 16.4), (3., 8.), 1.5, 0.8),
        line((3., 8.), (7.6, 13.), 0.8, 1.6),
        line((7.6, 13.), (12., 6.), 1.6, 0.8),
        line((2.8, 6.6), (2.8, 6.7), 1.3, 1.3),
    ];
    let mut all = vec![
        line((5., 19.3), (19., 19.3), 1.4, 1.4),
        line((6.4, 15.8), (17.6, 15.8), 2., 2.),
        line((12., 4.4), (12., 4.5), 1.5, 1.5),
    ];
    all.extend(mirrored(&half));
    all.extend(half);
    all
}

fn pig() -> Vec<Stroke> {
    vec![
        line((8.2, 12.4), (14.4, 12.4), 4.7, 4.6),
        line((17.6, 10.8), (18., 11.2), 3.2, 3.1),
        line((20.4, 11.8), (21.9, 12.), 1.6, 1.5),
        line((16.8, 8.8), (15.2, 5.6), 1.6, 0.6),
        line((18.9, 8.6), (19.6, 5.6), 1.4, 0.6),
        line((5.6, 16.), (5.2, 20.6), 1.4, 1.1),
        line((8.6, 16.4), (8.6, 20.8), 1.3, 1.1),
        line((13.6, 16.4), (13.6, 20.8), 1.3, 1.1),
        line((16.6, 15.4), (17., 20.6), 1.3, 1.1),
        line((3.6, 10.6), (1.6, 9.6), 0.6, 0.5),
        line((1.6, 9.6), (2., 7.6), 0.5, 0.45),
        line((2., 7.6), (3.2, 8.2), 0.45, 0.35),
    ]
}

fn feather() -> Vec<Stroke> {
    let quill = |t: f32| (3. + 16.6 * t, 21.8 - 18.2 * t + 2.6 * t * (1. - t));
    let mut all = vec![
        line(quill(0.), quill(0.34), 0.45, 0.7),
        line(quill(0.34), quill(0.96), 1.5, 1.7),
        line(quill(0.86), (21., 2.6), 1.5, 0.5),
    ];
    for i in 0..6 {
        let at = 0.26 + 0.12 * i as f32;
        let long = [3., 4.2, 4.6, 4.4, 3.8, 2.8][i];
        let (x, y) = quill(at);
        all.push(line((x, y), (x + long * 0.12, y - long), 1.15, 0.7));
        all.push(line((x, y), (x + long, y - long * 0.06), 1.15, 0.7));
    }
    all
}

fn snail() -> Vec<Stroke> {
    // Shorter steps on the outside, where the bend shows.
    let shell = curve(12, 1., 1.75, |t| {
        let turns = 1.7 * t * (1.3 - 0.3 * t);
        around((9., 11.4), 0.5 + 2.8 * turns, 0.55 + turns)
    });
    let mut all: Vec<_> = shell.collect();
    all.extend([
        line((2.2, 19.6), (17.8, 19.2), 0.7, 1.6),
        line((17.8, 18.8), (19.8, 13.2), 1.6, 1.4),
        line((19.2, 12.4), (17.6, 8.2), 0.5, 0.75),
        line((20.4, 12.2), (22., 8.4), 0.5, 0.75),
    ]);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Points along a stroke with the radius there.
    fn along(s: &Stroke) -> impl Iterator<Item = (Point, f32)> {
        (0..=20).map(move |i| {
            let t = i as f32 / 20.;
            let mix = |a: f32, b: f32| a + (b - a) * t;
            let at = (mix(s.from.0, s.to.0), mix(s.from.1, s.to.1));
            (at, mix(s.radius.0, s.radius.1))
        })
    }

    fn touch(a: &Stroke, b: &Stroke) -> bool {
        along(a).any(|(p, r)| along(b).any(|(q, s)| (p.0 - q.0).hypot(p.1 - q.1) <= r + s + 0.2))
    }

    #[test]
    fn a_figure_fits_the_shader_and_its_square() {
        for i in 0..COUNT {
            let Figure { name, strokes, .. } = figure(i);
            assert!(strokes.len() <= MOST, "{name} {}", strokes.len());
            for (at, radius) in strokes.iter().flat_map(along) {
                assert!(radius > 0.2, "{name}: too thin at {at:?}");
                let far = at.0.abs().max(at.1.abs()) + radius;
                assert!(far <= 13.2, "{name}: {at:?} is {far} from the center");
            }
        }
    }

    #[test]
    fn a_figure_is_one_piece() {
        for i in 0..COUNT {
            let Figure { name, strokes, .. } = figure(i);
            let mut reached = vec![0];
            let mut next = 0;
            while let Some(&at) = reached.get(next) {
                for other in 0..strokes.len() {
                    if !reached.contains(&other) && touch(&strokes[at], &strokes[other]) {
                        reached.push(other);
                    }
                }
                next += 1;
            }
            assert_eq!(reached.len(), strokes.len(), "{name} falls apart");
        }
    }

    #[test]
    fn an_eye_is_in_the_metal() {
        for i in 0..COUNT {
            let Figure {
                name, strokes, eye, ..
            } = figure(i);
            if let Some((at, size)) = eye {
                let deep = strokes
                    .iter()
                    .flat_map(along)
                    .any(|(p, r)| (p.0 - at.0).hypot(p.1 - at.1) + size <= r);
                assert!(deep, "{name}");
            }
        }
    }

    #[test]
    fn every_figure_says_something_else() {
        let said: std::collections::BTreeSet<_> = (0..COUNT)
            .map(|i| (figure(i).name, figure(i).fortune))
            .collect();
        assert_eq!(said.len(), COUNT);
        assert!(
            said.iter()
                .all(|(a, b)| a.ends_with('.') && b.ends_with('.'))
        );
    }
}

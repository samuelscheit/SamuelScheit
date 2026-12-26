//! The New Year's rocket as a function of time: the dot shoots up and bursts, its sparks gather into
//! the new year, hold, and rain down.
use super::super::kit::{Color, rgb};
use nativeview_svg::{Paint, SvgPicture, VectorPathCmd, VectorShape};

type Point = (f32, f32);

/// Seconds at which each part begins.
const BURST: f32 = 0.7;
const GATHER: f32 = 1.05;
const WRITTEN: f32 = 1.85;
const FALL: f32 = 3.6;
/// How long the whole thing takes.
pub const DURATION: f32 = 5.;
/// When the dot is back in its place.
pub const LANDED: f32 = 4.4;

const LOOSE: usize = 36;
const COLORS: [u32; 4] = [0x6284ff, 0xff6a45, 0xffb52e, 0x9660ff];
/// Rows of five bits, the leftmost column first.
const DIGITS: [[u8; 7]; 10] = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [31, 2, 4, 2, 1, 17, 14],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14],
    [6, 8, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 2, 12],
];
const ADVANCE: f32 = 6.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Firework {
    /// Where the dot was pressed, and the size of the sky it flies in.
    pub from: Point,
    pub sky: Point,
    pub radius: f32,
    pub year: u32,
    /// Without flight, burst and rain: the year appears and fades.
    pub calm: bool,
}

/// A number in `0..1` that is always the same for the same `(i, salt)`.
fn chance(i: usize, salt: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ (x >> 12)).wrapping_mul(0x297a_2d39);
    ((x ^ (x >> 15)) >> 8) as f32 / (1 << 24) as f32
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Night falls over the page while the rocket flies, or its sparks are lost between the words.
pub fn night(t: f32) -> Color {
    let dark = smooth(t / BURST) * smooth((DURATION - t) / (DURATION - FALL));
    Color::rgba(9, 11, 20, (dark * 226.) as u8)
}

fn between(a: Point, b: Point, t: f32) -> Point {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

impl Firework {
    fn digits(&self) -> Vec<usize> {
        self.year
            .to_string()
            .bytes()
            .map(|b| usize::from(b - b'0'))
            .collect()
    }

    /// Distance between two sparks of a digit.
    fn pitch(&self) -> f32 {
        let columns = self.digits().len() as f32 * ADVANCE;
        (self.sky.0 * 0.84 / columns).clamp(1., 15.)
    }

    fn apex(&self) -> Point {
        (self.sky.0 / 2., (self.sky.1 * 0.27).max(self.pitch() * 5.))
    }

    /// Where every spark of the year belongs.
    fn targets(&self) -> Vec<Point> {
        let (digits, pitch, apex) = (self.digits(), self.pitch(), self.apex());
        let left = apex.0 - (digits.len() as f32 * ADVANCE - ADVANCE + 4.) * pitch / 2.;
        digits
            .iter()
            .enumerate()
            .flat_map(|(n, &digit)| {
                (0..7).flat_map(move |row| {
                    (0..5)
                        .filter(move |col| DIGITS[digit][row] >> (4 - col) & 1 == 1)
                        .map(move |col| {
                            (
                                left + (n as f32 * ADVANCE + col as f32) * pitch,
                                apex.1 + (row as f32 - 3.) * pitch,
                            )
                        })
                })
            })
            .collect()
    }

    /// Position of a spark that flies off freely, `t` seconds after the burst.
    fn scattered(&self, i: usize, salt: u32, t: f32) -> Point {
        let angle = std::f32::consts::TAU * chance(i, salt);
        let reach = self.pitch() * (5. + 9. * chance(i, salt + 1).sqrt()) * (1. - (-4.2 * t).exp());
        let apex = self.apex();
        (
            apex.0 + angle.cos() * reach,
            apex.1 + angle.sin() * reach + 60. * t * t,
        )
    }

    /// The sky at `t` seconds, or `None` when it is empty.
    pub fn picture(&self, t: f32) -> Option<SvgPicture> {
        if !(0. ..DURATION).contains(&t) {
            return None;
        }
        let mut shapes = Vec::new();
        let spark = self.pitch() * 0.72;
        if self.calm {
            let alpha = smooth(t / 0.4) * smooth((DURATION - t) / 0.8);
            shapes.extend(dots(self.targets().into_iter().enumerate(), spark, alpha));
        } else if t < BURST {
            self.rocket(t, &mut shapes);
        } else {
            let since = t - BURST;
            let life = (since / 1.5).min(1.);
            let loose = (0..LOOSE).map(|i| (i, self.scattered(i, 40, since)));
            shapes.extend(dots(loose, spark * (1. - life), 1. - life));
            let written = self.targets().into_iter().enumerate().map(|(i, home)| {
                let gathered =
                    smooth((t - GATHER - 0.18 * chance(i, 3)) / (WRITTEN - GATHER - 0.18));
                let (x, y) = between(self.scattered(i, 7, since), home, gathered);
                let falling = (t - FALL - 0.35 * chance(i, 5)).max(0.);
                let drift = (chance(i, 6) - 0.5) * 90.;
                (i, (x + drift * falling, y + 520. * falling * falling))
            });
            shapes.extend(dots(
                written,
                spark,
                smooth((DURATION - t) / (DURATION - FALL)),
            ));
        }
        Some(SvgPicture::new(
            (0., 0., self.sky.0.max(1.), self.sky.1.max(1.)),
            shapes,
        ))
    }

    /// The dot on its way up, with a tail that burns out behind it.
    fn rocket(&self, t: f32, shapes: &mut Vec<VectorShape>) {
        let at = |t: f32| {
            let p = (t / BURST).clamp(0., 1.);
            // Slow off the ground, then away.
            between(self.from, self.apex(), p * p * (1.9 - 0.9 * p))
        };
        for i in 0..14 {
            let age = i as f32 * 0.016;
            if t > age {
                let left = 1. - i as f32 / 14.;
                shapes.extend(dots(
                    [(1, at(t - age))].into_iter(),
                    self.radius * 1.5 * left,
                    0.5 * left,
                ));
            }
        }
        shapes.extend(dots([(0, at(t))].into_iter(), self.radius * 2., 1.));
    }
}

/// Round sparks of one size, one shape per color.
fn dots(
    sparks: impl Iterator<Item = (usize, Point)>,
    size: f32,
    alpha: f32,
) -> impl Iterator<Item = VectorShape> {
    let mut paths: [Vec<VectorPathCmd>; COLORS.len()] = Default::default();
    if size > 0.05 && alpha > 0.004 {
        for (i, (x, y)) in sparks {
            // The shortest line with round ends is a dot.
            paths[i % COLORS.len()].extend([
                VectorPathCmd::MoveTo(x, y),
                VectorPathCmd::LineTo(x + 0.01, y),
            ]);
        }
    }
    paths
        .into_iter()
        .zip(COLORS)
        .filter(|(path, _)| !path.is_empty())
        .map(move |(path, color)| {
            let Color { r, g, b, .. } = rgb(color);
            let paint = Paint::Color(Color::rgba(r, g, b, (alpha.min(1.) * 255.) as u8));
            VectorShape::stroked(path, paint, size)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(sky: Point, year: u32) -> Firework {
        Firework {
            from: (512., 190.),
            sky,
            radius: 6.,
            year,
            calm: false,
        }
    }

    #[test]
    fn the_year_fits_into_every_sky() {
        for sky in [
            (320., 568.),
            (390., 840.),
            (1280., 800.),
            (3840., 2160.),
            (844., 390.),
        ] {
            for year in [2026, 2027, 2030, 1999, 10000] {
                let f = show(sky, year);
                let half = f.pitch() / 2.;
                for (x, y) in f.targets() {
                    assert!(x > half && x < sky.0 - half, "{year} {sky:?}: {x}");
                    assert!(y > half && y < sky.1 - half, "{year} {sky:?}: {y}");
                }
            }
        }
    }

    #[test]
    fn writes_the_digits_of_the_year() {
        let f = show((1280., 800.), 2027);
        let expected: u32 = [2, 0, 2, 7]
            .iter()
            .flat_map(|&d: &usize| DIGITS[d])
            .map(u8::count_ones)
            .sum();
        assert_eq!(f.targets().len() as u32, expected);
        let center = f.targets().iter().map(|p| p.0).sum::<f32>() / f.targets().len() as f32;
        assert!((center - 640.).abs() < 20., "{center}");
    }

    #[test]
    fn begins_at_the_dot_and_ends_with_an_empty_sky() {
        let f = show((1280., 800.), 2027);
        assert!(f.picture(0.).is_some());
        for empty in [-0.1, DURATION, 99., f32::NAN] {
            assert!(f.picture(empty).is_none(), "{empty}");
        }
        let mut step = 0.;
        while step < DURATION {
            for calm in [false, true] {
                let picture = Firework { calm, ..f }.picture(step).unwrap();
                assert_eq!(picture.view_box, (0., 0., 1280., 800.));
                assert!(
                    picture.shape_count() < 70,
                    "{step}: {}",
                    picture.shape_count()
                );
            }
            step += 1. / 60.;
        }
    }

    #[test]
    fn night_covers_the_year_and_leaves_nothing_behind() {
        assert_eq!((night(0.).a, night(DURATION).a), (0, 0));
        assert_eq!((night(WRITTEN).a, night(FALL).a), (226, 226));
        assert_eq!((night(-1.).a, night(99.).a), (0, 0));
    }

    #[test]
    fn chance_is_steady_and_spread() {
        let values: Vec<f32> = (0..1000).map(|i| chance(i, 7)).collect();
        assert!(values.iter().all(|v| (0. ..1.).contains(v)));
        let mean = values.iter().sum::<f32>() / 1000.;
        assert!((mean - 0.5).abs() < 0.04, "{mean}");
        assert_eq!(chance(3, 7), chance(3, 7));
        assert_ne!(chance(3, 7), chance(3, 8));
    }
}

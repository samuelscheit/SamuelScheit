//! The website and native controls use the same examples, formulas and measurements.
use crate::activity::digits;
use serde::Deserialize;
use std::sync::LazyLock;
pub type Pair = (&'static str, &'static str);

#[derive(Copy, Clone)]
pub enum Control {
    Choices(&'static str, &'static [&'static str]),
    Range {
        label: &'static str,
        aria: &'static str,
        min: f64,
        max: f64,
        step: f64,
    },
}
#[derive(Copy, Clone)]
pub struct Experiment {
    pub id: &'static str,
    pub title: &'static str,
    pub caption: &'static str,
    pub control: Control,
    pub initial: f64,
}
use Control::{Choices, Range};
pub const EXAMPLES: [Experiment; 7] = [
    Experiment {
        id: "birthday",
        title: "A shared birthday in the room",
        caption: "365 equally likely days, ignoring leap years. The two bars use the same scale from zero to one hundred percent.",
        control: Range {
            label: "People",
            aria: "Number of people",
            min: 1.,
            max: 90.,
            step: 1.,
        },
        initial: 23.,
    },
    Experiment {
        id: "match",
        title: "One result form, three formats",
        caption: "Illustrative results. Select a format to see which information the team needs.",
        control: Choices("Competition format", &["Head-to-head", "Lobby", "Race"]),
        initial: 0.,
    },
    Experiment {
        id: "bench",
        title: "Rendering 1,000 items",
        caption: "My October 2024 test on an iPhone 13 Pro Max with React Native 0.75 and the New Architecture enabled. Lower is better for both measures.",
        control: Choices("Benchmark metric", &["Render time", "Dropped frames"]),
        initial: 0.,
    },
    Experiment {
        id: "motion",
        title: "What should the list prepare?",
        caption: "Try a stop beyond two screens. The orange marker keeps moving while the prepared area stops growing. The phone still controls the scroll.",
        control: Range {
            label: "Predicted scroll distance",
            aria: "Predicted scroll distance in screens",
            min: 0.,
            max: 4.,
            step: 0.25,
        },
        initial: 1.5,
    },
    Experiment {
        id: "tiles",
        title: "How much of the map fits in a tile?",
        caption: "Each level covers the same world. The diagram shows at most 24 tiles across.",
        control: Range {
            label: "Zoom level",
            aria: "Map zoom level",
            min: 0.,
            max: 11.,
            step: 1.,
        },
        initial: 11.,
    },
    Experiment {
        id: "dispatch",
        title: "One error, how many repair threads?",
        caption: "Controlled replay. Each bubble represents one request to start a conversation.",
        control: Choices(
            "Number of files with the same error",
            &["1 file", "4 files", "40 files"],
        ),
        initial: 2.,
    },
    Experiment {
        id: "frames",
        title: "Which word lights up at 1.500 s?",
        caption: "Illustrative example at 30 frames per second.",
        control: Choices(
            "Browser playback",
            &["Two missed updates", "Smooth playback"],
        ),
        initial: 0.,
    },
];
pub fn example(name: &str) -> Option<&'static Experiment> {
    let id = match name {
        "myrodex" => "match",
        "lookahead" => "motion",
        "skia" => "bench",
        "wplace" => "tiles",
        id => id,
    };
    EXAMPLES.iter().find(|e| e.id == id)
}
pub const STALLED: &str = "The recording still highlights “Get” on frames 45 and 46. It switches to “ready” on frame 47, about 67 ms late. The export switches on frame 45.";
pub const SMOOTH: &str = "Both versions switch to “ready” on frame 45, as the editor intended. The tab drew every update on time.";
pub const FILES: [u64; 3] = [1, 4, 40];

pub struct ResultRow {
    pub label: &'static str,
    pub value: String,
    pub fraction: Option<f64>,
}
pub struct ResultSet {
    pub rows: Vec<ResultRow>,
    pub note: String,
    pub readout: String,
}
impl ResultSet {
    fn push(&mut self, label: &'static str, value: impl ToString, fraction: Option<f64>) {
        self.rows.push(ResultRow {
            label,
            value: value.to_string(),
            fraction,
        })
    }
}
impl Experiment {
    pub fn evaluate(&self, n: f64) -> ResultSet {
        let n = if n.is_finite() { n } else { self.initial };
        let n = match self.control {
            Range { min, max, step, .. } => ((n.clamp(min, max) - min) / step).round() * step + min,
            Choices(_, options) => n.round().clamp(0., (options.len() - 1) as f64),
        };
        let i = n as usize;
        let mut r = ResultSet {
            rows: vec![],
            note: String::new(),
            readout: n.to_string(),
        };
        match self.id {
            "birthday" => {
                let pairs = i * (i - 1) / 2;
                let log = (1..i).map(|j| (-(j as f64) / 365.).ln_1p()).sum::<f64>();
                let exact = -log.exp_m1();
                let approx = -(-(pairs as f64) / 365.).exp_m1();
                for (key, value) in [("Exact", exact), ("Approximation", approx)] {
                    r.push(key, format!("{:.2}%", value * 100.), Some(value))
                }
                r.note = format!(
                    "{} possible {}. The two calculations differ by {:.3} percentage points.",
                    digits(pairs as u64),
                    if pairs == 1 { "pair" } else { "pairs" },
                    (exact - approx) * 100.
                );
            }
            "match" => {
                let (scores, explanation) = [
                    (
                        [("Team A", "2"), ("Team B", "1"), ("Format", "Best of 3")],
                        "A series has two sides. Each map can also have its own score.",
                    ),
                    (
                        [
                            ("Placement", "4th"),
                            ("Points", "42"),
                            ("Eliminations", "7"),
                        ],
                        "A lobby has many participants. The result is a placement with points and eliminations.",
                    ),
                    (
                        [
                            ("Grid position", "8th"),
                            ("Finish", "3rd"),
                            ("Best lap", "1:32.4"),
                        ],
                        "A race needs both the starting grid and the finishing order. A lap time tells another part of the story.",
                    ),
                ][i];
                for (k, v) in scores {
                    r.push(k, v, None)
                }
                r.note = explanation.into();
            }
            "bench" => {
                let values = [[442, 4417, 4165], [52, 164, 196]][i];
                let max = *values.iter().max().unwrap() as f64;
                for (label, v) in ["Skia List", "FlatList", "FlashList"]
                    .into_iter()
                    .zip(values)
                {
                    r.push(
                        label,
                        format!("{}{}", digits(v), if i == 0 { " ms" } else { "" }),
                        Some(v as f64 / max),
                    );
                }
            }
            "motion" => {
                let unit = if n == 1. { "screen" } else { "screens" };
                r.readout = format!("{n} {unit}");
                r.note = if n > 2. {
                    format!(
                        "The list prepares two extra screens. The predicted stop is still {} away.",
                        r.readout
                    )
                } else if n == 0. {
                    "The list has no extra rows to prepare.".to_owned()
                } else {
                    format!("The list prepares {n} extra {unit}.")
                };
                r.push("Prepare next", n.min(2.), Some(n.min(2.) / 5.));
                r.push("Predicted stop", n, Some(n / 5.));
            }
            "tiles" => {
                let side = 1_u64 << i;
                let area = side * side;
                let coverage = 4_u64.pow(11 - i as u32);
                r.push(
                    "tiles across the world",
                    format!("{} × {}", digits(side), digits(side)),
                    None,
                );
                r.push("possible tiles at this level", digits(area), None);
                r.push("pixels in a full grid", digits(area * 1_000_000), None);
                r.note = if coverage == 1 {
                    "At full resolution, each tile contains one million original pixels. Zoom out one step to combine four neighboring tiles.".to_string()
                } else if i == 0 {
                    format!(
                        "One tile now represents the entire world. Each pixel summarizes {} original pixels.",
                        digits(coverage)
                    )
                } else {
                    format!(
                        "A single tile now covers the same area as {} full-resolution tiles. Zoom out again and it covers {}.",
                        digits(coverage),
                        digits(coverage * 4)
                    )
                };
            }
            "dispatch" => {
                let n = FILES[i];
                for (label, count) in [("Before the fix", n), ("After the fix", 1)] {
                    r.push(
                        label,
                        format!("{count} request{}", if count == 1 { "" } else { "s" }),
                        None,
                    );
                }
                r.note = if n == 1 {
                    "Both versions kept the failure record.".into()
                } else {
                    format!("Both versions kept all {n} failure records.")
                };
            }
            "frames" => {
                r.note = if i == 0 { STALLED } else { SMOOTH }.into();
                for (k, v) in [
                    (
                        "Live tab recording",
                        if i == 0 { "Frame 47" } else { "Frame 45" },
                    ),
                    ("Frame-by-frame export", "Frame 45"),
                ] {
                    r.push(k, v, None)
                }
            }
            _ => unreachable!(),
        }
        r
    }
}
pub const CLAIMS: [(&str, &str, &str, &str); 3] = [
    (
        "car",
        "Could the dealer get the car back?",
        "No",
        "The buyer had acquired ownership in good faith. The dealer could no longer demand the car as its owner.",
    ),
    (
        "document",
        "Could the buyer get the original papers?",
        "Yes",
        "Ownership of the registration documents followed ownership of the car. The court applied § 952 by analogy.",
    ),
    (
        "key",
        "Could the buyer get the spare key?",
        "No",
        "The spare key was a separate accessory. It had never been handed over to her, so she hadn’t acquired ownership of it.",
    ),
];
pub fn sequence(key: &str) -> ([Pair; 3], &'static str) {
    match key {
        "spacebar" => (
            [
                ("Send", "A client submits a message."),
                ("Confirm", "The sender receives a response."),
                ("Notify", "Other clients receive a matching event."),
            ],
            "Two views of a message. A successful response to the sender alone doesn’t tell you what another client saw.",
        ),
        "respond" => (
            [
                ("Message", "Show a pending message with a local ID."),
                ("Outbox", "Remember which operation to send."),
                ("Change log", "Record what changed for the next reader."),
            ],
            "The three records are committed together, before waiting for a network response.",
        ),
        _ => unreachable!(),
    }
}
#[derive(Deserialize)]
pub struct Trial {
    pub name: String,
    pub commit: String,
    pub labels: [String; 2],
    pub measures: Vec<Measure>,
    pub result: String,
}
#[derive(Deserialize)]
pub struct Measure {
    pub title: String,
    pub values: [f64; 2],
    pub unit: String,
    pub max: f64,
}
impl Measure {
    pub fn value(&self, n: f64) -> String {
        if self.unit == "$" {
            format!("${n}")
        } else {
            format!("{n}{}", self.unit)
        }
    }
}
pub fn trials(key: &str) -> &'static [Trial] {
    static TRIALS: LazyLock<Vec<Trial>> =
        LazyLock::new(|| serde_json::from_str(include_str!("../../data/trials.json")).unwrap());
    if key == "budget" {
        &TRIALS[..1]
    } else {
        &TRIALS[1..]
    }
}
pub const CONTEXT_TITLE: &str = "Requests with at least 400,000 tokens of context";
pub const SHARES: [(&str, f64); 2] = [
    ("Share of model requests", 29.8),
    ("Share of estimated cost", 47.5),
];
pub const CONTEXT_NOTE: &str = "65,342 of 219,434 model requests accounted for $9,996 of $21,034 at list prices. October 2 to November 12, 2026.";
pub const FORECAST: [Pair; 2] = [
    ("Estimated weekly cost of carrying shell output", "$4,500"),
    ("Predicted saving from trimming it by 25%", "≈ $1,100"),
];
pub const FORECAST_NOTE: &str = "November 21 · Forecast before the experiment";
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_examples() {
        let birthday = example("birthday").unwrap();
        assert_eq!(birthday.evaluate(23.).rows[0].value, "50.73%");
        assert_eq!(birthday.evaluate(1.).rows[0].value, "0.00%");
        assert!(birthday.evaluate(2.).note.starts_with("1 possible pair."));
        for i in 1..=90 {
            let r = birthday.evaluate(i as f64);
            assert!(r.rows[0].fraction >= r.rows[1].fraction);
        }
        for e in EXAMPLES {
            for n in [f64::NAN, -10.0, 0.0, 20., 1e12] {
                assert!(!e.evaluate(n).rows.is_empty())
            }
        }
        assert_eq!(example("wplace").unwrap().evaluate(0.).rows[1].value, "1");
        assert_eq!(
            example("match").unwrap().evaluate(2.).rows[2].value,
            "1:32.4"
        );
    }
}

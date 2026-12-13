use super::*;
use chrono::Days;
pub const METRICS: [(&str, &str); 3] = [
    ("private", "Private"),
    ("commits", "Commits"),
    ("all", "All activity"),
];

#[derive(Debug)]
pub struct Point {
    pub key: String,
    pub count: u64,
    pub total: u64,
    pub value: u64,
    pub open: bool,
    pub x: f64,
    pub y: f64,
}
impl Point {
    pub fn label(&self) -> String {
        format!(
            "{}{} · +{} · {} total",
            bucket(&self.key),
            if self.open { " so far" } else { "" },
            digits(self.count),
            digits(self.total)
        )
    }
}
pub struct History {
    pub points: Vec<Point>,
    pub step: u64,
    pub name: &'static str,
    pub peak: Option<usize>,
    pub total: u64,
}
pub struct Curve {
    pub area: String,
    pub line: String,
    pub partial: Option<String>,
}
impl History {
    /// Share the path geometry across the browser, native SVG table and README graphs.
    pub fn curve(&self, width: f64, height: f64) -> Curve {
        let points: Vec<_> = self
            .points
            .iter()
            .map(|p| format!("{},{}", rounded(p.x * width, 2), rounded(p.y * height, 2)))
            .collect();
        let dashed = self.points.last().is_some_and(|p| p.open) && points.len() > 1;
        let end = points.len() - usize::from(dashed);
        let first = rounded(self.points[0].x * width, 2);
        Curve {
            area: format!("M{} V{height} H{first} Z", points.join(" ")),
            line: format!("M{}", points[..end].join(" ")),
            partial: dashed.then(|| format!("M{}", points[end - 1..].join(" "))),
        }
    }

    pub fn note(&self, through: NaiveDate) -> String {
        let description = match self.name {
            "private contributions" => {
                "GitHub counts private contributions across all activity types."
            }
            "commits" => "Only commits that GitHub credits to this profile.",
            _ => {
                "All contributions from the GitHub calendar, including issues, pull requests and reviews."
            }
        };
        let open = self.points.len() > 1 && self.points.last().is_some_and(|v| v.open);
        let suffix = if open {
            " The dashed segment covers the current, incomplete month."
        } else {
            ""
        };
        format!(
            "{} – {}. {description}{suffix}",
            bucket(&self.points[0].key),
            date(through)
        )
    }

    pub fn labels(&self) -> Vec<(f64, String)> {
        if self.points.len() <= 24 {
            self.points
                .iter()
                .step_by(self.points.len().div_ceil(5))
                .map(|p| (p.x, axis_label(&p.key)))
                .collect()
        } else {
            let years: Vec<_> = self
                .points
                .iter()
                .filter(|p| p.key.ends_with("-01"))
                .collect();
            let step = years.len().div_ceil(10).max(1);
            years
                .into_iter()
                .step_by(step)
                .map(|p| (p.x, p.key[..4].to_owned()))
                .collect()
        }
    }
}
#[derive(Debug)]
pub struct Year {
    pub days: Vec<(NaiveDate, u64)>,
    pub weeks: usize,
    pub offset: usize,
    pub active: usize,
    pub longest: usize,
    pub count: u64,
}
impl Github {
    pub fn year(&self, year: i32) -> Year {
        let values = &self.years[&year];
        let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let offset = first.weekday().num_days_from_monday() as usize;
        let mut current = 0;
        let mut longest = 0;
        let days = values
            .iter()
            .enumerate()
            .map(|(i, &n)| {
                current = if n > 0 { current + 1 } else { 0 };
                longest = longest.max(current);
                (first + Days::new(i as u64), n)
            })
            .collect();
        Year {
            days,
            weeks: (offset + values.len()).div_ceil(7),
            offset,
            active: values.iter().filter(|&&n| n > 0).count(),
            longest,
            count: values.iter().sum(),
        }
    }
    pub fn series(&self, metric: &str, mode: &str) -> Result<History> {
        let name = match metric {
            "private" => "private contributions",
            "commits" => "commits",
            "all" => "contributions",
            _ => anyhow::bail!("unknown history measure"),
        };
        ensure!(
            matches!(mode, "cumulative" | "monthly") && !self.months.is_empty(),
            "invalid history"
        );
        let mut daily = BTreeMap::new();
        if metric == "all" {
            for &year in self.years.keys() {
                for (day, n) in self.year(year).days {
                    *daily
                        .entry(day.format("%Y-%m").to_string())
                        .or_insert(0_u64) += n;
                }
            }
        }
        let mut total = 0;
        let mut peak = None;
        let mut high = 0;
        let mut points = vec![];
        for (i, (key, row)) in self.months.iter().enumerate() {
            let count = match metric {
                "private" => row.private,
                "commits" => row.commits,
                _ => *daily
                    .get(key)
                    .ok_or_else(|| anyhow::anyhow!("missing calendar bucket"))?,
            };
            total += count;
            let open = i + 1 == self.months.len() && self.through.succ_opt().unwrap().day() != 1;
            if !open && (peak.is_none() || count > high) {
                peak = Some(i);
                high = count
            }
            let x = if self.months.len() == 1 {
                0.5
            } else {
                i as f64 / (self.months.len() - 1) as f64
            };
            points.push(Point {
                key: key.clone(),
                count,
                total,
                value: if mode == "cumulative" { total } else { count },
                open,
                x,
                y: 0.0,
            });
        }
        let max = points.iter().map(|p| p.value).max().unwrap();
        let unit = 10u64.pow((max / 4).max(1).ilog10());
        let step = [2, 4, 5, 10, 20]
            .into_iter()
            .map(|n| n * unit)
            .find(|n| n % 2 == 0 && n * 2 >= max)
            .unwrap()
            / 2;
        for p in &mut points {
            p.y = 1.0 - (p.value as f64) / (step * 4) as f64
        }
        Ok(History {
            points,
            step,
            name,
            peak,
            total,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_snapshot_roundtrip_and_private_guards() {
        let c = Catalog::embedded().unwrap();
        let a = Activity::embedded(&c).unwrap();
        let public: Activity = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        assert_eq!(public.figures(), a.figures());
        assert_eq!(public.github.year(2024).days.len(), 366);
        for (metric, _) in METRICS {
            for mode in ["cumulative", "monthly"] {
                let s = a.github.series(metric, mode).unwrap();
                assert!(s.points.iter().all(|p| (0.0..=1.0).contains(&p.y)));
                assert!(!s.points[s.peak.unwrap()].open);
                assert_eq!(s.total, s.points.iter().map(|p| p.count).sum::<u64>());
            }
        }
        let mut bad = a.clone();
        bad.snapshot.windows["7"]
            .projects
            .insert("private".into(), [0; 7]);
        assert!(bad.payload().is_err());
        let mut broken = a.clone();
        broken.github.months.pop_first();
        assert!(broken.validate().is_err());
        let mut broken = a.clone();
        broken.snapshot.windows["all"].usage[0] += 1;
        assert!(broken.validate().is_err());
        assert!(
            serde_json::from_str::<Personal>(r#"{"training":{"coordinates":"secret"}}"#).is_err()
        );
    }
}

use super::{cover::WIDTH, svg::*};
use anyhow::Result;
use portfolio::{
    HANDLE,
    activity::{Github, bucket, charts::curve, date, digits, history::History, short},
};
pub const GRAPHS: [&str; 2] = ["private", "commits"];
pub const ACTIVITY_TITLE: &str = "Samuel Scheit · Activity";
pub struct Graph {
    pub metric: &'static str,
    pub title: &'static str,
    pub series: History,
    pub through: String,
    pub url: String,
}
impl Graph {
    pub fn new(g: &Github, metric: &'static str) -> Result<Self> {
        let private = metric == "private";
        Ok(Self {
            metric,
            title: if private {
                "Private contributions"
            } else {
                "GitHub commits"
            },
            series: g.series(metric, "cumulative")?,
            through: date(g.through),
            url: format!(
                "https://commit-history.com/{HANDLE}{}",
                if private { "?metric=private" } else { "" }
            ),
        })
    }
    pub fn caption(&self) -> String {
        let d = &self.series;
        let note = if d.points.last().unwrap().open {
            "The last point includes the current month to date."
        } else {
            "All months are complete."
        };
        format!(
            "{} {} from {} through {}. {note}",
            digits(d.total),
            d.name,
            bucket(&d.points[0].key),
            self.through
        )
    }
    pub fn size(small: bool) -> (f64, f64) {
        if small { (480., 274.) } else { (WIDTH, 326.) }
    }
    pub fn body(&self, theme: Theme, small: bool) -> String {
        let (width, height) = Self::size(small);
        let (pad, x, y) = if small {
            (18., 53., 89.)
        } else {
            (26., 75., 100.)
        };
        let (w, h) = (width - x - pad, height - y - 44.);
        let (color, grid) = if theme == Theme::Dark {
            ("#91a5ff", "#30363d")
        } else {
            ("#3859f5", "#dee2ea")
        };
        let (d, right) = (&self.series, width - pad);
        let last = d.points.last().unwrap();
        let dates = format!("{} – {}", bucket(&d.points[0].key), self.through);
        let latest = format!(
            "+{} in {}{}",
            digits(last.count),
            bucket(&last.key),
            if last.open { " so far" } else { "" }
        );
        let mut content = format!(
            r#"<rect class="tile-line" x=".7" y=".7" width="{}" height="{}" stroke-width="1.4" rx="19"/>"#,
            width - 1.4,
            height - 1.4
        );
        content += &glyph(
            "github",
            pad,
            if small { 17 } else { 22 },
            if small { 21 } else { 25 },
            "ink",
        );
        content += &text(
            pad + if small { 31. } else { 36. },
            if small { 35 } else { 43 },
            self.title,
            if small { 20 } else { 23 },
            580,
            "ink linked",
            -0.042,
        );
        content += &text(
            pad,
            if small { 60 } else { 71 },
            &dates,
            if small { 14 } else { 16 },
            465,
            "muted",
            -0.024,
        );
        content += &text(
            right,
            if small { 36 } else { 46 },
            &digits(d.total),
            if small { 26 } else { 32 },
            585,
            "ink/end",
            -0.048,
        );
        content += &text(
            right,
            if small { 60 } else { 71 },
            &latest,
            if small { 14 } else { 15 },
            465,
            "muted/end",
            -0.016,
        );
        let mut path = curve(d, w, h, &format!("area-{}", self.metric), color, grid).into_string();
        path += &format!(
            r#"<circle cx="{}" cy="{}" r="5.4" fill="{color}" stroke-width="2.5" class="end-point"/>"#,
            last.x * w,
            last.y * h
        );
        content += &group(x, y, path);
        for i in 0..5 {
            content += &text(
                x - if small { 9. } else { 15. },
                y + (1. - i as f64 / 4.) * h + 5.,
                &short(i * d.step),
                14,
                465,
                "muted/end",
                -0.012,
            );
        }
        for (i, (dx, label)) in d.labels().iter().enumerate() {
            if !small || i % 2 == 0 {
                content += &text(
                    x + dx * w,
                    y + h + 26.,
                    label,
                    14,
                    465,
                    if i == 0 { "muted" } else { "muted/center" },
                    -0.012,
                )
            }
        }
        content
    }
}
impl Profile<'_> {
    pub fn report(&self, graphs: &[Graph]) -> Result<String> {
        let mut body = group(
            40,
            24,
            link(
                "../profile.svg",
                "Back to Samuel Scheit",
                254.,
                44.,
                text(1, 29, "← Samuel Scheit", 19, 530, "blue linked", -0.024),
                5,
            ),
        );
        body += &text(40, 126, "Activity", 49, 600, "ink", -0.054);
        body += &group(40, 151, self.facts(false));
        for (i, g) in graphs.iter().enumerate() {
            body += &group(
                40,
                304 + i * 355,
                link(
                    &g.url,
                    &g.caption(),
                    WIDTH,
                    Graph::size(false).1,
                    g.body(Theme::Auto, false),
                    19,
                ),
            );
        }
        let mut note = "Private contributions include multiple types of activity.".to_owned();
        if graphs[0].series.points.last().unwrap().open {
            note += " Current month totals are partial."
        }
        body += &text(40, 1042, &note, 18, 450, "mid", -0.024);
        Image::new(
            (1040., 1090.),
            ACTIVITY_TITLE,
            "AI usage, tracked time and GitHub commits",
            body,
        )
        .page()
        .encode(self.site, Theme::Auto)
    }
}

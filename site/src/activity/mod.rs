//! Public activity data. The local readers live in the publishing tool and cannot link into the app.
mod format;
mod projects;
pub use format::*;
mod validate;
pub use validate::{day, months};
#[cfg(any(feature = "web", feature = "browser"))]
pub mod charts;
pub mod history;
#[cfg(any(feature = "web", feature = "browser"))]
pub mod html;
use crate::{brand, catalog::Catalog};
use anyhow::{Result, ensure};
use chrono::{Datelike, NaiveDate};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const RANGES: [(&str, &str); 4] = [
    ("7", "7 days"),
    ("30", "30 days"),
    ("90", "90 days"),
    ("all", "All time"),
];
pub const PARTS: [&str; 4] = ["New input", "Output", "Cache writes", "Cache reads"];
pub type Counts = IndexMap<String, u64>;
pub type Series = BTreeMap<String, u64>;
pub type Usage = [u64; 6];
pub type ProjectUsage = [u64; 7];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NowPlaying {
    pub track: String,
    pub artist: String,
    pub playing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Snapshot {
    pub version: u8,
    pub collected: String,
    pub sources: BTreeMap<String, NaiveDate>,
    #[serde(rename = "firstAI")]
    pub first_ai: NaiveDate,
    pub first_time: NaiveDate,
    pub last_time: NaiveDate,
    pub dump_through: NaiveDate,
    pub timeout: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_listening: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_listening: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now_playing: Option<NowPlaying>,
    pub windows: IndexMap<String, Window>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Window {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub period: String,
    pub usage: Usage,
    pub ai_days: u32,
    pub time_days: u32,
    pub seconds: u64,
    #[serde(default)]
    pub listening_days: u32,
    #[serde(default)]
    pub listening_seconds: u64,
    #[serde(default)]
    pub plays: u64,
    pub models: Counts,
    pub categories: Counts,
    pub languages: Counts,
    #[serde(default, skip_serializing_if = "Counts::is_empty")]
    pub artists: Counts,
    #[serde(default, skip_serializing_if = "Counts::is_empty")]
    pub devices: Counts,
    pub projects: BTreeMap<String, ProjectUsage>,
    pub tokens: Series,
    pub time: Series,
    #[serde(default, skip_serializing_if = "Series::is_empty")]
    pub listening: Series,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    pub through: NaiveDate,
    pub days: BTreeMap<NaiveDate, u64>,
    pub since: NaiveDate,
    pub months: BTreeMap<String, Month>,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Month {
    pub commits: u64,
    pub private: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Github {
    pub through: NaiveDate,
    pub years: BTreeMap<i32, Vec<u64>>,
    pub since: NaiveDate,
    pub months: BTreeMap<String, Month>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Personal {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub training: Option<Training>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Training {
    pub from: NaiveDate,
    pub through: NaiveDate,
    pub activities: u64,
    pub kilometres: f64,
    pub months: Vec<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PublicProject {
    pub name: String,
    pub route: String,
    pub image: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Activity {
    #[serde(flatten)]
    pub snapshot: Snapshot,
    pub live: bool,
    pub projects: BTreeMap<String, PublicProject>,
    pub github: Github,
    pub personal: Personal,
}
impl std::ops::Deref for Activity {
    type Target = Snapshot;
    fn deref(&self) -> &Snapshot {
        &self.snapshot
    }
}
impl Calendar {
    pub fn github(self) -> Result<Github> {
        let mut years: BTreeMap<i32, Vec<u64>> = BTreeMap::new();
        for (day, value) in self.days {
            let row = years.entry(day.year()).or_default();
            ensure!(
                row.len() == day.ordinal0() as usize,
                "missing contribution day before {day}"
            );
            row.push(value);
        }
        let github = Github {
            through: self.through,
            years,
            since: self.since,
            months: self.months,
        };
        github.validate()?;
        Ok(github)
    }
}
impl Activity {
    pub fn new(
        catalog: &Catalog,
        snapshot: Snapshot,
        calendar: Calendar,
        personal: Personal,
        live: bool,
    ) -> Result<Self> {
        let data = Self {
            snapshot,
            live,
            projects: project_index(catalog),
            github: calendar.github()?,
            personal,
        };
        data.validate()?;
        Ok(data)
    }
    pub fn embedded(c: &Catalog) -> Result<Self> {
        Self::new(
            c,
            serde_json::from_str(include_str!("../../data/activity.json"))?,
            serde_json::from_str(include_str!("../../data/calendar.json"))?,
            serde_json::from_str(include_str!("../../data/personal-totals.json"))?,
            false,
        )
    }
    pub fn all(&self) -> &Window {
        &self.windows["all"]
    }
    pub fn figures(&self) -> [(&'static str, String); 4] {
        let w = self.all();
        [
            ("AI tokens", short(tokens(&w.usage))),
            ("Sessions", digits(w.usage[5])),
            ("Tracked time", hours(w.seconds, false)),
            (
                "GitHub commits",
                digits(self.github.months.values().map(|m| m.commits).sum()),
            ),
        ]
    }
    pub fn payload(&self) -> Result<String> {
        self.validate()?;
        let data = serde_json::to_string(self)?.replace('<', "\\u003c");
        Ok(format!(
            "window.dispatchEvent(new CustomEvent(\"scheit-activity\",{{detail:{data}}}));\n"
        ))
    }
}
pub fn project_index(c: &Catalog) -> BTreeMap<String, PublicProject> {
    c.projects
        .iter()
        .filter_map(|p| {
            Some((
                p.article()?.to_owned(),
                PublicProject {
                    name: p.name.clone(),
                    route: p.route.clone(),
                    image: p.icon.as_deref().map(|id| brand(id).to_owned()),
                },
            ))
        })
        .collect()
}
#[derive(Deserialize)]
pub struct Labels {
    pub models: Vec<(String, String)>,
    pub languages: Vec<String>,
    pub categories: BTreeMap<String, String>,
}
pub fn labels() -> Labels {
    serde_json::from_str(include_str!("../../data/labels.json")).expect("reviewed labels")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub period: String,
    pub metric: String,
    pub order: String,
    pub all_projects: bool,
    pub year: i32,
    pub history: String,
    pub view: String,
}
impl Options {
    pub fn new(data: &Activity) -> Self {
        Self {
            period: "all".into(),
            metric: "tokens".into(),
            order: "tokens".into(),
            all_projects: false,
            year: data.github.through.year(),
            history: "private".into(),
            view: "cumulative".into(),
        }
    }
}

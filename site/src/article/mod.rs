//! A single Markdown parser supplies both the accessible web article and the native reader.
use crate::catalog::slugify;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use regex::Regex;
use std::sync::LazyLock;
pub struct Article<'a> {
    pub minutes: usize,
    pub blocks: Vec<Block<'a>>,
    pub headings: Vec<Heading>,
}
#[derive(Clone, Debug)]
pub struct Heading {
    pub id: String,
    pub level: u8,
    pub label: String,
    pub stamp: Option<String>,
}
pub struct Clip {
    pub key: &'static str,
    pub label: &'static str,
    pub path: &'static str,
    #[cfg(feature = "embedded-media")]
    pub bytes: &'static [u8],
}
macro_rules! clip {
    ($key:literal,$label:literal) => {
        Clip {
            key: $key,
            label: $label,
            path: concat!("/media/skia/", $key, ".mp4"),
            #[cfg(feature = "embedded-media")]
            bytes: include_bytes!(concat!("../../media/skia/", $key, ".mp4")),
        }
    };
}
pub static CLIPS: [Clip; 3] = [
    clip!("comparison", "Side-by-side list rendering comparison"),
    clip!("scroll", "Scrolling example"),
    clip!("flatlist", "Skia list example"),
];
pub enum Block<'a> {
    Video(&'static Clip),
    Prose(&'a str),
    Markup(&'a str),
    Heading(Heading),
    Code { language: String, source: String },
    Demo(String),
}
pub fn strip_tags(s: &str) -> String {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    TAG.replace_all(s, "").trim().to_owned()
}
pub fn markdown(source: &str) -> Parser<'_> {
    Parser::new_ext(
        source,
        Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_MATH,
    )
}
pub fn parse(source: &str) -> Article<'_> {
    let minutes = strip_tags(source)
        .split_whitespace()
        .count()
        .div_ceil(225)
        .max(1);
    let mut headings = Vec::new();
    let mut blocks = Vec::new();
    let mut cursor = 0;
    let mut events = markdown(source).into_offset_iter();
    while let Some((e, span)) = events.next() {
        let block = match e {
            Event::Start(Tag::Heading { level, .. }) => {
                let mut label = String::new();
                for (child, _) in events.by_ref() {
                    match child {
                        Event::Text(s) | Event::Code(s) | Event::InlineMath(s) => {
                            label.push_str(&s)
                        }
                        Event::End(TagEnd::Heading(_)) => break,
                        _ => {}
                    }
                }
                let stamp = label
                    .split_once(" · ")
                    .filter(|(s, _)| s.len() <= 6 && s.starts_with(|c: char| c.is_ascii_digit()))
                    .map(|(s, _)| s.to_owned());
                if let Some((_, suffix)) = label.split_once(" · ")
                    && stamp.is_some()
                {
                    label = suffix.to_owned()
                }
                let heading = Heading {
                    id: slugify(&label),
                    level: level as u8,
                    label,
                    stamp,
                };
                if heading.level == 2 {
                    headings.push(heading.clone())
                }
                Block::Heading(heading)
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let language = match kind {
                    CodeBlockKind::Fenced(lang) => {
                        lang.split_whitespace().next().unwrap_or("").to_string()
                    }
                    _ => String::new(),
                };
                let mut source = String::new();
                for (child, _) in events.by_ref() {
                    match child {
                        Event::Text(s) => source.push_str(&s),
                        Event::End(TagEnd::CodeBlock) => break,
                        _ => {}
                    }
                }
                if source.ends_with('\n') {
                    source.pop();
                }
                Block::Code { language, source }
            }
            Event::Start(Tag::HtmlBlock) => {
                for (other, _) in events.by_ref() {
                    if matches!(other, Event::End(TagEnd::HtmlBlock)) {
                        break;
                    }
                }
                let html = source[span.clone()].trim();
                if let Some(name) = html
                    .strip_prefix("<!-- demo:")
                    .and_then(|v| v.strip_suffix("-->"))
                {
                    Block::Demo(name.trim().to_owned())
                } else if let Some(key) = html
                    .strip_prefix("<!-- video:")
                    .and_then(|v| v.strip_suffix("-->"))
                {
                    Block::Video(
                        CLIPS
                            .iter()
                            .find(|c| c.key == key.trim())
                            .expect("unregistered video"),
                    )
                } else {
                    Block::Markup(html)
                }
            }
            _ => continue,
        };
        let prose = source[cursor..span.start].trim();
        if !prose.is_empty() {
            blocks.push(Block::Prose(prose))
        }
        cursor = span.end;
        blocks.push(block);
    }
    let rest = source[cursor..].trim();
    if !rest.is_empty() {
        blocks.push(Block::Prose(rest))
    }
    Article {
        minutes,
        blocks,
        headings,
    }
}
#[derive(serde::Deserialize)]
pub struct District {
    pub wahlkreis: String,
    pub partei: String,
    pub bundesland_id: String,
    pub wahlkreis_id: String,
    pub wahlkreis_source: String,
    #[serde(rename = "bundesStimmen")]
    pub federal: i64,
    #[serde(rename = "wahlkreisStimmen")]
    pub district: i64,
    pub diff: i64,
}
impl District {
    pub fn url(&self) -> String {
        assert!(
            [&self.bundesland_id, &self.wahlkreis_id]
                .iter()
                .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        );
        assert!(self.wahlkreis_source.starts_with("https://"));
        format!(
            "https://www.bundeswahlleiterin.de/bundestagswahlen/2025/ergebnisse/bund-99/land-{}/wahlkreis-{}.html",
            self.bundesland_id, self.wahlkreis_id
        )
    }
}
pub static DISTRICTS: LazyLock<Vec<District>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/election/list.json")).unwrap());
pub fn totals() -> (Vec<(String, i64)>, i64) {
    let values: indexmap::IndexMap<String, i64> =
        serde_json::from_str(include_str!("../../data/election/total.json")).unwrap();
    let mut rows: Vec<_> = values.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let total = rows.iter().map(|(_, n)| n.abs()).sum();
    (rows, total)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips_are_media_on_every_host() {
        let a = parse(crate::source("react-native-skia-list"));
        let keys = a
            .blocks
            .iter()
            .filter_map(|b| {
                if let Block::Video(c) = b {
                    Some(c.key)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(keys, ["comparison", "scroll", "flatlist"]);
        assert!(
            a.blocks
                .iter()
                .all(|b| !matches!(b,Block::Prose(s) if s.contains("<video")))
        );
    }
    #[test]
    fn all_examples_and_headings() {
        let c = crate::catalog::Catalog::embedded().unwrap();
        let mut demos = vec![];
        for slug in c
            .stories()
            .map(|p| &p.story().slug)
            .chain(c.posts.iter().map(|p| &p.slug))
        {
            let a = parse(crate::source(slug));
            assert!(a.minutes > 0 && !a.headings.is_empty(), "{slug}");
            let mut ids = std::collections::BTreeSet::new();
            for h in a.headings {
                assert!(ids.insert(h.id));
            }
            for block in a.blocks {
                if let Block::Demo(name) = block {
                    demos.push(name)
                }
            }
        }
        assert_eq!(demos.len(), 16);
        assert!(
            DISTRICTS
                .iter()
                .all(|r| r.url().contains("bundeswahlleiterin.de"))
        );
        assert_eq!(
            parse(crate::source("pi-harness"))
                .headings
                .iter()
                .filter(|h| h.stamp.is_some())
                .count(),
            7
        )
    }
}

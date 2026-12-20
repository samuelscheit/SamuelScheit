use crate::HANDLE;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub const PICKS: [&str; 5] = ["tenorm", "myrodex", "nativeview", "respond", "spacebar"];
pub const JOURNAL: &str = "pi-harness";
pub const PAGE_SIZE: usize = 17;
pub const FILTERS: [(&str, &str); 5] = [
    ("All", "All"),
    ("Stories", "Deep dives"),
    ("Projects", "Projects"),
    ("Clients", "Client work"),
    ("Contributions", "Contributions"),
];
pub const SORTS: [(&str, &str); 5] = [
    ("featured", "Featured first"),
    ("commits", "Most commits"),
    ("prs", "Most pull requests"),
    ("recent", "Newest first"),
    ("name", "Name A–Z"),
];

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Kind {
    Projects,
    Clients,
    Contributions,
}
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Projects => "Projects",
            Self::Clients => "Clients",
            Self::Contributions => "Contributions",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub name: String,
    pub desc: String,
    pub year: u16,
    pub tech: String,
    pub url: String,
    pub archived: bool,
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glyph: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stars: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prs: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commits: Option<u64>,
}
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Story {
    pub name: String,
    pub slug: String,
    pub summary: String,
    pub role: String,
    pub category: String,
    pub year: String,
    pub title: String,
    pub intro: String,
    pub links: Vec<(String, String)>,
}
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Post {
    pub slug: String,
    pub path: String,
    pub date: String,
    pub short_date: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub description: String,
    pub lang: Option<String>,
    pub image: Option<String>,
    #[serde(default)]
    pub links: Vec<(String, String)>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Chapter {
    pub id: String,
    pub period: String,
    pub title: String,
    pub body: String,
}
#[derive(Debug, Clone)]
pub struct Credit {
    pub label: &'static str,
    pub icon: &'static str,
    pub count: u64,
    pub href: String,
}
#[derive(Debug, Clone)]
pub struct Project {
    pub entry: Entry,
    pub order: usize,
    pub story: Option<Story>,
    pub route: String,
    pub credits: Vec<Credit>,
    pub key: String,
    pub search: String,
}
impl std::ops::Deref for Project {
    type Target = Entry;
    fn deref(&self) -> &Entry {
        &self.entry
    }
}
pub fn normalized(text: &str) -> String {
    text.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}
pub fn slugify(text: &str) -> String {
    normalized(text)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
pub fn repository(url: &str) -> Option<(&str, &str)> {
    let mut parts = url.strip_prefix("https://github.com/")?.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    [owner, name]
        .iter()
        .all(|v| {
            !matches!(*v, "" | "." | "..")
                && v.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        })
        .then_some((owner, name))
}
impl Entry {
    pub fn credits(&self) -> Result<Vec<Credit>> {
        if self.kind != Kind::Contributions {
            return Ok(vec![]);
        }
        let (owner, name) =
            repository(&self.url).context("contribution needs a GitHub repository")?;
        let root = format!("https://github.com/{owner}/{name}");
        let mut links = vec![];
        let prs = self.prs.context("missing PR count")?;
        let commits = self.commits.context("missing commit count")?;
        if prs > 0 {
            links.push(Credit {
                label: "pull request",
                icon: "pull",
                count: prs,
                href: format!("{root}/pulls?q=is%3Apr+author%3A{HANDLE}"),
            });
        }
        if commits > 0 {
            links.push(Credit {
                label: "commit",
                icon: "commit",
                count: commits,
                href: format!("{root}/commits?author={HANDLE}"),
            });
        }
        ensure!(!links.is_empty(), "no verified history for {}", self.name);
        Ok(links)
    }
}
impl Project {
    fn new(entry: Entry, order: usize, stories: &[Story]) -> Result<Self> {
        let story = stories.iter().find(|s| s.name == entry.name).cloned();
        let credits = entry.credits()?;
        let route = if let Some(s) = &story {
            format!("/projects/{}/", s.slug)
        } else {
            match entry.name.as_str() {
                "React Native Skia List" => "/blog/2024/react-native-skia-list/",
                "Bundestagswahl 2025" => "/blog/2025/bundestagswahl/",
                "PHONT" => "/projects/puppeteer-stream/#phont",
                _ => credits.first().map_or(entry.url.as_str(), |c| &c.href),
            }
            .to_owned()
        };
        // Index the same public metadata once for the native list and the browser.
        // Repository names often differ from the title used on a project card.
        let key = slugify(&entry.name);
        let mut search = format!(
            "{} {} {} {} {} {key}",
            entry.name, entry.desc, entry.tech, entry.year, entry.url
        );
        if let Some(s) = &story {
            search.push_str(&format!(
                " {} {} {} {} {}",
                s.slug, s.title, s.category, s.role, s.summary
            ));
        }
        if entry.name == "Baileys" {
            search.push_str(" WhatsApp");
        }
        Ok(Self {
            entry,
            order,
            story,
            route,
            credits,
            key,
            search: normalized(&search),
        })
    }
    pub fn article(&self) -> Option<&str> {
        (self.route.starts_with('/') && !self.route.contains('#'))
            .then(|| self.route.trim_end_matches('/').rsplit('/').next().unwrap())
    }
    pub fn featured(&self) -> bool {
        self.story
            .as_ref()
            .is_some_and(|s| PICKS.contains(&s.slug.as_str()))
    }
    pub fn headline(&self) -> &str {
        self.story.as_ref().map_or(&self.desc, |s| &s.summary)
    }
    pub fn story(&self) -> &Story {
        self.story
            .as_ref()
            .expect("story selected from reviewed list")
    }
    pub fn cover_art(&self) -> Option<&str> {
        if self.featured() {
            Some(&self.story().slug)
        } else {
            self.cover.as_deref()
        }
    }
    pub fn poster(&self) -> Option<String> {
        self.cover_art()
            .map(|s| format!("/media/art/{s}.webp"))
            .or_else(|| {
                self.banner
                    .as_ref()
                    .map(|s| format!("/media/social/{s}.webp"))
            })
    }
}
#[derive(Debug, Clone)]
pub struct Catalog {
    pub projects: Vec<Project>,
    pub posts: Vec<Post>,
    pub chapters: Vec<Chapter>,
    story_order: Vec<usize>,
}
impl Catalog {
    pub fn embedded() -> Result<Self> {
        Self::read(include_str!("../data/projects.json"))
    }
    pub fn read(json: &str) -> Result<Self> {
        let entries: Vec<Entry> = serde_json::from_str(json)?;
        let stories: Vec<Story> = serde_json::from_str(include_str!("../data/stories.json"))?;
        let projects = entries
            .into_iter()
            .enumerate()
            .map(|(i, e)| Project::new(e, i, &stories))
            .collect::<Result<Vec<_>>>()?;
        let story_order = stories
            .iter()
            .map(|s| {
                projects
                    .iter()
                    .position(|p| p.name == s.name)
                    .with_context(|| format!("orphan story {}", s.slug))
            })
            .collect::<Result<Vec<_>>>()?;
        let posts = serde_json::from_str(include_str!("../data/posts.json"))?;
        let chapters = serde_json::from_str(include_str!("../data/chapters.json"))?;
        Ok(Self {
            projects,
            posts,
            chapters,
            story_order,
        })
    }
    pub fn stories(&self) -> impl Iterator<Item = &Project> {
        self.story_order.iter().map(|&i| &self.projects[i])
    }
    pub fn story(&self, slug: &str) -> &Project {
        self.stories()
            .find(|p| p.story().slug == slug)
            .expect("reviewed project slug")
    }
    pub fn featured(&self) -> impl Iterator<Item = &Project> {
        PICKS.map(|s| self.story(s)).into_iter()
    }
    pub fn group(&self, kind: Kind) -> Vec<&Project> {
        let mut rows: Vec<_> = self.projects.iter().filter(|p| p.kind == kind).collect();
        if kind == Kind::Projects {
            let priority = [
                "React Native Skia List",
                "Bundestagswahl 2025",
                "Browser fingerprinting",
                "Discord Bot Client",
                "CCC Berlin Service Point",
            ];
            rows.sort_by_key(|p| {
                if let Some(i) = PICKS.iter().position(|s| Some(*s) == p.article()) {
                    (0, i)
                } else if let Some(i) = self.story_order.iter().position(|&i| p.order == i) {
                    (1, i)
                } else if let Some(i) = priority.iter().position(|name| *name == p.name) {
                    (2, i)
                } else {
                    (3, usize::from(p.banner.is_none()))
                }
            })
        } else if kind == Kind::Contributions {
            let priority = [
                "Baileys",
                "React Native Skia",
                "spacebarchat/server",
                "langchain-ai/langchainjs",
            ];
            rows.sort_by_key(|p| {
                (
                    priority
                        .iter()
                        .position(|s| *s == p.name)
                        .unwrap_or(priority.len()),
                    Reverse(p.year),
                    Reverse(p.commits),
                )
            });
        }
        rows
    }
}

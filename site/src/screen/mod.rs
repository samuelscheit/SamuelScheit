//! Each host renders the same ordered sections and links. Only the presentation differs.
mod surface;
pub use surface::{Host, Portfolio};
pub mod search;
use crate::{AUTHOR, catalog::*};
pub const NAV: [(&str, &str); 4] = [
    ("Home", "/"),
    ("Projects", "/projects/"),
    ("Writing", "/writing/"),
    ("About", "/about/"),
];
pub const STATS: &str = "/about/stats/";
pub const ABOUT: &str = "I’m Samuel, a software engineer and founder from Munich. I learn best when I want to build something.";
pub const WORK: &str = "Products I’ve built, experiments that turned into libraries, and open-source projects I’ve contributed to.";
pub const WRITING: &str = "Engineering articles, research and the stories behind my projects.";
pub const SIGN_OFF: &str = "What are you building?";
pub const CONTACT: &str = "I’d love to hear about a hard problem you’re working on.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Projects,
    Writing,
    About,
    Activity,
    Story(usize),
    Post(usize),
    Missing,
}

#[derive(Clone, Debug)]
pub struct Reading<'a> {
    pub title: &'a str,
    pub kind: &'a str,
    pub date: String,
    pub href: &'a str,
    pub lang: &'a str,
}
impl<'a> From<&'a Post> for Reading<'a> {
    fn from(p: &'a Post) -> Self {
        Self {
            title: &p.title,
            kind: &p.kind,
            date: p.short_date.clone(),
            href: &p.path,
            lang: p.lang.as_deref().unwrap_or("en"),
        }
    }
}
#[derive(Clone)]
pub enum Section<'a> {
    Intro,
    Spotlight(&'a Post),
    Featured,
    ActivitySummary,
    Archive,
    About(&'a [Chapter]),
    Dashboard,
    Reading {
        heading: &'static str,
        link: (&'static str, &'static str),
        items: Vec<Reading<'a>>,
    },
    Story {
        project: &'a Project,
        next: &'a Project,
    },
    Post {
        article: &'a Post,
        next: &'a Post,
    },
    Missing,
}

pub struct Page<'a> {
    pub route: Route,
    pub path: &'a str,
    pub nav: &'static str,
    pub title: &'a str,
    pub description: &'a str,
    pub image: String,
    pub lang: &'a str,
    pub sections: Vec<Section<'a>>,
}
impl Page<'_> {
    pub fn article(&self) -> bool {
        matches!(self.route, Route::Story(_) | Route::Post(_))
    }
}
impl Catalog {
    pub fn routes(&self) -> impl Iterator<Item = Route> {
        [
            Route::Home,
            Route::Projects,
            Route::Writing,
            Route::About,
            Route::Activity,
        ]
        .into_iter()
        .chain((0..self.stories().count()).map(Route::Story))
        .chain((0..self.posts.len()).map(Route::Post))
    }
    pub fn route(&self, path: &str) -> Route {
        let path = path
            .split(['?', '#'])
            .next()
            .unwrap_or_default()
            .trim_end_matches("index.html")
            .trim_end_matches('/');
        self.routes()
            .find(|r| self.path(*r).trim_end_matches('/') == path)
            .unwrap_or(Route::Missing)
    }
    pub fn deep_link(&self, url: &str) -> Option<Route> {
        let target = if let Some(path) = url.strip_prefix("scheit://") {
            format!("/{}", path.trim_start_matches('/'))
        } else if let Some(path) = url.strip_prefix(crate::DOMAIN)
            && (path.is_empty()
                || path.starts_with('/')
                || path.starts_with('?')
                || path.starts_with('#'))
        {
            path.to_owned()
        } else {
            return None;
        };
        let route = self.route(&target);
        (route != Route::Missing).then_some(route)
    }
    pub fn path(&self, route: Route) -> &str {
        match route {
            Route::Home => "/",
            Route::Projects => "/projects/",
            Route::Writing => "/writing/",
            Route::About => "/about/",
            Route::Activity => STATS,
            Route::Story(i) => &self.stories().nth(i).unwrap().route,
            Route::Post(i) => &self.posts[i].path,
            Route::Missing => "/404.html",
        }
    }
    pub fn articles(&self) -> Vec<Reading<'_>> {
        let log = self.story(JOURNAL);
        std::iter::once(Reading {
            title: &log.story().title,
            kind: "Engineering",
            date: "Dec 2026".to_owned(),
            href: &log.route,
            lang: "en",
        })
        .chain(self.posts.iter().map(Reading::from))
        .collect()
    }
    pub fn page(&self, route: Route) -> Page<'_> {
        use Route::*;
        let mut image = "/media/share/home.jpg".to_owned();
        let mut lang = "en";
        let (nav, title, description, sections) = match route {
            Home => (
                "Home",
                AUTHOR,
                crate::SUBTITLE,
                vec![
                    Section::Intro,
                    Section::Spotlight(&self.posts[0]),
                    Section::Featured,
                    Section::ActivitySummary,
                    Section::Reading {
                        heading: "Recent writing",
                        link: ("/writing/", "All writing"),
                        items: self.posts.iter().map(Reading::from).take(4).collect(),
                    },
                ],
            ),
            Projects => (
                "Projects",
                "Projects",
                "Browse software projects, client work and open-source contributions by Samuel Scheit.",
                vec![Section::Archive],
            ),
            Writing => (
                "Writing",
                "Writing",
                "Essays, engineering notes and research by Samuel Scheit.",
                vec![
                    Section::Reading {
                        heading: "Articles",
                        link: ("/feed.xml", "RSS feed"),
                        items: self.articles(),
                    },
                    Section::Reading {
                        heading: "Project stories",
                        link: ("/projects/", "All projects"),
                        items: self
                            .stories()
                            .filter(|p| p.story().slug != JOURNAL)
                            .map(|p| Reading {
                                title: &p.story().title,
                                kind: &p.name,
                                date: p.year.to_string(),
                                href: &p.route,
                                lang: "en",
                            })
                            .collect(),
                    },
                ],
            ),
            About => (
                "About",
                "About",
                "Samuel Scheit on Minecraft servers, Spacebar, Respond, studying at TUM and building Tenorm, Myrodex and NativeView.",
                vec![Section::About(&self.chapters)],
            ),
            Activity => (
                "About",
                "Activity",
                "My AI usage, time tracked with WakaTime and GitHub contribution history, with breakdowns by project.",
                vec![Section::Dashboard],
            ),
            Story(i) => {
                let project = self.stories().nth(i).unwrap();
                let next = self
                    .stories()
                    .nth(i + 1)
                    .unwrap_or_else(|| self.stories().next().unwrap());
                let s = project.story();
                if project.cover_art().is_some() {
                    image = format!("/media/share/{}.jpg", s.slug)
                } else if let Some(b) = &project.banner {
                    image = format!("/media/social/{b}.webp")
                }
                (
                    "Projects",
                    s.title.as_str(),
                    s.intro.as_str(),
                    vec![Section::Story { project, next }],
                )
            }
            Post(i) => {
                let article = &self.posts[i];
                let next = &self.posts[(i + 1) % self.posts.len()];
                if let Some(img) = &article.image {
                    image = img.clone()
                }
                lang = article.lang.as_deref().unwrap_or("en");
                (
                    "Writing",
                    article.title.as_str(),
                    article.description.as_str(),
                    vec![Section::Post { article, next }],
                )
            }
            Missing => (
                "",
                "Page not found",
                "This page couldn’t be found.",
                vec![Section::Missing],
            ),
        };
        Page {
            route,
            nav,
            title,
            description,
            image,
            lang,
            path: self.path(route),
            sections,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes_are_complete_and_distinct() {
        let c = Catalog::embedded().unwrap();
        assert_eq!(c.routes().count(), 20);
        for route in c.routes() {
            let page = c.page(route);
            assert_eq!(c.route(page.path), route);
            assert_eq!(c.deep_link(&format!("scheit://{}", page.path)), Some(route));
            assert_eq!(
                c.deep_link(&format!("{}{}", crate::DOMAIN, page.path)),
                Some(route)
            );
            assert_eq!(
                c.route(&format!("{}index.html?from=app#x", page.path)),
                route
            );
            assert!(!page.sections.is_empty());
            if page.article() {
                assert!(
                    !crate::source(page.path.trim_end_matches('/').rsplit('/').next().unwrap())
                        .is_empty()
                );
            }
        }
        assert_eq!(c.route("/writing/from-bots-to-nativeview/"), Route::Missing);
        for url in [
            "https://samuelscheit.com.evil/about",
            "scheit://invalid",
            "mailto:user@example.com",
        ] {
            assert!(c.deep_link(url).is_none());
        }
        assert!(
            c.page(Route::Home)
                .sections
                .iter()
                .all(|s| !matches!(s, Section::Dashboard))
        );
    }
    #[test]
    fn credits_and_priority() {
        let c = Catalog::embedded().unwrap();
        assert_eq!(c.projects.len(), 85);
        let work = c.group(Kind::Projects);
        assert_eq!(work.len(), 46);
        assert_eq!(
            [work[0].name.as_str(), work[1].name.as_str()],
            ["Tenorm", "Myrodex"]
        );
        let links = c.group(Kind::Contributions);
        assert_eq!(links.len(), 37);
        assert_eq!(links[0].name, "Baileys");
        assert_eq!(
            links[0].route,
            "https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit"
        );
        assert_eq!(links.iter().flat_map(|p| &p.credits).count(), 63);
        assert!(
            links
                .iter()
                .all(|p| p.credits.iter().all(|h| h.href.ends_with(crate::HANDLE)))
        );
        for bad in [
            "https://github.com/",
            "https://github.com/../repo",
            "https://example.com/o/r",
        ] {
            assert!(repository(bad).is_none());
        }
    }
}

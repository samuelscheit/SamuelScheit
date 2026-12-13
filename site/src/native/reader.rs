use super::*;
use crate::{
    activity::{PARTS, digits, hours, short, tokens},
    article::{self, Article, Block, strip_tags},
    source,
};
use nativeview::{
    markdown::{MarkdownCallbacks, MarkdownView},
    modules::media_fit::ImageFit,
};
use nativeview_clipboard::{ClipboardBackend, DirectClipboardClient};
use regex::Regex;
use std::sync::LazyLock;
impl Ui {
    pub fn prose(&self, source: &str) -> AnyView {
        let app = self.app.clone();
        let state = self.state;
        let callbacks = MarkdownCallbacks::new()
            .with_on_link(move |href| {
                let path = href.strip_prefix(crate::DOMAIN).unwrap_or(href);
                let route = app.catalog.route(path);
                if path.starts_with('/') && route != Route::Missing {
                    state.go(route)
                } else {
                    let target = if path.starts_with('/') {
                        format!("{}{path}", crate::DOMAIN)
                    } else {
                        href.to_owned()
                    };
                    nativeview::ui::open_external_url(&target);
                }
            })
            .with_on_copy_code(|code| {
                if let Some(client) =
                    nativeview::app::use_direct_host().client::<DirectClipboardClient>()
                {
                    let _ = client.write_text(code);
                }
            });
        any(MarkdownView::new(source.to_owned()).callbacks(Some(callbacks)))
    }
    pub fn story(&self, project: &Project, next: &Project) -> Node {
        let s = project.story();
        let article = article::parse(source(&s.slug));
        let links = s
            .links
            .iter()
            .map(|(name, href)| {
                let label =
                    if let Some(n) = project.stars.filter(|&n| n > 0 && name == "Source code") {
                        format!("{name} · {} stars", digits(n))
                    } else {
                        name.clone()
                    };
                self.link(&label, href)
            })
            .collect::<Vec<_>>();
        let byline = format!(
            "{}  ·  {}  ·  {}  ·  {} min",
            s.role, s.category, s.year, article.minutes
        );
        let head = node(col(13.)).children((
            self.link("Projects", "/projects/"),
            text(&project.name, 16., 590, self.ink.blue),
            self.page_title(&s.title),
            self.body(&s.intro),
            node(wrap(14.)).children(links),
            self.small(byline),
        ));
        let art = project
            .poster()
            .map(|path| self.illustration(&path, &project.name));
        let next = self.next(
            &format!("Next project · {}", next.name),
            &next.story().title,
            &next.route,
        );
        node(col(19.)).children((
            head,
            art,
            self.recorded(&s.slug),
            self.blocks(article),
            next,
        ))
    }
    pub fn post(&self, p: &Post, next: &Post) -> Node {
        let article = article::parse(source(&p.slug));
        let de = p.lang.as_deref() == Some("de");
        let line = format!(
            "{}  ·  {}  ·  {} {}",
            crate::AUTHOR,
            p.date,
            article.minutes,
            if de { "Min." } else { "min read" }
        );
        let header = node(col(12.)).children((
            self.link("Writing", "/writing/"),
            self.page_title(&p.title),
            self.body(&p.description),
            self.small(line),
        ));
        let next = self.next(
            if de { "Weiterlesen" } else { "Next article" },
            &next.title,
            &next.path,
        );
        node(col(19.)).children((header, self.recorded(&p.slug), self.blocks(article), next))
    }
    fn recorded(&self, slug: &str) -> Option<Node> {
        let v = self.app.activity.all().projects.get(slug)?;
        let total = tokens(v);
        if total == 0 && v[6] == 0 {
            return None;
        }
        let mut pieces = vec![];
        if total > 0 {
            pieces.push(format!("{} AI tokens", short(total)))
        }
        if v[6] > 0 {
            pieces.push(format!("{} tracked", hours(v[6], true)))
        }
        let ui = self.clone();
        let metrics = *v;
        let expanded = LocalSignal::new(false);
        let label = pieces.join("  ·  ");
        let details = nativeview::view::Show::new(
            move || expanded.get(),
            move || {
                let mut rows = Vec::new();
                if total > 0 {
                    for (k, n) in PARTS.into_iter().zip(metrics) {
                        rows.push(ui.fact(k, &digits(n)))
                    }
                    rows.push(ui.fact("Model calls", &digits(metrics[4])));
                    rows.push(ui.fact("Sessions", &digits(metrics[5])));
                }
                node(col(9.)).children((
                    rows,
                    ui.small("Totals cover the available records for this project."),
                    ui.link("Compare projects", STATS),
                ))
            },
        );
        let toggle = tap(
            "Recorded activity",
            spread(),
            (
                text(label, 15., 560, self.ink.ink),
                Text(move || if expanded.get() { "−" } else { "+" }).style(style(
                    21.,
                    540,
                    self.ink.blue,
                )),
            ),
            move || expanded.set(!expanded.peek()),
        );
        Some(node(self.panel()).children((self.small("Recorded activity"), toggle, details)))
    }
    fn next(&self, label: &str, title: &str, path: &str) -> Node {
        self.go(
            title,
            path,
            self.panel(),
            (self.small(label), text(title, 20., 590, self.ink.blue)),
        )
    }
    fn blocks(&self, article: Article<'_>) -> Node {
        let sections = article
            .blocks
            .into_iter()
            .map(|b| match b {
                Block::Video(clip) => any(self.video(clip)),
                Block::Prose(markdown) => self.prose(markdown),
                Block::Markup(markup) => self.raw_block(markup),
                Block::Heading(h) => {
                    let date = h.stamp.as_ref().map(|d| text(d, 14., 520, self.ink.blue));
                    any(node(col(5.).padding_top(12.))
                        .test_id(format!("section-{}", h.id))
                        .children((
                            date,
                            title(&h.label, if h.level == 2 { 24. } else { 20. }, self.ink.ink),
                        )))
                }
                Block::Code { language, source } => {
                    self.prose(&format!("~~~{language}\n{source}\n~~~"))
                }
                Block::Demo(name) => self.demo(&name),
            })
            .collect::<Vec<_>>();
        node(col(13.)).children(sections)
    }
    fn illustration(&self, path: &str, alt: &str) -> Node {
        let side = if self.compact() { 190. } else { 305. };
        let bg = if path.contains("/art/") {
            self.ink.surface
        } else {
            self.ink.paper
        };
        let s = col(0.)
            .height_px(side)
            .width_pct(100.)
            .border_radius(13.)
            .overflow(Overflow::Hidden)
            .bg(bg);
        let large = LocalSignal::new(false);
        let url = path.to_owned();
        let title = alt.to_owned();
        let preview = nativeview::view::Match::new(
            move || large.get(),
            move |&open| {
                image(
                    &url,
                    &title,
                    s.clone().height_px(if open { side * 2. } else { side }),
                    ImageFit::Contain,
                )
            },
        );
        tap(alt, col(0.).width_pct(100.), preview, move || {
            large.set(!large.peek())
        })
    }
    fn raw_block(&self, markup: &str) -> AnyView {
        static IMAGE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"<img [^>]*src="([^"]+)"[^>]*>"#).unwrap());
        static ALT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"alt="([^"]*)""#).unwrap());
        static LINK: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"(?s)<a [^>]*href="([^"]+)"[^>]*>(.*?)</a>"#).unwrap());
        let mut parts: Vec<AnyView> = vec![];
        for item in markup.split("</figure>") {
            let mut alt = "Image";
            for capture in IMAGE.captures_iter(item) {
                let src = &capture[1];
                alt = ALT
                    .captures(capture.get(0).unwrap().as_str())
                    .and_then(|v| v.get(1))
                    .map_or("Image", |v| v.as_str());
                if asset(src).is_some() {
                    parts.push(any(self.illustration(src, alt)))
                } else {
                    parts.push(any(self.link(alt, src)))
                }
            }
            let mut copy = strip_tags(&LINK.replace_all(&item.replace("</span><span>", " · "), ""));
            if !copy.is_empty() {
                copy = copy.replace("&amp;", "&").replace("&nbsp;", " ");
                parts.push(any(self.small(copy)));
            }
            let mut shown = std::collections::BTreeSet::new();
            for a in LINK.captures_iter(item) {
                if !shown.insert(a.get(1).unwrap().as_str()) {
                    continue;
                }
                let label = strip_tags(&a[2]);
                parts.push(any(
                    self.link(if label.is_empty() { alt } else { &label }, &a[1])
                ));
            }
        }
        if parts.is_empty() {
            AnyView::empty()
        } else {
            any(node(col(7.)).children(parts))
        }
    }
}

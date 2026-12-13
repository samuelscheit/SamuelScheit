use super::{editorial, element::*, layout::*, projects};
use crate::{
    activity::{Activity, Options, html as charts},
    catalog::*,
    screen::*,
    visual::*,
};
use maud::{Markup, PreEscaped, html};
use nativeview::view::{AnyView, Node};

pub struct Web {
    pub year: i32,
}
impl Host for Web {
    fn frame(&self, page: &Page<'_>, sections: Vec<AnyView>) -> AnyView {
        AnyView::new(frame(page, sections, self.year))
    }
    fn section(&self, app: &Portfolio, section: &Section<'_>) -> AnyView {
        let (c, a) = (&app.catalog, &app.activity);
        match section {
            Section::Intro => AnyView::new(hero(c)),
            Section::Featured => AnyView::new(projects::selected(c)),
            Section::ActivitySummary => AnyView::new(summary(a, true)),
            Section::Archive => AnyView::new(projects::archive(c)),
            Section::About(chapters) => AnyView::new(about(a, chapters)),
            Section::Dashboard => AnyView::new(
                el("article", "wrap stats-page")
                    .attr("data-activity", "dashboard")
                    .attr("data-version", &a.collected)
                    .rich(charts::dashboard(a, &Options::new(a), 0)),
            ),
            Section::Reading {
                heading,
                link,
                items,
            } => AnyView::new(reading(heading, *link, items)),
            Section::Story { project, next } => AnyView::new(editorial::project(a, project, next)),
            Section::Post { article, next } => AnyView::new(editorial::post(a, article, next)),
            Section::Missing => AnyView::new(el("section", "page-intro wrap").with((
                el("h1", "").text("Page not found."),
                el("p", "").with(anchor("/", "text-link").text("Back to Samuel Scheit →")),
            ))),
        }
    }
}
fn inline(p: &Project) -> Markup {
    html! {a.in-project href=(&p.route){(badge(p.icon.as_deref().unwrap()))(&p.name)}}
}
fn hero(c: &Catalog) -> Node {
    let picks: Vec<_> = c.featured().take(3).collect();
    el("section","intro wrap").with((
        div("intro-copy").with((
            title(crate::AUTHOR),
            el("p","").text(crate::SUBTITLE),
            el("p","now").rich(html!{"Currently building "(inline(picks[0]))", "(inline(picks[1]))" and "(inline(picks[2]))"."}),
            socials()
        )),photo()
    ))
}
fn summary(a: &Activity, home: bool) -> Element {
    el(
        "section",
        if home {
            "wrap home-activity stats-link-wrap"
        } else {
            "stats-link-wrap"
        },
    )
    .attr("aria-label", "Activity")
    .attr("data-activity", "about")
    .attr("data-version", &a.collected)
    .rich(charts::summary(a, STATS))
}
fn reading(name: &str, link: (&str, &str), items: &[Reading<'_>]) -> Node {
    let section = if name == "Recent writing" {
        el("section", "wrap writing-section")
    } else {
        el("section", "").id(&slugify(name))
    };
    let entries=items.iter().map(|i|anchor(i.href,"reading-entry").rich(html!{
        span.article-name lang=(i.lang){(i.title)}span.article-type{(i.kind)}span.article-date{(&i.date)}(icon("arrow",18))
    })).collect::<Vec<_>>();
    section.with((
        heading(name, link.0, link.1),
        div("reading-list").with(entries),
    ))
}
fn about(data: &Activity, chapters: &[Chapter]) -> Node {
    let chapters = chapters
        .iter()
        .map(|ch| {
            let mut body = String::new();
            pulldown_cmark::html::push_html(&mut body, pulldown_cmark::Parser::new(&ch.body));
            let body = body
                .replace(
                    "<a href=\"https://",
                    "<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"https://",
                )
                .replace(
                    "<a href=\"/blog/2022/schulsystem/\"",
                    "<a lang=\"de\" href=\"/blog/2022/schulsystem/\"",
                );
            el("section", "").id(&ch.id).with((
                div("chapter-year").text(&ch.period),
                div("").rich(html! {h2{(&ch.title)}(PreEscaped(body))}),
            ))
        })
        .collect::<Vec<_>>();
    el("article", "wrap about-page").with((
        div("about-top").with((intro("About me", ABOUT).child(socials()), photo())),
        div("bio").with((summary(data, false), chapters)),
    ))
}

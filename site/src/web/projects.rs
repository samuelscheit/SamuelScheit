use super::{element::*, layout::*};
use crate::{activity::digits, catalog::*, screen::WORK, visual::*};
use maud::{PreEscaped, html};
use nativeview::view::Node;

pub fn artwork(slug: &str, priority: bool) -> Node {
    div(format!("artwork art-{slug}"))
        .attr("aria-hidden", "true")
        .with((
            div("art-pattern"),
            el("img", "")
                .attr("src", format!("/media/art/{slug}.webp"))
                .attr("width", 1080)
                .attr("height", 1080)
                .attr("alt", "")
                .attr("decoding", "async")
                .when(priority, "fetchpriority", "high")
                .when(!priority, "loading", "lazy"),
        ))
}
fn mark(p: &Project) -> Element {
    if let Some(id) = &p.icon {
        return el("img", "brand-icon")
            .attr("src", crate::brand(id))
            .attr("alt", "")
            .attr("width", 24)
            .attr("height", 24);
    }
    el("span","brand-fallback").attr("data-tone",p.order%7).attr("aria-hidden",true).rich(html!{
        svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"{
            (PreEscaped(shape(p.glyph.as_deref().unwrap())))
        }
    })
}
fn searchable(e: Element, p: &Project) -> Element {
    e.attr("data-project", &p.key)
        .attr("data-kind", p.kind.label())
        .attr("data-year", p.year)
        .attr("data-story", p.article().is_some())
        .attr("data-search", &p.search)
}
fn tile(p: &Project, i: usize, collection: bool) -> Node {
    let s = p.story();
    let a = anchor(&p.route, format!("project-tile cover cover-{}", s.slug));
    let a = if collection { searchable(a, p) } else { a };
    a.with((
        artwork(&s.slug, i < 2),
        div("cover-text").with((el("h3", "").text(&p.name), el("p", "").text(&s.summary))),
        el("span", "open-arrow").rich(icon("external", 21)),
        el("span", "cover-link").rich(html! {"Read story "(icon("arrow",15))}),
    ))
}
pub fn selected(c: &Catalog) -> Node {
    let tiles = c
        .featured()
        .enumerate()
        .map(|(i, p)| tile(p, i, false))
        .collect::<Vec<_>>();
    el("section", "work-section wrap").id("work").with((
        heading("Selected projects", "/projects/", "All projects"),
        div("feature-grid").with(tiles),
    ))
}
fn card(p: &Project) -> Node {
    let internal = p.route.starts_with('/');
    let banner = if let Some(slug) = &p.cover {
        Some(div(format!("social-preview cover-{slug}")).with(artwork(slug, false)))
    } else {
        p.banner.as_ref().map(|b| {
            div("social-preview").with(
                el("img", "")
                    .attr("src", format!("/media/social/{b}.webp"))
                    .attr("loading", "lazy")
                    .attr("decoding", "async")
                    .attr("alt", ""),
            )
        })
    };
    let classes = format!(
        "project-tile archive-item {} {}",
        if banner.is_some() {
            "has-image"
        } else {
            "no-image"
        },
        if p.story.is_some() { "has-story" } else { "" }
    );
    let details = html! {
        span{(p.year)}
        @if let Some(n)=p.stars.filter(|&s|s>0){span.star-count aria-label=(format!("{n} stars on GitHub")){(icon("star",13))" "(digits(n))}}
        @if !p.tech.is_empty(){span{(&p.tech)}}
        @if p.archived{span{"Archived"}}
        @if internal{span.story-link{(if p.route.starts_with("/about/"){"Read more "}else{"Read story "})(icon("arrow",14))}}@else if p.kind==Kind::Clients{span{"Client work"}}
    };
    searchable(anchor(&p.route, classes.trim()), p).with((
        banner,
        div("archive-info").with((
            div("archive-name").with((
                mark(p),
                el("h3", "").rich(html! {(&p.name)}),
                el("span", "archive-arrow")
                    .rich(icon(if internal { "arrow" } else { "external" }, 18)),
            )),
            el("p", "").text(p.headline()),
            div("item-info").rich(details),
        )),
    ))
}
fn contribution(p: &Project) -> Node {
    let credits = p
        .credits
        .iter()
        .map(|c| {
            let text = format!(
                "{} {}{}",
                digits(c.count),
                c.label,
                if c.count == 1 { "" } else { "s" }
            );
            anchor(&c.href, "")
                .attr(
                    "aria-label",
                    format!("{} · {text} by Samuel Scheit", p.name),
                )
                .rich(html! {(icon(c.icon,16))(text)})
        })
        .collect::<Vec<_>>();
    searchable(el("li", "contribution"), p)
        .attr("data-commits", p.commits.unwrap())
        .attr("data-prs", p.prs.unwrap())
        .with((
            mark(p),
            div("repo-info").with((
                el("h3", "")
                    .with(anchor(&p.route, "").rich(html! {(&p.name)" "(icon("external",15))})),
                el("p", "").text(p.headline()),
            )),
            div("history-links").with(credits),
            el("span", "repo-year").text(p.year.to_string()),
        ))
}
fn contributions(c: &Catalog) -> Node {
    let rows = c.group(Kind::Contributions);
    el("section", "catalog-group contributions")
        .attr("data-group", "")
        .attr("aria-labelledby", "contributions")
        .with((
            div("contribution-bar").with((
                el("h2", "")
                    .id("contributions")
                    .rich(html! {"Contributions " span.group-count{(rows.len())}}),
                el("label", "contribution-order").rich(html! {
                    span.sr{"Sort contributions"}select id="sort-contributions"{
                        @for (key,label) in SORTS{option value=(key){(label)}}
                    }(icon("down",16))
                }),
            )),
            el("ul", "contribution-list")
                .attr("role", "list")
                .with(rows.into_iter().map(contribution).collect::<Vec<_>>()),
        ))
}
fn controls() -> Node {
    let filters = FILTERS.map(|(key, label)| {
        el("button", "")
            .attr("data-filter", key)
            .attr("aria-pressed", key == "All")
            .text(label)
    });
    div("catalog-tools").with((
        div("filters").attr("role","group").attr("aria-label","Filter projects").with(Vec::from(filters)),
        div("search-tools").with((
            el("label","catalog-search").rich(html!{(icon("search",18))input type="search" aria-label="Search projects" placeholder="Search projects" autocomplete="off" spellcheck="false";kbd{"/"}}),
            el("button","view-switch icon-button").attr("data-view","list").attr("aria-label","Switch to list").attr("title","Switch to list").rich(html!{(icon("list",20))(icon("grid",20))})
        ))
    ))
}
pub fn archive(c: &Catalog) -> Node {
    let work = c
        .group(Kind::Projects)
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if p.featured() {
                tile(p, i, true)
            } else {
                card(p)
            }
        })
        .collect::<Vec<_>>();
    let clients = c
        .group(Kind::Clients)
        .into_iter()
        .map(card)
        .collect::<Vec<_>>();
    el("section","wrap collection").with((
        intro("Projects",WORK),controls(),
        el("p","sr").id("result-count").attr("role","status").text(format!("{} projects",c.projects.len())),
        div("").id("catalog").with((
            el("section","").attr("data-group","").attr("aria-label","Projects and articles").with((
                el("h2","sr").text("Projects and articles"),div("all-projects").id("own-projects").with(work),
                div("more").attr("hidden","").rich(html!{button.pill type="button" id="more" aria-controls="own-projects"{"Show more projects "(icon("down",17))}span{}})
            )),
            el("section","catalog-group client-work").attr("data-group","").attr("aria-labelledby","client-work").with((
                el("h2","").id("client-work").text("Client work"),div("all-projects").with(clients)
            )),contributions(c)
        )),
        el("section","no-results").attr("hidden","").rich(html!{h2{"No matches"}p{"Try a project name, year, or language."}button.pill data-reset=""{"Clear search and filters"}})
    ))
}

use super::element::*;
use crate::{AUTHOR, MAIL, SOCIAL, screen::*, visual::*};
use maud::{Markup, html};
use nativeview::view::{AnyView, Node, View};

pub fn heading(title: &str, href: &str, label: &str) -> Node {
    div("section-top").with((
        el("h2", "").text(title),
        anchor(href, "text-link").rich(html! {(label)" "(icon("arrow",17))}),
    ))
}
pub fn title(s: &str) -> Element {
    el("h1", "").rich(html! {(s)span.dot{"."}})
}
pub fn intro(name: &str, desc: &str) -> Node {
    el("header", "page-intro").with((title(name), el("p", "").text(desc)))
}
pub fn socials() -> Node {
    div("socials").with(
        SOCIAL
            .map(|(id, label, url)| {
                anchor(url, "").attr("aria-label", label).rich(html! {
                    (icon(id,if id=="x"{17}else{19})) span{(if id=="x"{"Twitter"}else{label})}
                })
            })
            .into_iter()
            .collect::<Vec<_>>(),
    )
}
pub fn photo() -> Element {
    div("portrait").rich(html!{
        div.underlay{}div.print{img src="/media/photo/samuel-scheit.webp" width="900" height="900" alt=(AUTHOR) fetchpriority="high";}
        (maud::PreEscaped(RAYS))
    })
}
pub fn copy_button(value: &str, what: &str) -> Markup {
    html! {button.icon-button type="button" data-copy=(value) aria-label=(format!("Copy {what}")) title=(format!("Copy {what}")){(icon("copy",16))(icon("check",16))}}
}
fn masthead(active: &str) -> Node {
    let links = NAV
        .map(|(title, url)| {
            anchor(url, "")
                .when(active == title, "aria-current", "page")
                .text(title)
        })
        .into_iter()
        .collect::<Vec<_>>();
    el("header", "masthead wrap").with((
        anchor("/", "brand")
            .attr("aria-label", "Samuel Scheit, home")
            .rich(monogram()),
        el("nav", "")
            .id("navigation")
            .attr("aria-label", "Main")
            .with(links),
        div("head-actions").with((
            el("button", "icon-button theme-toggle")
                .attr("type", "button")
                .attr("aria-label", "Switch to dark mode")
                .attr("title", "Toggle theme")
                .rich(html! {(icon("sun",20))(icon("moon",20))}),
            anchor(&format!("mailto:{MAIL}"), "head-email")
                .rich(html! {"Get in touch "(icon("external",16))}),
            el("button", "icon-button mobile-nav")
                .attr("aria-controls", "navigation")
                .attr("aria-label", "Menu")
                .attr("aria-expanded", "false")
                .rich(html! {(icon("menu",22))(icon("close",22))}),
        )),
    ))
}
fn footer(year: i32) -> Node {
    let socials = SOCIAL
        .map(|(id, label, url)| anchor(url, "").attr("aria-label", label).rich(icon(id, 18)))
        .into_iter()
        .collect::<Vec<_>>();
    el("footer","wrap footer").id("contact").with((
        div("sign-off").with((el("h2","").text(SIGN_OFF),el("p","").text(CONTACT),div("copy-line").rich(html!{
            a.text-link href=(format!("mailto:{MAIL}")){(MAIL)" "(icon("external",17))}(copy_button(MAIL,"email address"))
        }))),
        div("colophon").with((el("span","").text(format!("© {year} {AUTHOR}")),div("").with((socials,
            anchor("/feed.xml","").attr("aria-label","RSS feed").rich(icon("rss",18)),
            anchor("#top","").attr("aria-label","Back to top").rich(icon("up",19))
        ))))
    ))
}
pub fn frame(page: &Page<'_>, sections: Vec<AnyView>, year: i32) -> impl View + 'static + use<> {
    let content = if page.route == Route::Writing {
        AnyView::new(el("section", "wrap writing-page").with((intro("Writing", WRITING), sections)))
    } else {
        AnyView::new(sections)
    };
    (
        anchor("#main", "skip").id("top").text("Skip to content"),
        masthead(page.nav),
        el("main", "").id("main").with(content),
        footer(year),
        el("span", "sr").attr("role", "status").id("status"),
    )
}

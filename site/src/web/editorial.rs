use super::{element::*, experiments, layout::copy_button, projects::artwork};
use crate::{
    activity::{Activity, digits, html::project_stats},
    article::*,
    catalog::{Post, Project},
    screen::STATS,
    source,
    visual::*,
};
use maud::{Markup, PreEscaped, html};
use nativeview::view::Node;
use std::sync::LazyLock;
use syntect::{
    html::{ClassStyle, ClassedHTMLGenerator},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};

fn code(language: &str, source: &str) -> Markup {
    static SYNTAX: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
    let ext = match language {
        "tsx" => "js",
        "objc" => "m",
        "bash" => "sh",
        other => other,
    };
    let syntax = SYNTAX
        .find_syntax_by_token(ext)
        .unwrap_or_else(|| SYNTAX.find_syntax_plain_text());
    let mut generator = ClassedHTMLGenerator::new_with_class_style(
        syntax,
        &SYNTAX,
        ClassStyle::SpacedPrefixed { prefix: "syntax-" },
    );
    let mut ok = true;
    for line in LinesWithEndings::from(source) {
        if generator
            .parse_html_for_line_which_includes_newline(line)
            .is_err()
        {
            ok = false;
            break;
        }
    }
    let highlighted = if ok {
        PreEscaped(generator.finalize())
    } else {
        html! {(source)}
    };
    html! {pre{div.code-toolbar{span{(language)}(copy_button("","code"))}code tabindex="0"{(highlighted)}}}
}
fn stamp(h: &Heading) -> Markup {
    html! {@if let Some(date)=&h.stamp{span.entry-date{(date)}}(&h.label)}
}
fn body(article: Article<'_>) -> Markup {
    let mut out = String::new();
    for block in article.blocks {
        match block {
            Block::Video(clip)=>out.push_str(&html!{
                video class=(format!("film {}",clip.key)) controls muted playsinline loop preload="metadata" aria-label=(clip.label){
                    source src=(clip.path) type="video/mp4";
                }
            }.into_string()),
            Block::Markup(fragment) => out.push_str(fragment),
            Block::Prose(md) => {
                let mut fragment = String::new();
                pulldown_cmark::html::push_html(&mut fragment, markdown(md));
                out.push_str(&fragment.replace("<table>","<div class=\"table-wrap\" tabindex=\"0\" role=\"region\" aria-label=\"Performance comparison\"><table>").replace("</table>","</table></div>"));
            }
            Block::Heading(h) => out.push_str(&format!(
                "<h{n} id=\"{id}\">{title}</h{n}>\n",
                n = h.level,
                id = h.id,
                title = stamp(&h).into_string()
            )),
            Block::Code { language, source } => {
                out.push_str(&code(&language, &source).into_string())
            }
            Block::Demo(name) => out.push_str(&experiments::demo(&name).into_string()),
        }
    }
    PreEscaped(out)
}
fn toc(headings: &[Heading], de: bool) -> Option<Node> {
    if headings.len() < 2 {
        return None;
    }
    let log = headings.iter().any(|h| h.stamp.is_some());
    let links = headings
        .iter()
        .map(|h| anchor(&format!("#{}", h.id), "").rich(stamp(h)))
        .collect::<Vec<_>>();
    Some(
        el(
            "aside",
            if log {
                "article-toc dated-toc"
            } else {
                "article-toc"
            },
        )
        .with(
            el("nav", "")
                .attr(
                    "aria-label",
                    if de {
                        "Inhaltsverzeichnis"
                    } else {
                        "Article contents"
                    },
                )
                .with((
                    el("strong", "").text(if de {
                        "In diesem Beitrag"
                    } else if log {
                        "Experiment log · 2026"
                    } else {
                        "On this page"
                    }),
                    links,
                    anchor("#top", "to-top")
                        .rich(html! {(icon("up",15))" "(if de{"Nach oben"}else{"Back to top"})}),
                )),
        ),
    )
}
fn activity(data: &Activity, slug: &str) -> Option<Element> {
    project_stats(data, slug, STATS).map(|markup| {
        div("")
            .attr("data-activity", slug)
            .attr("data-version", &data.collected)
            .rich(markup)
    })
}
fn reader(a: Article<'_>, lang: &str, href: &str, label: &str, title: &str) -> Node {
    let contents = toc(&a.headings, lang == "de");
    let next = html! {a.next-read href=(href){span{(label)}strong{(title)}(icon("arrow",26))}};
    div("story-content")
        .when(!lang.is_empty(), "lang", lang)
        .with((contents, div("prose").rich(html! {(body(a))(next)})))
}
fn crumb(label: &str, path: &str) -> Element {
    anchor(path, "crumb").rich(html! {(icon("back",16))" "(label)})
}
pub fn project(data: &Activity, p: &Project, next: &Project) -> Node {
    let s = p.story();
    let article = parse(source(&s.slug));
    let poster = if let Some(slug) = p.cover_art() {
        Some(div(format!("article-poster cover-{slug}")).with(artwork(slug, true)))
    } else {
        p.poster().map(|src| {
            div("article-poster image-poster").with(
                el("img", "")
                    .attr("src", src)
                    .attr("alt", format!("{} banner", p.name))
                    .attr("width", 960)
                    .attr("height", 480)
                    .attr("fetchpriority", "high"),
            )
        })
    };
    let links = s
        .links
        .iter()
        .map(|(name, href)| {
            let text = match p.stars {
                Some(n) if name == "Source code" && n > 0 => {
                    format!("{name} · {} stars", digits(n))
                }
                _ => name.clone(),
            };
            anchor(href, "").rich(html! {(text)" "(icon("external",16))})
        })
        .collect::<Vec<_>>();
    let top = el(
        "header",
        if poster.is_some() {
            "story-top"
        } else {
            "story-top no-poster"
        },
    )
    .with((
        div("").with((
            div("article-project").rich(
                html! {@if let Some(id)=&p.icon{(badge(id))}@else{(icon("book",20))}(&p.name)},
            ),
            el("h1", "").text(&s.title),
            el("p", "deck").text(&s.intro),
            (!links.is_empty()).then(|| div("read-links").with(links)),
        )),
        poster,
    ));
    let minutes = format!("{} min", article.minutes);
    let facts = [
        ("Role", &s.role),
        ("Field", &s.category),
        ("Period", &s.year),
        ("Reading time", &minutes),
    ];
    el("article", format!("wrap story story-{}", s.slug)).with((
        crumb("Projects", "/projects/"),
        top,
        el("dl", "facts").rich(html! {@for (k,v) in facts{div{dt{(k)}dd{(v)}}}}),
        activity(data, &s.slug),
        reader(
            article,
            "",
            &next.route,
            &format!("Next project · {}", next.name),
            &next.story().title,
        ),
    ))
}
pub fn post(data: &Activity, p: &Post, next: &Post) -> Node {
    let article = parse(source(&p.slug));
    let lang = p.lang.as_deref().unwrap_or("en");
    let de = lang == "de";
    let header=el("header","post-header").attr("lang",lang).with((
        el("h1","").text(&p.title),el("p","deck").text(&p.description),div("byline").rich(html!{
            img src="/media/photo/samuel-small.webp" alt="" width="34" height="34";
            a href="/about/"{(crate::AUTHOR)}span{(&p.date)}span{(article.minutes)(if de{" Min."}else{" min read"})}
        })
    ));
    el("article", "wrap story essay").with((
        crumb("Writing", "/writing/"),
        header,
        activity(data, &p.slug),
        reader(
            article,
            lang,
            &next.path,
            if de { "Weiterlesen" } else { "Next article" },
            &next.title,
        ),
    ))
}

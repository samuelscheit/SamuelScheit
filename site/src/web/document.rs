use super::{Web, render_view};
use crate::{AUTHOR, DOMAIN, screen::*};
use maud::{PreEscaped, html};
use nativeview::web::{SsrDocumentOptions, WebBackend};
pub struct Assets {
    pub css: String,
    pub client: String,
    pub activity: String,
    pub icon: String,
    pub portable: bool,
}
impl Assets {
    pub fn render(&self, app: &Portfolio, route: Route, year: i32) -> String {
        let page = app.catalog.page(route);
        let mut output = render_view(app.view(route, &Web { year }));
        // This document supplies its own CSS reset. A reading surface uses normal block flow.
        output.base_css = "";
        let title = if page.title == AUTHOR {
            AUTHOR.to_owned()
        } else {
            format!("{} · {AUTHOR}", page.title)
        };
        let canonical = format!("{DOMAIN}{}", page.path);
        let image = format!("{DOMAIN}{}", page.image);
        let extra = html! {
            link rel="icon" href=(&self.icon) type="image/svg+xml";
            link rel="alternate" type="application/rss+xml" href="/feed.xml" title="Writing by Samuel Scheit";
            meta property="og:type" content=(if page.article(){"article"}else{"website"});
            meta property="og:site_name" content=(AUTHOR);
            meta property="og:url" content=(&canonical);
            meta property="og:title" content=(&title);
            meta property="og:description" content=(page.description);
            meta property="og:image:alt" content=(&title);
            meta name="twitter:card" content="summary_large_image";
            meta name="twitter:image" content=(&image);
            @if !self.portable{link rel="preload" href="/fonts/geist.woff2" as="font" type="font/woff2" crossorigin;}
            meta name="activity-source" content=(&self.activity);
            // The one pre-paint operation must run before the browser reads the stylesheet.
            script{(PreEscaped("try{const theme=localStorage.getItem('scheit.theme');if(theme==='dark'||theme==='light')document.documentElement.dataset.theme=theme}catch{}"))}
            noscript{style{(PreEscaped(nativeview::web::minify_css(include_str!("../../styles/no-script.css"))))}}
        };
        let activity = output.html.contains("data-activity=");
        let scripts = html! {
            @if activity{link rel="preload" as="script" data-activity-source="" href=(&self.activity);}
            script src=(&self.client) defer{}
        };
        let options = SsrDocumentOptions {
            title,
            description: Some(page.description.to_owned()),
            canonical_url: Some(canonical),
            og_image: Some(image),
            lang: Some(page.lang.into()),
            head_extra: Some(extra.into_string()),
            body_scripts: Some(scripts.into_string()),
            enable_event_replay: !self.portable,
            ..Default::default()
        }
        .with_stylesheet_link(self.css.clone());
        let doc = WebBackend::format_ssr_document(&output, &options);
        if self.portable {
            localize(&doc, page.path)
        } else {
            doc
        }
    }
}
pub fn localize(html: &str, route: &str) -> String {
    let prefix = "../".repeat(route.matches('/').count().saturating_sub(1));
    crate::links::localized_links(html, &prefix)
}
pub fn feed(c: &crate::catalog::Catalog) -> String {
    let rss = html! {rss version="2.0"{channel{
        title{"Samuel Scheit"}link{(DOMAIN)"/"}description{"Projects and writing by Samuel Scheit"}
        @for route in c.routes(){
            @let p=c.page(route);
            @if p.article(){item{title{(p.title)}link{(DOMAIN)(p.path)}guid{(DOMAIN)(p.path)}description{(p.description)}}}
        }
    }}};
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{}",
        rss.into_string()
    )
}
pub fn sitemap(c: &crate::catalog::Catalog) -> String {
    let xml = html! {urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"{
        @for route in c.routes(){url{loc{(DOMAIN)(c.path(route))}}}
    }};
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{}",
        xml.into_string()
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_web_export() {
        let app = Portfolio::embedded().unwrap();
        let assets = Assets {
            css: "/site.css".into(),
            client: "/portfolio.js".into(),
            activity: "/activity-data.js".into(),
            icon: "/media/brand/personal.svg".into(),
            portable: false,
        };
        for r in app.catalog.routes().chain([Route::Missing]) {
            let html = assets.render(&app, r, 2026);
            assert_eq!(html.matches("<h1").count(), 1, "{r:?}");
            assert!(
                html.contains("data-nv-ssr-hash") && html.contains("class=\"nv masthead wrap\"")
            );
            assert!(html.contains("href=\"/site.css\""));
            assert_eq!(html.contains("data-history="), r == Route::Activity);
            assert!(!html.contains("<!-- demo:"));
            assert_eq!(
                html.matches("<article ").count(),
                usize::from(matches!(
                    r,
                    Route::About | Route::Activity | Route::Post(_) | Route::Story(_)
                ))
            );
        }
        assert_eq!(feed(&app.catalog).matches("<item>").count(), 14);
        assert_eq!(sitemap(&app.catalog).matches("<url>").count(), 19);
    }
    #[test]
    fn portable_paths() {
        let f = localize(
            "<a href=\"/#top\"><img src=\"/media/img.webp\"><a href=\"/about/stats/?view=monthly#github-history\">",
            "/projects/nativeview/",
        );
        assert_eq!(
            f,
            "<a href=\"../../index.html#top\"><img src=\"../../media/img.webp\"><a href=\"../../about/stats/index.html?view=monthly#github-history\">"
        );
    }
}

//! Server-rendered NativeView pages. Site CSS owns the typographic reset.
mod document;
pub use document::{Assets, feed, localize, sitemap};
pub use nativeview::web::minify_css;
mod editorial;
mod experiments;
mod pages;
mod projects;
pub use pages::Web;
mod element;
mod layout;
use nativeview::{
    modules::web_html_web::register_web_html_systems,
    view::{ReactiveSurface, View},
    web::{SsrOutput, WebBackend},
};
use nativeview_web_element_web::WebElementWebSystem;
pub fn render_view(view: impl View + 'static) -> SsrOutput {
    let mut backend = WebBackend::new();
    backend.table_registry_mut().register(WebElementWebSystem);
    register_web_html_systems(backend.table_registry_mut());
    let store = ReactiveSurface::render_to_store(move || view);
    backend.render_ssr(&store)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn css_classes_and_semantics() {
        let result = render_view(
            element::el("section", "wrap intro")
                .id("sample")
                .with(element::anchor("/projects/", "text-link").text("A & B")),
        );
        assert!(
            result.html.contains("class=\"nv wrap intro\""),
            "{}",
            result.html
        );
        assert!(
            result.html.contains("href=\"/projects/\"") && result.html.contains("A &amp; B</a>"),
            "{}",
            result.html
        );
        assert!(result.html.contains("data-nv-ssr-hash"));
    }
}

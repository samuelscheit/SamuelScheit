//! Unified NativeView Web SSR emitter: renders the shared `crate::native` view tree
//! to standalone HTML5 documents with deduplicated CSS, zero-flash dark-mode overrides,
//! RSS feed, and sitemap.
use crate::{
    APPLE_APP_STORE_ID, APPLE_BUNDLE_ID, APPLE_CLIP_BUNDLE_ID, APPLE_TEAM_ID, AUTHOR, DOMAIN,
    catalog::Catalog,
    native::{register_web_systems, ssr_store},
    screen::{Portfolio, Route},
};

/// Emits `.well-known/apple-app-site-association` for Universal Links and the iOS App Clip.
pub fn apple_app_site_association() -> String {
    let app_id = format!("{APPLE_TEAM_ID}.{APPLE_BUNDLE_ID}");
    let clip_id = format!("{APPLE_TEAM_ID}.{APPLE_CLIP_BUNDLE_ID}");
    let doc = serde_json::json!({
        "applinks": {
            "details": [{
                "appIDs": [app_id],
                "components": [{ "/": "/*" }]
            }]
        },
        "appclips": {
            "apps": [clip_id]
        }
    });
    let mut out = serde_json::to_string_pretty(&doc).expect("valid AASA JSON");
    out.push('\n');
    out
}

pub fn smart_app_banner_content(app_store_id: &str) -> String {
    format!(
        "app-id={app_store_id}, app-clip-bundle-id={APPLE_CLIP_BUNDLE_ID}, app-clip-display=card"
    )
}
use maud::{PreEscaped, html};
pub use nativeview::web::minify_css;
use nativeview::web::{
    CssClassNaming, SsrDocumentOptions, WebBackend,
    ssr_variants::{ssr_style_overrides_with_naming, write_scoped_overrides},
};

/// Minimal document chrome (fonts + full-viewport root container) — all component styles
/// come directly from NativeView's `TypedStyle` SSR output.
pub const CHROME_CSS: &str = r#"
@font-face {
  font-family: "Geist";
  src: url("/fonts/geist.woff2") format("woff2");
  font-weight: 100 900;
  font-display: block;
}
@font-face {
  font-family: "Geist Fallback";
  src: local("Inter"), local("SF Pro Text"), local("Helvetica Neue"), local("Arial");
  size-adjust: 100.5%;
  ascent-override: 95%;
  descent-override: 24%;
  line-gap-override: 0%;
}
@font-face {
  font-family: "Geist Mono";
  src: url("/fonts/mono.woff2") format("woff2");
  font-weight: 100 900;
  font-display: optional;
}
*, *::before, *::after {
  box-sizing: border-box;
}
html {
  color-scheme: light;
  background-color: #fdfdfc;
  scroll-padding-top: 34px;
}
html[data-nv-appearance="dark"],
html[data-theme="dark"] {
  color-scheme: dark;
  background-color: #141416;
}
html, body {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  background-color: #fdfdfc;
  font-family: "Geist", "Geist Fallback", -apple-system, BlinkMacSystemFont, sans-serif;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}
html[data-nv-appearance="dark"] body,
html[data-theme="dark"] body {
  background-color: #141416;
}
#app, #app > [data-nv-id="1"] {
  width: 100%;
  height: 100%;
}
a {
  color: inherit;
  text-decoration: none;
}
a, button, input, summary {
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
:focus-visible {
  outline: 3px solid #253cf0;
  outline-offset: 5px;
  border-radius: 4px;
}
html[data-nv-appearance="dark"] :focus-visible,
html[data-theme="dark"] :focus-visible {
  outline-color: #6284ff;
}
::selection {
  background: #ffdf80;
  color: #18181b;
}
code, pre {
  font-family: "Geist Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
}
"#;

const NOSCRIPT_CSS: &str = r#"
[data-testid="theme"],
[data-testid="mobile-menu"],
[data-testid="copy-email"] {
  display: none !important;
}
"#;

const THEME_BOOT_SCRIPT: &str = "try{var d=document.documentElement,m=localStorage.getItem('scheit.theme');\
if(m!=='dark'&&m!=='light')m=matchMedia('(prefers-color-scheme:dark)').matches?'dark':'light';\
d.setAttribute('data-theme',m);d.setAttribute('data-nv-appearance',m);}catch(e){}";

pub struct Assets {
    pub css: String,
    pub client: String,
    pub wasm: Option<String>,
    pub manifest: Option<nativeview_web_delivery::manifest::AssetManifest>,
    pub icon: String,
    pub portable: bool,
}

impl Assets {
    fn boot_plan(&self) -> nativeview_web_delivery::boot_plan::WebBootPlan {
        use nativeview_web_delivery::{
            boot_plan::{AdaptiveBootPolicy, SpeculationPolicy, WebBootPlan},
            manifest::{ASSET_MANIFEST_SCHEMA_VERSION, AssetManifest, AssetRecord},
        };
        if self.portable {
            return WebBootPlan::new("./")
                .with_speculation(SpeculationPolicy::Disabled)
                .with_adaptive_boot(AdaptiveBootPolicy::Disabled);
        }
        let manifest = self.manifest.clone().unwrap_or_else(|| {
            let record = |path: &str| AssetRecord {
                path: path.trim_start_matches('/').to_owned(),
                hash: String::new(),
                raw_bytes: 0,
                gz_bytes: None,
                br_bytes: None,
                integrity: None,
            };
            AssetManifest {
                schema_version: ASSET_MANIFEST_SCHEMA_VERSION,
                entry: record(&self.client),
                chunks: Vec::new(),
                js_fallback: None,
                wasm: self.wasm.as_deref().map(record),
                wasm_chunks: Default::default(),
                assets: Default::default(),
                dictionaries: Vec::new(),
                fonts: Vec::new(),
            }
        });
        WebBootPlan::from_manifest(&manifest, "/").with_adaptive_boot(AdaptiveBootPolicy::Enabled)
    }

    pub fn render(&self, app: &Portfolio, route: Route) -> String {
        let page = app.catalog.page(route);
        let mut backend = WebBackend::new().with_css_class_naming(CssClassNaming::Compact);
        register_web_systems(backend.table_registry_mut());

        let light_store = ssr_store(route, false);
        let output = backend.render_ssr(&light_store);

        // Diff the dark appearance into scoped CSS overrides so dark-mode visitors never flash.
        let mut dark_css = String::new();
        let dark_store = ssr_store(route, true);
        if let Ok(overrides) = ssr_style_overrides_with_naming(
            &light_store,
            &dark_store,
            backend.table_registry(),
            backend.css_class_naming(),
        ) {
            write_scoped_overrides(
                &overrides,
                "html[data-nv-appearance=\"dark\"]",
                &mut dark_css,
            );
        }

        let title = if page.title == AUTHOR {
            AUTHOR.to_owned()
        } else {
            format!("{} · {AUTHOR}", page.title)
        };
        let canonical = format!("{DOMAIN}{}", page.path);
        let image = format!("{DOMAIN}{}", page.image);
        let head_top = html! {
            script { (PreEscaped(THEME_BOOT_SCRIPT)) }
            @if !self.portable {
                link rel="preload" href="/fonts/mono.woff2" as="font" type="font/woff2" crossorigin;
                @if matches!(route, Route::Home) || page.path == "/" {
                    link rel="preload" as="image" href="/media/photo/samuel-scheit.webp" fetchpriority="high";
                }
            }
        };
        let head_meta_and_chrome = html! {
            link rel="alternate" type="application/rss+xml" href="/feed.xml" title="Writing by Samuel Scheit";
            meta property="og:type" content=(if page.article(){"article"}else{"website"});
            meta property="og:site_name" content=(AUTHOR);
            meta property="og:url" content=(&canonical);
            meta property="og:title" content=(&title);
            meta property="og:description" content=(page.description);
            meta property="og:image:alt" content=(&title);
            meta name="twitter:card" content="summary_large_image";
            meta name="twitter:image" content=(&image);
            @if !self.portable {
                @if let Some(app_id) = APPLE_APP_STORE_ID.filter(|s| !s.trim().is_empty()) {
                    meta name="apple-itunes-app" content=(smart_app_banner_content(app_id.trim()));
                }
            }
            @if !self.css.is_empty() {
                style { (PreEscaped(&self.css)) }
            }
        };
        let boot_head = self.boot_plan().head_html();
        let head_tail = html! {
            @if !dark_css.is_empty() {
                style data-nv-appearance="" { (PreEscaped(minify_css(&dark_css))) }
            }
            @if !boot_head.is_empty() {
                (PreEscaped(&boot_head))
            }
            noscript { style { (PreEscaped(minify_css(NOSCRIPT_CSS))) } }
        };
        let scripts = if self.portable {
            html! {
                script type="module" src=(&self.client) {}
            }
        } else {
            let boot = format!(
                "import init,{{nv_start}}from'{}';init().then(()=>nv_start());",
                self.client
            );
            html! {
                script type="module" { (PreEscaped(boot)) }
            }
        };
        let options = SsrDocumentOptions {
            title,
            description: Some(page.description.to_owned()),
            canonical_url: Some(canonical),
            og_image: Some(image),
            lang: Some(page.lang.into()),
            head_extra: Some(head_tail.into_string()),
            body_scripts: Some(scripts.into_string()),
            enable_event_replay: !self.portable,
            ..Default::default()
        }
        .with_favicon(&self.icon);
        let mut doc = WebBackend::format_ssr_document(&output, &options);
        let base_style_pos = doc
            .find("<style data-nv-base")
            .expect("SSR document missing <style data-nv-base");
        doc.insert_str(base_style_pos, &head_meta_and_chrome.into_string());
        let viewport_start = doc
            .find("<meta name=\"viewport\"")
            .expect("SSR document missing viewport meta");
        let viewport_end = viewport_start
            + doc[viewport_start..]
                .find('>')
                .expect("SSR document missing viewport meta end")
            + 1;
        doc.insert_str(viewport_end, &head_top.into_string());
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

pub fn feed(c: &Catalog) -> String {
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

pub fn sitemap(c: &Catalog) -> String {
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
    fn complete_nve_web_export() {
        let app = Portfolio::embedded().unwrap();
        let assets = Assets {
            css: minify_css(CHROME_CSS),
            client: "/portfolio.js".into(),
            wasm: Some("/portfolio.wasm".into()),
            manifest: None,
            icon: "/media/brand/personal.svg".into(),
            portable: false,
        };
        for r in app.catalog.routes().chain([Route::Missing]) {
            let html = assets.render(&app, r);
            assert!(html.contains("data-nv-ssr-hash"), "{r:?}");
            assert!(html.contains("@view-transition{navigation:auto}"), "{r:?}");
            assert!(
                html.contains(
                    "<link rel=\"icon\" type=\"image/svg+xml\" href=\"/media/brand/personal.svg\">"
                ),
                "{r:?}"
            );
            assert!(
                html.contains("<link rel=\"modulepreload\" href=\"/portfolio.js\">"),
                "{r:?}"
            );
            assert!(
                html.contains(
                    "<link rel=\"preload\" href=\"/portfolio.wasm\" as=\"fetch\" crossorigin>"
                ),
                "{r:?}"
            );
            assert!(html.contains("<script type=\"speculationrules\">"), "{r:?}");
            assert!(html.contains("<script data-nv-device-tier>"), "{r:?}");
            assert!(!html.contains("href=\"/site.css\""), "{r:?}");
            assert!(html.contains("font-family:\"Geist\""), "{r:?}");
            assert!(html.contains("font-family:\"Geist Fallback\""), "{r:?}");
            assert!(html.contains("font-display:block"), "{r:?}");
            assert!(html.contains("font-display:optional"), "{r:?}");
            assert!(!html.contains("font-display:swap"), "{r:?}");
            assert!(html.contains("href=\"/fonts/mono.woff2\""), "{r:?}");
            let viewport_pos = html.find("<meta name=\"viewport\"").expect("viewport meta");
            let boot_pos = html.find(THEME_BOOT_SCRIPT).expect("theme boot script");
            let mono_preload_pos = html
                .find("href=\"/fonts/mono.woff2\"")
                .expect("mono preload");
            let title_pos = html.find("<title>").expect("title tag");
            let chrome_style_pos = html.find("<style>@font-face").expect("chrome style");
            let base_style_pos = html.find("<style data-nv-base").expect("base style");
            let ssr_style_pos = html.find("<style data-nv-ssr").expect("ssr style");
            let appearance_pos = html
                .find("<style data-nv-appearance")
                .expect("appearance style");
            assert!(
                viewport_pos < boot_pos
                    && boot_pos < mono_preload_pos
                    && mono_preload_pos < title_pos
                    && title_pos < chrome_style_pos
                    && chrome_style_pos < base_style_pos
                    && base_style_pos < ssr_style_pos
                    && ssr_style_pos < appearance_pos,
                "unexpected <head> tag order for {r:?}"
            );
            let portrait_preload = "<link rel=\"preload\" as=\"image\" href=\"/media/photo/samuel-scheit.webp\" fetchpriority=\"high\">";
            if matches!(r, Route::Home) {
                let p_pos = html.find(portrait_preload).expect("home portrait preload");
                assert!(mono_preload_pos < p_pos && p_pos < title_pos, "{r:?}");
            } else {
                assert!(!html.contains(portrait_preload), "{r:?}");
            }
            assert!(html.contains("color-scheme:dark"), "{r:?}");
            assert!(html.contains("#141416"), "{r:?}");
            assert!(html.contains("display:none"), "{r:?}");
            assert!(html.contains("display:block"), "{r:?}");
            assert!(html.contains("data-nv-replay"), "{r:?}");
            assert!(html.contains("Samuel Scheit"), "SSR body empty for {r:?}");
            assert!(!html.contains("<!-- demo:"), "{r:?}");
        }
        assert_eq!(feed(&app.catalog).matches("<item>").count(), 15);
        assert_eq!(sitemap(&app.catalog).matches("<url>").count(), 20);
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

//! Standalone, script-free SVG. All fonts, icons and image pixels are self-contained.
use crate::files::Site;
use portfolio::{screen::Portfolio, visual::icon};
use std::fmt::Display;

pub struct Profile<'a> {
    pub app: &'a Portfolio,
    pub site: &'a Site,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
    Auto,
}

fn palette(theme: Theme) -> String {
    let [ink, mid, muted, blue, line, paper] = if theme == Theme::Dark {
        [
            "#f7f6f5", "#cfced2", "#acabb3", "#91a5ff", "#343439", "#141416",
        ]
    } else {
        [
            "#1b1b1d", "#46464c", "#65656d", "#314ff5", "#e4e4e5", "#fdfdfc",
        ]
    };
    format!(
        ".ink{{fill:{ink};color:{ink}}}.mid{{fill:{mid};color:{mid}}}.muted{{fill:{muted};color:{muted}}}.blue{{fill:{blue};color:{blue}}}.rule,.curve-grid{{stroke:{line}}}.curve-line{{stroke:{blue}}}.paper{{fill:{paper};color:{paper}}}.end-point{{stroke:{paper};fill:{blue}}}.tile-line{{stroke:{line};fill:none}}a:focus .hit{{stroke:{blue};stroke-width:3}}a:hover .linked,a:focus .linked{{fill:{blue};color:{blue}}}"
    )
}
pub struct Image {
    pub width: f64,
    pub height: f64,
    pub title: String,
    pub description: String,
    pub body: String,
    pub style: String,
    pub paper: bool,
}
impl Image {
    pub fn new(
        size: (f64, f64),
        title: impl Into<String>,
        description: impl Into<String>,
        body: String,
    ) -> Self {
        Self {
            width: size.0,
            height: size.1,
            title: title.into(),
            description: description.into(),
            body,
            style: String::new(),
            paper: false,
        }
    }
    pub fn page(mut self) -> Self {
        self.paper = true;
        self
    }
    pub fn css(mut self, extra: impl Into<String>) -> Self {
        self.style = extra.into();
        self
    }
    pub fn encode(self, site: &Site, theme: Theme) -> anyhow::Result<String> {
        let (w, h) = (self.width, self.height);
        let adaptive = if theme == Theme::Auto {
            format!(
                "@media (prefers-color-scheme:dark){{{}}}",
                palette(Theme::Dark)
            )
        } else {
            String::new()
        };
        let attrs = if self.paper {
            r#"role="group" style="display:block;max-width:100%;height:auto;margin:0 auto""#
        } else {
            r#"role="img""#
        };
        let bg = if self.paper {
            r#"<rect class="paper" width="100%" height="100%"/>"#
        } else {
            ""
        };
        Ok(format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}" {attrs} aria-labelledby="name description" lang="en">
<title id="name">{}</title><desc id="description">{}</desc>
<metadata>{}</metadata>
<style>@font-face{{font-family:Geist;src:url("{}") format("woff2");font-weight:100 900;font-style:normal}}
text{{font-family:Geist,-apple-system,BlinkMacSystemFont,"Segoe UI",Arial,sans-serif}}
.hit{{fill:transparent;pointer-events:all}}a{{text-decoration:none;cursor:pointer}}
{}{adaptive}{}</style>{bg}{}</svg>
"#,
            esc(&self.title),
            esc(&self.description),
            esc(include_str!("../../../site/fonts/geist-license.txt")),
            site.resource("/fonts/geist.woff2")?,
            palette(theme),
            self.style,
            self.body
        ))
    }
}
pub fn esc(value: &str) -> String {
    maud::html! {(value)}.into_string()
}
pub fn group(x: impl Display, y: impl Display, contents: impl Display) -> String {
    format!(r#"<g transform="translate({x} {y})">{contents}</g>"#)
}
pub fn link(url: &str, label: &str, w: f64, h: f64, contents: String, radius: u16) -> String {
    if url.is_empty() {
        return contents;
    }
    let title = esc(label);
    format!(
        r#"<a href="{}" aria-label="{title}"><title>{title}</title>{contents}<rect class="hit" x="1.5" y="1.5" rx="{radius}" width="{}" height="{}"/></a>"#,
        esc(url),
        w - 3.,
        h - 3.
    )
}
pub fn glyph(id: &str, x: impl Display, y: impl Display, size: u16, color: &str) -> String {
    let attr = if color.starts_with('#') {
        "color"
    } else {
        "class"
    };
    format!(
        r#"<g transform="translate({x} {y})" {attr}="{color}">{}</g>"#,
        icon(id, size).into_string()
    )
}
pub fn rule(y: impl Display, w: impl Display) -> String {
    format!(r#"<path class="rule" d="M0 {y}h{w}"/>"#)
}
pub fn text(
    x: impl Display,
    y: impl Display,
    t: &str,
    size: impl Display,
    weight: usize,
    style: &str,
    spacing: f64,
) -> String {
    let (style, anchor) = if let Some(c) = style.strip_suffix("/end") {
        (c, "end")
    } else if let Some(c) = style.strip_suffix("/center") {
        (c, "middle")
    } else {
        (style, "start")
    };
    let attr = if style.starts_with('#') {
        "fill"
    } else {
        "class"
    };
    format!(
        r#"<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" letter-spacing="{spacing}em" {attr}="{style}" text-anchor="{anchor}">{}</text>"#,
        esc(t)
    )
}
impl Profile<'_> {
    pub fn picture(
        &self,
        url: &str,
        x: i32,
        y: i32,
        side: i32,
        extra: &str,
    ) -> anyhow::Result<String> {
        Ok(format!(
            r#"<image x="{x}" y="{y}" width="{side}" height="{side}" xlink:href="{}" {extra}/>"#,
            self.site.resource(url)?
        ))
    }
    pub fn portrait(&self, x: i32, y: i32, side: i32) -> anyhow::Result<String> {
        let z = side as f64 / 180.;
        let img = self.picture(
            "/media/photo/samuel-scheit.webp",
            6,
            6,
            168,
            r#"clip-path="url(#frame)""#,
        )?;
        Ok(format!(
            r##"<g transform="translate({x} {y}) scale({z})">
<defs>
<linearGradient id="warm" x2="1" y2="1"><stop stop-color="#ffbf3b"/><stop offset="1" stop-color="#ff5c2a"/></linearGradient>
<clipPath id="frame"><rect x="6" y="6" width="168" height="168" rx="14"/></clipPath>
<filter id="shade" x="-35%" y="-35%" width="180%" height="190%"><feDropShadow dx="0" dy="10" stdDeviation="9" flood-color="#141a36" flood-opacity=".17"/></filter>
</defs>
<rect x="-7" y="4" width="180" height="180" fill="url(#warm)" rx="18" transform="rotate(-7 90 90)"/>
<g transform="rotate(6 90 90)"><rect width="180" height="180" fill="white" rx="19" filter="url(#shade)"/>{img}</g>
<path stroke="currentColor" fill="none" stroke-width="4" stroke-linecap="round" class="blue" d="M174-10l4-16m8 22 13-15m-4 23 16-4"/></g>"##
        ))
    }
}

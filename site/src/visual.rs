//! Inline vector assets shared by HTML, dynamic charts and standalone profile images.
use maud::{Markup, PreEscaped, html};
use std::{collections::BTreeMap, sync::LazyLock};
static ICONS: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/icons.json")).unwrap());
static GLYPHS: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/glyphs.json")).unwrap());
pub fn shape(name: &str) -> &'static str {
    ICONS
        .get(name)
        .or_else(|| GLYPHS.get(name))
        .unwrap_or_else(|| panic!("missing vector {name}"))
}
pub fn icon(name: &str, size: u16) -> Markup {
    html! {svg aria-hidden="true" class=(format!("i i-{name}")) viewBox="0 0 24 24" width=(size) height=(size) fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"{(PreEscaped(shape(name)))}}
}
pub fn badge(id: &str) -> Markup {
    html! {img.brand-icon src=(crate::brand(id)) alt="" width="24" height="24";}
}
pub fn monogram() -> Markup {
    html! {svg.monogram aria-hidden="true" width="42" height="42" viewBox="0 0 48 48" fill="none" stroke="currentColor" stroke-width="7" {
        @for angle in [-12,33] {path d="M24 2v44M2 24h44" transform=(format!("rotate({angle} 24 24)")){}}
    }}
}

/// Background stops and foreground ink shared by native cards and profile SVGs.
pub fn cover_colors(id: &str) -> [u32; 3] {
    match id {
        "tenorm" => [0xffebdc, 0xffceb0, 0x572414],
        "myrodex" => [0x251141, 0x7926f2, 0xffffff],
        "nativeview" => [0xedf3ff, 0xb5ccff, 0x10265a],
        "respond" => [0xfff1bc, 0xffcc48, 0x31220c],
        "spacebar" => [0xeae8ff, 0xc4bfff, 0x2a214e],
        _ => panic!("missing cover palette for {id}"),
    }
}

/// The same three hand-drawn lines sit above the portrait on each host.
pub const RAYS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" class="rays" viewBox="0 0 52 50" fill="none" stroke="currentColor" stroke-width="4.3" stroke-linecap="round" aria-hidden="true"><path d="M7 22Q9 11 8 5m10 22Q26 14 31 11m-5 25q8-5 21-5"/></svg>"#;

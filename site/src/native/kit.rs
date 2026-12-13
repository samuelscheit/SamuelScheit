//! Native typography, targets and media used by the reader and the work catalog.
use super::*;
use nativeview::{
    modules::{
        image::{Image, ImageSrc},
        media_fit::ImageFit,
    },
    view::{LeafNode, table_fn},
};
use nativeview_svg::{Svg, SvgPicture};
#[cfg(all(feature = "native", feature = "embedded-media"))]
use std::sync::Arc;
pub type Color = ColorRgba;
pub const fn rgb(value: u32) -> Color {
    Color::rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub paper: Color,
    pub ink: Color,
    pub mid: Color,
    pub muted: Color,
    pub line: Color,
    pub surface: Color,
    pub blue: Color,
    pub orange: Color,
}
impl Palette {
    pub fn new(dark: bool) -> Self {
        let [paper, ink, mid, muted, line, surface, blue, orange] = if dark {
            [
                0x141416, 0xf7f6f5, 0xcfced2, 0xacabb3, 0x343439, 0x202023, 0x91a5ff, 0xff7959,
            ]
        } else {
            [
                0xfdfdfc, 0x1b1b1d, 0x46464c, 0x65656d, 0xe4e4e5, 0xf4f4f3, 0x314ff5, 0xff592f,
            ]
        }
        .map(rgb);
        Self {
            paper,
            ink,
            mid,
            muted,
            line,
            surface,
            blue,
            orange,
        }
    }
}
pub fn col(gap: f32) -> TypedStyle {
    TypedStyle::new()
        .flex_col()
        .gap(gap)
        .flex_shrink(0.)
        .min_width_px(0.)
}
pub fn row(gap: f32) -> TypedStyle {
    TypedStyle::new()
        .flex_row()
        .gap(gap)
        .align_items(FlexAlign::Center)
        .min_width_px(0.)
}
pub fn spread() -> TypedStyle {
    row(10.).justify_content(FlexJustify::SpaceBetween)
}
pub fn wrap(gap: f32) -> TypedStyle {
    row(gap).flex_wrap(FlexWrap::Wrap)
}
pub fn node(s: TypedStyle) -> Node {
    Node::new().style(s)
}
pub fn line(c: Color) -> Node {
    node(col(0.).height_px(1.).width_pct(100.).bg(c))
}
pub fn style(size: f32, weight: u16, color: Color) -> TypedStyle {
    TypedStyle::new()
        .font_size(size)
        .font_weight(weight)
        .text_color(color)
        .letter_spacing(-size * if size >= 24. { 0.043 } else { 0.013 })
        .overflow_wrap(OverflowWrap::Anywhere)
        .flex_shrink(1.)
        .min_width_px(0.)
}
pub fn text(value: impl Into<String>, size: f32, weight: u16, color: Color) -> TextView {
    Text(value.into()).style(style(size, weight, color))
}
pub fn title(value: &str, size: f32, color: Color) -> TextView {
    text(value, size, 660, color).aria(
        AriaProps::new()
            .role(AriaRole::Heading)
            .level(if size > 32. { 1u8 } else { 2u8 }),
    )
}
pub fn any(v: impl View + 'static) -> AnyView {
    AnyView::new(v)
}
pub fn tap(label: &str, style: TypedStyle, v: impl View + 'static, f: impl Fn() + 'static) -> Node {
    node(
        style
            .cursor(CursorKind::Pointer)
            .on_active_with(|p| p.opacity(0.7)),
    )
    .aria(
        AriaProps::new()
            .role(AriaRole::Button)
            .label(label.to_owned()),
    )
    .on_press(move |_| f())
    .child(v)
}
pub fn vector(picture: SvgPicture, style: TypedStyle, color: Option<Color>) -> LeafNode {
    LeafNode::new().style(style).with(table_fn(move |tx, id| {
        tx.edit::<Svg>(id)
            .picture(Some(&picture))
            .tint(color.map(Into::into));
    }))
}
pub fn icon(id: &str, size: f32, c: Color) -> LeafNode {
    let markup = crate::visual::icon(id, 24).into_string();
    let picture =
        SvgPicture::from_markup(&markup).unwrap_or_else(|e| panic!("invalid {id}: {e:?}"));
    vector(picture, col(0.).width_px(size).height_px(size), Some(c))
}
#[cfg(feature = "native")]
pub enum Asset {
    #[cfg(feature = "embedded-media")]
    Vector(SvgPicture),
    #[cfg(feature = "embedded-media")]
    Raster(&'static [u8]),
    #[cfg(not(feature = "embedded-media"))]
    Remote(&'static str),
}
#[cfg(feature = "native")]
pub fn asset(path: &str) -> Option<Asset> {
    Some(include!(concat!(env!("OUT_DIR"), "/images.rs")))
}
pub fn has_asset(path: &str) -> bool {
    #[cfg(feature = "native")]
    {
        asset(path).is_some()
    }
    #[cfg(not(feature = "native"))]
    {
        path.starts_with("/media/")
    }
}
pub fn image(path: &str, alt: &str, s: TypedStyle, fit: ImageFit) -> LeafNode {
    #[cfg(not(feature = "native"))]
    {
        let src = ImageSrc::Url(path.into());
        let alt = alt.to_owned();
        LeafNode::new().style(s).with(table_fn(move |tx, id| {
            tx.edit::<Image>(id).src(Some(&src)).alt(&alt).fit(fit);
        }))
    }
    #[cfg(feature = "native")]
    match asset(path).unwrap_or_else(|| panic!("missing image {path}")) {
        #[cfg(feature = "embedded-media")]
        Asset::Vector(pic) => vector(pic, s, None),
        #[cfg(feature = "embedded-media")]
        Asset::Raster(bytes) => {
            let alt = alt.to_owned();
            LeafNode::new().style(s).with(table_fn(move |tx, id| {
                let src = ImageSrc::EncodedBytes(Arc::from(bytes));
                tx.edit::<Image>(id).src(Some(&src)).alt(&alt).fit(fit);
            }))
        }
        #[cfg(not(feature = "embedded-media"))]
        Asset::Remote(rel) => {
            let src = ImageSrc::Url(format!("{}{rel}", crate::DOMAIN));
            let alt = alt.to_owned();
            LeafNode::new().style(s).with(table_fn(move |tx, id| {
                tx.edit::<Image>(id).src(Some(&src)).alt(&alt).fit(fit);
            }))
        }
    }
}
pub fn square(path: &str, size: f32, radius: f32) -> LeafNode {
    image(
        path,
        "",
        col(0.)
            .width_px(size)
            .height_px(size)
            .border_radius(radius)
            .overflow(Overflow::Hidden),
        ImageFit::Contain,
    )
}
impl Ui {
    pub fn panel(&self) -> TypedStyle {
        col(13.)
            .width_pct(100.)
            .padding(if self.compact() { 16. } else { 22. })
            .border(1., self.ink.line)
            .border_radius(18.)
            .bg(self.ink.paper)
    }
    pub fn body(&self, t: impl Into<String>) -> TextView {
        Text(t.into()).style(
            style(if self.compact() { 16. } else { 18. }, 425, self.ink.mid)
                .line_height_ratio(1.48),
        )
    }
    pub fn small(&self, t: impl Into<String>) -> TextView {
        text(t, 14., 480, self.ink.muted)
    }
    pub fn section_title(&self, t: &str) -> TextView {
        title(t, if self.compact() { 23. } else { 27. }, self.ink.ink)
    }
    pub fn page_title(&self, t: &str) -> TextView {
        title(t, if self.compact() { 35. } else { 44. }, self.ink.ink)
    }
    pub fn button(&self, label: &str, active: bool, action: impl Fn() + 'static) -> Node {
        let p = self.ink;
        let s = row(5.)
            .padding_xy(13., 10.)
            .min_height_px(38.)
            .border_radius(22.)
            .bg(if active { p.ink } else { p.surface });
        tap(
            label,
            s,
            text(label, 14., 550, if active { p.paper } else { p.ink }),
            action,
        )
    }
    pub fn go(
        &self,
        label: &str,
        path: &str,
        style: TypedStyle,
        children: impl View + 'static,
    ) -> Node {
        let target = path.to_owned();
        let state = self.state;
        let s = style
            .cursor(CursorKind::Pointer)
            .on_active_with(|p| p.opacity(0.7));
        let element = node(s)
            .aria(
                AriaProps::new()
                    .role(AriaRole::Link)
                    .label(label.to_owned()),
            )
            .child(children);
        if path.starts_with('/') && self.app.catalog.route(path) != Route::Missing {
            let route = self.app.catalog.route(path);
            element
                .with(nativeview::ui::link_href_modifier(target))
                .on_press(move |_| state.go(route))
        } else {
            let url = if target.starts_with('/') {
                format!("{}{target}", crate::DOMAIN)
            } else {
                target
            };
            element
                .with(nativeview::ui::link_href_modifier(url.clone()))
                .on_press(move |_| {
                    nativeview::ui::open_external_url(&url);
                })
        }
    }
    pub fn link(&self, label: &str, path: &str) -> Node {
        let c = self.ink.blue;
        self.go(
            label,
            path,
            row(6.).padding_y(6.).min_height_px(34.),
            (
                text(label, 15., 560, c),
                icon(
                    if path.starts_with('/') {
                        "arrow"
                    } else {
                        "external"
                    },
                    15.,
                    c,
                ),
            ),
        )
    }
    pub fn heading(&self, name: &str, link: (&str, &str)) -> Node {
        node(spread().width_pct(100.))
            .children((self.section_title(name), self.link(link.1, link.0)))
    }
}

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
#[cfg(all(feature = "native", not(feature = "web"), feature = "embedded-media"))]
use std::sync::Arc;
pub type Color = ColorRgba;
pub const fn rgb(value: u32) -> Color {
    Color::rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}
pub const fn rgba(value: u32, alpha: u8) -> Color {
    Color::rgba((value >> 16) as u8, (value >> 8) as u8, value as u8, alpha)
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub paper: Color,
    pub ink: Color,
    pub mid: Color,
    pub muted: Color,
    pub line: Color,
    pub surface: Color,
    pub card: Color,
    pub blue: Color,
    pub orange: Color,
}
impl Palette {
    pub fn new(dark: bool) -> Self {
        let [paper, ink, mid, muted, line, surface, card, blue, orange] = if dark {
            [
                0x141416, 0xf7f6f5, 0xcfced2, 0xa19fa7, 0x343439, 0x202023, 0x17171b, 0x91a5ff,
                0xff7959,
            ]
        } else {
            [
                0xfdfdfc, 0x1b1b1d, 0x46464c, 0x6b6b72, 0xe4e4e5, 0xf4f4f3, 0xffffff, 0x314ff5,
                0xff592f,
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
            card,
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
pub fn letter_spacing_for(size: f32) -> f32 {
    -size * if size >= 24. { 0.043 } else { 0.013 }
}
pub fn style(size: f32, weight: u16, color: Color) -> TypedStyle {
    TypedStyle::new()
        .font_size(size)
        .font_weight(weight)
        .text_color(color)
        .letter_spacing(letter_spacing_for(size))
        .overflow_wrap(OverflowWrap::Anywhere)
        .flex_shrink(1.)
        .min_width_px(0.)
}
pub fn responsive_style(desktop: f32, compact: f32, weight: u16, color: Color) -> TypedStyle {
    style(desktop, weight, color).at_with(MediaQuery::compact(), |m| {
        m.font_size(compact)
            .letter_spacing(letter_spacing_for(compact))
    })
}
pub fn text(value: impl Into<String>, size: f32, weight: u16, color: Color) -> TextView {
    Text(value.into()).style(style(size, weight, color))
}
pub fn responsive_text(
    value: impl Into<String>,
    desktop: f32,
    compact: f32,
    weight: u16,
    color: Color,
) -> TextView {
    Text(value.into()).style(responsive_style(desktop, compact, weight, color))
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
    icon_with(id, size, c, col(0.))
}
pub fn icon_with(id: &str, size: f32, c: Color, style: TypedStyle) -> LeafNode {
    let markup = crate::visual::icon(id, 24).into_string();
    let picture =
        SvgPicture::from_markup(&markup).unwrap_or_else(|e| panic!("invalid {id}: {e:?}"));
    vector(picture, style.width_px(size).height_px(size), Some(c))
}
#[cfg(all(feature = "native", not(feature = "web")))]
pub enum Asset {
    #[cfg(feature = "embedded-media")]
    Vector(SvgPicture),
    #[cfg(feature = "embedded-media")]
    Raster(&'static [u8]),
    #[cfg(not(feature = "embedded-media"))]
    Remote(&'static str),
}
#[cfg(all(feature = "native", not(feature = "web")))]
pub fn asset(path: &str) -> Option<Asset> {
    Some(include!(concat!(env!("OUT_DIR"), "/images.rs")))
}
pub fn has_asset(path: &str) -> bool {
    #[cfg(all(feature = "native", not(feature = "web")))]
    {
        asset(path).is_some()
    }
    #[cfg(not(all(feature = "native", not(feature = "web"))))]
    {
        path.starts_with("/media/")
    }
}
pub fn image(path: &str, alt: &str, s: TypedStyle, fit: ImageFit) -> LeafNode {
    #[cfg(not(all(feature = "native", not(feature = "web"))))]
    {
        let src = ImageSrc::Url(path.into());
        let alt = alt.to_owned();
        LeafNode::new().style(s).with(table_fn(move |tx, id| {
            tx.edit::<Image>(id).src(Some(&src)).alt(&alt).fit(fit);
        }))
    }
    #[cfg(all(feature = "native", not(feature = "web")))]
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
            .padding(22.)
            .at_with(MediaQuery::compact(), |m| m.padding(16.))
            .border(1., self.ink.line)
            .border_radius(18.)
            .bg(self.ink.paper)
    }
    pub fn body(&self, t: impl Into<String>) -> TextView {
        Text(t.into()).style(
            responsive_style(18., 16., 425, self.ink.mid).line_height_ratio(1.48),
        )
    }
    pub fn small(&self, t: impl Into<String>) -> TextView {
        text(t, 14., 480, self.ink.muted)
    }
    pub fn section_title(&self, t: &str) -> TextView {
        Text(t.to_owned())
            .style(responsive_style(28., 23., 660, self.ink.ink))
            .aria(AriaProps::new().role(AriaRole::Heading).level(2u8))
    }
    pub fn page_title(&self, t: &str) -> Node {
        let heading_style = style(64., 595, self.ink.ink)
            .line_height_ratio(1.04)
            .letter_spacing(-64. * 0.055)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(44.).letter_spacing(-44. * 0.055)
            });
        let aria = AriaProps::new()
            .role(AriaRole::Heading)
            .level(1u8)
            .label(t.to_owned());
        if let Some(stem) = t.strip_suffix('.') {
            node(row(0.).align_items(FlexAlign::FlexEnd))
                .children((
                    Text(stem.to_owned()).style(heading_style.clone()),
                    Text(".").style(heading_style.text_color(self.ink.blue)),
                ))
                .aria(aria)
        } else {
            node(row(0.).align_items(FlexAlign::FlexEnd))
                .child(Text(t.to_owned()).style(heading_style))
                .aria(aria)
        }
    }
    pub fn button(&self, label: &str, active: bool, action: impl Fn() + 'static) -> Node {
        let p = self.ink;
        let mut s = row(5.)
            .padding_xy(15., 10.)
            .min_height_px(38.)
            .border_radius(30.)
            .transition_colors()
            .duration_ms(150);
        if active {
            s = s.bg(p.ink);
        } else {
            s = s.bg(p.surface).on_hover_with(move |h| h.bg(p.line));
        }
        tap(
            label,
            s,
            text(label, 14., 540, if active { p.paper } else { p.mid }),
            action,
        )
    }
    pub fn pill_link(&self, label: &str, path: &str) -> Node {
        let c = self.ink;
        let s = row(9.)
            .padding_xy(19., 12.)
            .min_height_px(43.)
            .border_radius(50.)
            .bg(c.ink)
            .group()
            .transition_all()
            .duration_ms(160)
            .on_hover_with(move |h| h.bg(c.blue))
            .on_active_with(|a| a.scale_xy(0.96, 0.96));
        let arrow = node(
            row(0.)
                .transition_transform()
                .duration_ms(180)
                .on_group_hover_with(|h| h.translate(3., 0.)),
        )
        .child(icon("arrow", 15., c.paper));
        self.go(label, path, s, (text(label, 14., 560, c.paper), arrow))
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

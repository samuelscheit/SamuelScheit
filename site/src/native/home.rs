use super::*;
use crate::{AUTHOR, SOCIAL};
use nativeview::{
    abi::Dimension,
    modules::media_fit::ImageFit,
    tables::{
        layout_ext::{GridSingleTrack, GridTrack, GridTrackUnit},
        media::MediaQuery,
        paint::GradientStop,
        tables::BoxShadow,
    },
};

fn grid_12() -> Vec<GridTrack> {
    vec![GridTrack::Repeat(
        12,
        GridSingleTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
    )]
}
fn grid_cols_n(n: u16) -> Vec<GridTrack> {
    vec![GridTrack::Repeat(
        n,
        GridSingleTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
    )]
}
fn cover_box_shadow(color: Color, inset: bool, oy: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        offset_x: 0.,
        offset_y: oy,
        blur_radius: blur,
        spread_radius: spread,
        color: color.into(),
        inset,
    }
}

impl Ui {
    fn photo(&self, side: f32) -> Node {
        let shadow = node(
            col(0.)
                .position_absolute()
                .inset_left_px(-8.)
                .inset_top_px(5.)
                .width_px(side)
                .height_px(side)
                .rotate(-6.)
                .border_radius(side / 8.5)
                .bg(rgb(0xff9133))
                .linear_gradient(
                    140.,
                    [
                        GradientStop::new(0., rgb(0xffbf3b)),
                        GradientStop::new(1., rgb(0xff5c2a)),
                    ],
                ),
        )
        .test_id("portrait-accent");
        let border = node(
            col(0.)
                .padding(5.)
                .border_radius(side / 8.5)
                .bg(rgb(0xffffff))
                .box_shadows([cover_box_shadow(rgba(0x11112a, 34), false, 10., 26., -6.)])
                .rotate(5.),
        )
        .child(square(
            "/media/photo/samuel-scheit.webp",
            side - 10.,
            side / 10.,
        ));
        let rays = vector(
            nativeview_svg::SvgPicture::from_markup(crate::visual::RAYS).expect("portrait rays"),
            col(0.)
                .position_absolute()
                .width_px(side * 0.27)
                .height_px(side * 0.26)
                .inset_right_px(if side < 110. {
                    -side * 0.08
                } else {
                    -side * 0.14
                })
                .inset_top_px(-side * 0.16),
            Some(self.ink.blue),
        );
        node(
            col(0.)
                .position_relative()
                .width_px(side)
                .height_px(side)
                .margin(8.),
        )
        .test_id("portrait")
        .children((shadow, border, rays))
    }
    fn socials(&self) -> Node {
        let c = self.ink;
        let links = SOCIAL.map(|(id, name, path)| {
            self.go(
                name,
                path,
                row(7.)
                    .padding_y(6.)
                    .transition_colors()
                    .duration_ms(150)
                    .on_active_with(|a| a.scale_xy(0.96, 0.96)),
                (
                    icon(id, 17., c.ink),
                    text(if id == "x" { "Twitter" } else { name }, 15., 560, c.ink),
                ),
            )
        });
        node(wrap(22.).padding_top(6.)).children(Vec::from(links))
    }
    pub fn hero(&self) -> Node {
        let c = self.ink;
        let compact = self.compact();
        let display_size = match self.width {
            SizeClass::Compact => 48.,
            SizeClass::Medium => 62.,
            SizeClass::Expanded => 84.,
        };
        let heading_style = style(display_size, 590, c.ink)
            .line_height_ratio(1.0)
            .letter_spacing(-display_size * 0.058);
        let heading = if compact {
            let (first, last) = AUTHOR.split_once(' ').unwrap_or((AUTHOR, ""));
            node(col(0.))
                .children((
                    Text(first.to_owned()).style(heading_style.clone()),
                    node(row(0.).align_items(FlexAlign::FlexEnd)).children((
                        Text(last.to_owned()).style(heading_style.clone()),
                        Text(".").style(heading_style.text_color(c.blue)),
                    )),
                ))
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Heading)
                        .level(1_u8)
                        .label(AUTHOR),
                )
        } else {
            node(row(0.).align_items(FlexAlign::FlexEnd))
                .children((
                    Text(AUTHOR).style(heading_style.clone()),
                    Text(".").style(heading_style.text_color(c.blue)),
                ))
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Heading)
                        .level(1_u8)
                        .label(AUTHOR),
                )
        };
        let lead = Text(crate::SUBTITLE).style(
            style(if compact { 18. } else { 21.5 }, 440, c.mid)
                .line_height_ratio(1.48)
                .letter_spacing(-0.45),
        );
        let work = self
            .app
            .catalog
            .featured()
            .take(3)
            .map(|p| {
                let badge = square(crate::brand(p.icon.as_deref().unwrap()), 20., 5.);
                self.go(
                    &p.name,
                    &p.route,
                    row(6.).padding_y(4.).transition_colors().duration_ms(160),
                    (badge, text(&p.name, 16.5, 575, c.ink)),
                )
            })
            .collect::<Vec<_>>();
        let building = node(wrap(12.).align_items(FlexAlign::Center)).children((
            text(
                "Currently building",
                if compact { 15. } else { 17. },
                440,
                c.muted,
            ),
            node(wrap(14.)).children(work),
        ));
        let hero =
            if compact {
                let tag = node(spread().align_items(FlexAlign::Center))
                    .children((heading, self.photo(94.)));
                node(col(18.).padding_y(16.)).children((tag, lead, building, self.socials()))
            } else {
                let left = node(col(20.).flex_grow(1.).flex_shrink(1.).flex_basis_pct(0.))
                    .children((heading, lead, building, self.socials()));
                node(row(46.).padding_top(28.).padding_bottom(22.)).children((
                    left,
                    self.photo(if self.width == SizeClass::Expanded {
                        206.
                    } else {
                        142.
                    }),
                ))
            };
        hero.test_id("home-intro")
    }
    pub fn tile(&self, p: &Project, large: bool) -> Node {
        let id = p.story().slug.as_str();
        let compact = self.compact();
        let full_row = compact || (!large && self.width == SizeClass::Medium);
        let mini = !full_row && !large;
        let pad = if compact {
            21.
        } else if large {
            30.
        } else {
            26.
        };
        let h = if compact {
            if large { 252. } else { 212. }
        } else if large {
            336.
        } else {
            320.
        };

        // Per-project palette, multi-stop gradient, pattern, and artwork placement from 0cc751f/covers.css
        let (ink, arrow_hover_ink, bg_style, pat_style, art_style) = match id {
            "tenorm" => {
                let ink = rgb(0x572414);
                let bg = TypedStyle::new().bg(rgb(0xffebdc)).linear_gradient(
                    114.,
                    [
                        GradientStop::new(0., rgb(0xffebdc)),
                        GradientStop::new(1., rgb(0xffceb0)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(nativeview::tables::tables::PointerEvents::None)
                    .pattern_stripes(45., 9., 1., rgba(0xec7640, 24))
                    .mask_fade(145., 0.40, 1.0);
                let art = col(0.)
                    .position_absolute()
                    .width_pct(if compact { 66. } else { 69. })
                    .height_pct(90.)
                    .inset_right(Dimension::Percent(-7.))
                    .inset_top(Dimension::Percent(if compact { 18. } else { 15. }))
                    .drop_shadow(-12., 22., 18., rgba(0xaf4012, 41));
                (ink, rgb(0xffffff), bg, pat, art)
            }
            "myrodex" => {
                let ink = rgb(0xffffff);
                let bg = TypedStyle::new().bg(rgb(0x23113f)).linear_gradient(
                    135.,
                    [
                        GradientStop::new(0.10, rgb(0x23113f)),
                        GradientStop::new(0.58, rgb(0x421283)),
                        GradientStop::new(1.0, rgb(0x812bfc)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(nativeview::tables::tables::PointerEvents::None)
                    .pattern_dots(14., 0.9, rgba(0xffffff, 85))
                    .mask_fade(145., 0.20, 1.0);
                let art = col(0.)
                    .position_absolute()
                    .width_pct(if compact { 72. } else { 70. })
                    .height_pct(112.)
                    .inset_right(Dimension::Percent(-7.))
                    .inset_top(Dimension::Percent(-11.))
                    .rotate(1.)
                    .drop_shadow(-8., 16., 15., rgba(0x1e043f, 153));
                (ink, rgb(0x36116e), bg, pat, art)
            }
            "nativeview" => {
                let ink = rgb(0x10265a);
                let bg = TypedStyle::new().bg(rgb(0xeef3ff)).linear_gradient(
                    112.,
                    [
                        GradientStop::new(0.04, rgb(0xeef3ff)),
                        GradientStop::new(0.42, rgb(0xe0e9ff)),
                        GradientStop::new(1.0, rgb(0xb5cbff)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(nativeview::tables::tables::PointerEvents::None)
                    .pattern_grid(35., 1., rgba(0x4569e6, 29))
                    .mask_fade(105., 0.11, 0.85);
                let art = col(0.)
                    .position_absolute()
                    .width_pct(if compact { 60. } else { 72. })
                    .height_pct(74.)
                    .inset_right(Dimension::Percent(-8.))
                    .inset_bottom(Dimension::Percent(-9.))
                    .drop_shadow(4., 23., 17., rgba(0x233998, 74));
                (ink, rgb(0xffffff), bg, pat, art)
            }
            "respond" => {
                let ink = rgb(0x31220c);
                let bg = TypedStyle::new().bg(rgb(0xfff1bc)).linear_gradient(
                    140.,
                    [
                        GradientStop::new(0., rgb(0xfff1bc)),
                        GradientStop::new(1., rgb(0xffcc48)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(nativeview::tables::tables::PointerEvents::None)
                    .pattern_rings(0.75, 0.70, 20., 1., rgba(0xeb8a1b, 64))
                    .mask_fade(165., 0.28, 0.83);
                let art = col(0.)
                    .position_absolute()
                    .width_pct(if compact { 60. } else { 78. })
                    .height_pct(74.)
                    .inset_right(Dimension::Percent(-9.))
                    .inset_bottom(Dimension::Percent(-8.))
                    .drop_shadow(2., 16., 13., rgba(0x905307, 74));
                (ink, rgb(0xffffff), bg, pat, art)
            }
            _ => {
                // spacebar and any fallback
                let ink = rgb(0x2a214e);
                let bg = TypedStyle::new().bg(rgb(0xebe9ff)).linear_gradient(
                    135.,
                    [
                        GradientStop::new(0., rgb(0xebe9ff)),
                        GradientStop::new(1., rgb(0xc4bfff)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(nativeview::tables::tables::PointerEvents::None)
                    .pattern_dots(18., 1.2, rgba(0x6249fa, 54))
                    .mask_fade(155., 0.20, 1.0);
                let art = col(0.)
                    .position_absolute()
                    .width_pct(if compact { 62. } else { 85. })
                    .height_pct(76.)
                    .inset_right(Dimension::Percent(-12.))
                    .inset_bottom(Dimension::Percent(-13.))
                    .rotate(-1.)
                    .drop_shadow(1., 18., 14., rgba(0x493abb, 68));
                (ink, rgb(0xffffff), bg, pat, art)
            }
        };

        let inset_ring = ColorRgba::rgba(ink.r, ink.g, ink.b, 18);
        let tile_span: u16 = if large { 6 } else { 4 };
        let mut bg = col(0.);
        bg.merge(&bg_style);
        let bg = bg
            .height_px(h)
            .width_pct(100.)
            .border_radius(if compact { 18. } else { 22. })
            .box_shadows([cover_box_shadow(inset_ring, true, 0., 0., 1.)])
            .overflow_clip()
            .position_relative()
            .group()
            .grid_column_span(tile_span)
            .at_with(MediaQuery::max_width(900), |m| m.grid_column_span(6))
            .at_with(MediaQuery::max_width(640), |m| m.grid_column_span(12))
            .transition_all()
            .duration_ms(220)
            .on_hover_with(|h| {
                h.box_shadows([cover_box_shadow(rgba(0x11112a, 34), false, 14., 28., -10.)])
            })
            .on_active_with(|a| a.scale_xy(0.988, 0.988));

        let pattern_layer = node(pat_style);
        let art_hover = art_style
            .pointer_events(nativeview::tables::tables::PointerEvents::None)
            .transition_transform()
            .duration_ms(450)
            .on_group_hover_with(|h| {
                if id == "myrodex" {
                    h.rotate(4.)
                } else {
                    h.translate(0., -5.).rotate(3.).scale_xy(1.045, 1.045)
                }
            });
        let artwork = image(
            &format!("/media/art/{id}.webp"),
            "",
            art_hover,
            ImageFit::Contain,
        );

        let arrow_bg = ColorRgba::rgba(ink.r, ink.g, ink.b, 20);
        let arrow_size = if compact { 31. } else { 37. };
        let open_arrow = node(
            row(0.)
                .position_absolute()
                .inset_top_px(pad - 3.)
                .inset_right_px(pad - 3.)
                .width_px(arrow_size)
                .height_px(arrow_size)
                .border_radius(arrow_size / 2.)
                .justify_content(FlexJustify::Center)
                .bg(arrow_bg)
                .backdrop_blur(8.)
                .z_index(3)
                .transition_colors()
                .duration_ms(220)
                .on_group_hover_with(move |h| h.bg(ink).text_color(arrow_hover_ink)),
        )
        .child(
            node(
                row(0.)
                    .transition_transform()
                    .duration_ms(220)
                    .on_group_hover_with(|h| h.translate(1., -1.)),
            )
            .child(icon("external", if compact { 16. } else { 18. }, ink)),
        );

        let title_size = if compact {
            25.
        } else if large {
            36.
        } else {
            28.
        };
        let summary_color = ColorRgba::rgba(ink.r, ink.g, ink.b, 202);
        let summary_size = if compact {
            14.5
        } else if large {
            18.
        } else {
            15.5
        };
        let heading = Text(p.name.clone())
            .style(
                style(title_size, 595, ink)
                    .line_height_ratio(1.15)
                    .letter_spacing(-title_size * 0.047),
            )
            .aria(AriaProps::new().role(AriaRole::Heading).level(3u8));
        let desc = Text(p.story().summary.clone()).style(
            style(summary_size, 445, summary_color)
                .width_pct(if compact && id == "myrodex" {
                    48.
                } else if mini {
                    86.
                } else {
                    58.
                })
                .line_height_ratio(1.4)
                .letter_spacing(-0.25),
        );
        let read_arrow = node(
            row(0.)
                .transition_transform()
                .duration_ms(220)
                .on_group_hover_with(|h| h.translate(3., 0.)),
        )
        .child(icon("arrow", 15., ink));
        let read = node(row(6.)).children((text("Read story", 14., 565, ink), read_arrow));

        let overlay = node(
            col(8.)
                .padding(pad)
                .height_pct(100.)
                .width_pct(100.)
                .z_index(2)
                .justify_content(FlexJustify::SpaceBetween)
                .pointer_events(nativeview::tables::tables::PointerEvents::None),
        )
        .children((node(col(8.)).children((heading, desc)), read));

        self.go(
            &format!("{} · {}", p.name, p.headline()),
            &p.route,
            bg,
            (pattern_layer, artwork, open_arrow, overlay),
        )
        .test_id(format!("tile-{id}"))
    }
    pub fn tiles(&self, catalog: &Catalog) -> Node {
        let tiles = catalog
            .featured()
            .enumerate()
            .map(|(i, p)| self.tile(p, i < 2))
            .collect::<Vec<_>>();
        let grid_style = TypedStyle::new()
            .display_grid()
            .grid_cols(grid_12())
            .gap(if self.compact() { 12. } else { 18. })
            .align_items(FlexAlign::Stretch)
            .width_pct(100.)
            .at_with(MediaQuery::max_width(640), |m| m.gap(12.));
        node(grid_style).children(tiles)
    }
    pub fn selected(&self, c: &Catalog) -> Node {
        node(col(20.)).children((
            self.heading("Selected projects", ("/projects/", "All projects")),
            self.tiles(c),
        ))
    }
    pub fn summary(&self) -> Node {
        let c = self.ink;
        let fields = self.app.activity.figures().map(|(k, v)| {
            node(col(6.)).children((
                self.small(k),
                text(v, if self.compact() { 24. } else { 30. }, 610, c.ink),
            ))
        });
        let grid = node(
            TypedStyle::new()
                .display_grid()
                .grid_cols(grid_cols_n(if self.compact() { 2 } else { 4 }))
                .gap(if self.compact() { 16. } else { 24. })
                .width_pct(100.)
                .at_with(MediaQuery::max_width(640), |m| {
                    m.grid_cols(grid_cols_n(2)).gap(16.)
                }),
        )
        .children(Vec::from(fields));
        let head = node(spread()).children((
            self.section_title("Activity"),
            node(row(6.)).children((
                text("All stats", 15., 560, c.blue),
                icon("arrow", 15., c.blue),
            )),
        ));
        self.go(
            "All activity stats",
            STATS,
            col(18.).padding_y(6.),
            (line(c.line), head, grid, line(c.line)),
        )
        .test_id("open-activity")
    }
    pub fn reading(&self, name: &str, link: (&str, &str), items: &[Reading<'_>]) -> Node {
        let c = self.ink;
        let list = items
            .iter()
            .map(|i| {
                let title_node = Text(i.title.to_owned()).style(
                    style(if self.compact() { 17. } else { 19.5 }, 560, c.ink)
                        .transition_colors()
                        .duration_ms(150)
                        .on_group_hover_with(move |h| h.text_color(c.blue)),
                );
                let copy = node(col(5.).flex_shrink(1.).flex_grow(1.)).children((
                    title_node,
                    self.small(format!("{}   ·   {}", i.kind, i.date)),
                ));
                let arrow = node(
                    row(0.)
                        .transition_transform()
                        .duration_ms(180)
                        .on_group_hover_with(|h| h.translate(4., 0.)),
                )
                .child(icon("arrow", 19., c.muted));
                let slug = i.href.trim_end_matches('/').rsplit('/').next().unwrap();
                let item = self
                    .go(
                        i.title,
                        i.href,
                        spread().padding_y(18.).group(),
                        (copy, arrow),
                    )
                    .test_id(format!("read-{slug}"));
                (line(c.line), item)
            })
            .collect::<Vec<_>>();
        node(col(14.)).children((
            self.heading(name, link),
            node(col(0.)).children((list, line(c.line))),
        ))
    }
    pub fn about(&self, chapters: &[Chapter]) -> Node {
        let head = node(spread()).children((
            self.page_title("About me."),
            self.photo(if self.compact() { 84. } else { 128. }),
        ));
        let chapters = chapters
            .iter()
            .map(|ch| {
                node(col(12.))
                    .children((
                        self.small(&ch.period),
                        self.section_title(&ch.title),
                        self.prose(&ch.body),
                    ))
                    .test_id(format!("about-{}", ch.id))
            })
            .collect::<Vec<_>>();
        node(col(28.)).children((
            head,
            self.body(ABOUT),
            self.socials(),
            self.summary(),
            chapters,
        ))
    }
}

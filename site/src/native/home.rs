use super::*;
use crate::{AUTHOR, SOCIAL};
use nativeview::{modules::media_fit::ImageFit, tables::paint::GradientStop};

impl Ui {
    fn photo(&self, side: f32) -> Node {
        let shadow = node(
            col(0.)
                .position_absolute()
                .inset_left_px(-6.)
                .inset_top_px(4.)
                .width_px(side)
                .height_px(side)
                .rotate(-6.)
                .border_radius(side / 9.)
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
                .border_radius(side / 9.)
                .bg(rgb(0xffffff))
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
                .width_px(side * 0.26)
                .height_px(side * 0.25)
                .inset_right_px(-side * 0.13)
                .inset_top_px(-side * 0.15),
            Some(self.ink.blue),
        );
        node(
            col(0.)
                .position_relative()
                .width_px(side)
                .height_px(side)
                .margin(6.),
        )
        .test_id("portrait")
        .children((shadow, border, rays))
    }
    fn socials(&self) -> Node {
        let c = self.ink.ink;
        let links = SOCIAL.map(|(id, name, path)| {
            self.go(
                name,
                path,
                row(6.).padding_y(6.),
                (
                    icon(id, 17., c),
                    text(if id == "x" { "Twitter" } else { name }, 14., 570, c),
                ),
            )
        });
        node(wrap(18.)).children(Vec::from(links))
    }
    pub fn hero(&self) -> Node {
        let c = self.ink;
        let compact = self.compact();
        let name = if compact {
            format!("{}.", AUTHOR.replace(' ', "\n"))
        } else {
            format!("{AUTHOR}.")
        };
        let name_style = style(
            match self.width {
                SizeClass::Compact => 43.,
                SizeClass::Medium => 46.,
                SizeClass::Expanded => 66.,
            },
            625,
            c.ink,
        );
        let heading = Text(name).style(name_style).aria(
            AriaProps::new()
                .role(AriaRole::Heading)
                .level(1_u8)
                .label(AUTHOR),
        );
        let lead = self.body(crate::SUBTITLE);
        let work = self
            .app
            .catalog
            .featured()
            .take(3)
            .map(|p| {
                let badge = square(crate::brand(p.icon.as_deref().unwrap()), 18., 4.);
                self.go(
                    &p.name,
                    &p.route,
                    row(5.).padding_y(4.),
                    (badge, text(&p.name, 15., 580, c.ink)),
                )
            })
            .collect::<Vec<_>>();
        let current = node(wrap(12.)).children(work);
        let building = node(col(4.)).children((self.small("Currently building"), current));
        let hero =
            if compact {
                let tag = node(spread()).children((heading, self.photo(92.)));
                node(col(16.)).children((tag, lead, building, self.socials()))
            } else {
                let left = node(col(18.).flex_grow(1.).flex_shrink(1.).flex_basis_pct(0.))
                    .children((heading, lead, building, self.socials()));
                node(row(40.).padding_y(12.)).children((
                    left,
                    self.photo(if self.width == SizeClass::Expanded {
                        190.
                    } else {
                        125.
                    }),
                ))
            };
        hero.test_id("home-intro")
    }
    pub fn tile(&self, p: &Project, large: bool) -> Node {
        let id = p.story().slug.as_str();
        let [a, b, ink] = crate::visual::cover_colors(id).map(rgb);
        let compact = self.compact();
        let full_row = compact || (!large && self.width == SizeClass::Medium);
        let mini = !full_row && !large;
        let h = if full_row {
            194.
        } else if mini {
            229.
        } else {
            265.
        };
        let side = if full_row {
            184.
        } else if mini {
            175.
        } else if self.width == SizeClass::Medium {
            187.
        } else {
            254.
        };
        let bg = col(0.)
            .height_px(h)
            .border_radius(18.)
            .bg(a)
            .linear_gradient(130., [GradientStop::new(0., a), GradientStop::new(1., b)])
            .overflow(Overflow::Hidden)
            .position_relative()
            .on_hover_with(|p| p.translate_y(-4.));
        let bg = if full_row {
            bg.width_pct(100.)
        } else {
            bg.flex_basis_pct(0.).flex_grow(1.).flex_shrink(1.)
        };
        let artwork = image(
            &format!("/media/art/{id}.webp"),
            "",
            col(0.)
                .position_absolute()
                .width_px(side)
                .height_px(side)
                .inset_right_px(if mini { -36. } else { -30. })
                .inset_bottom_px(if mini { -41. } else { -28. }),
            ImageFit::Contain,
        );
        let head = node(spread()).children((
            title(
                &p.name,
                if mini {
                    23.
                } else if compact {
                    26.
                } else {
                    32.
                },
                ink,
            ),
            icon("external", 18., ink),
        ));
        let desc = Text(p.story().summary.clone()).style(
            style(if mini { 14. } else { 16. }, 450, ink)
                .width_pct(if mini { 95. } else { 62. })
                .line_height_ratio(1.25),
        );
        let read =
            node(row(5.)).children((text("Read story", 14., 560, ink), icon("arrow", 15., ink)));
        let overlay = node(
            col(8.)
                .padding(if mini { 17. } else { 21. })
                .height_pct(100.)
                .justify_content(FlexJustify::SpaceBetween),
        )
        .children((node(col(7.)).children((head, desc)), read));
        self.go(
            &format!("{} · {}", p.name, p.headline()),
            &p.route,
            bg,
            (artwork, overlay),
        )
        .test_id(format!("tile-{id}"))
    }
    pub fn tiles(&self, catalog: &Catalog) -> Node {
        let mut tiles = catalog
            .featured()
            .enumerate()
            .map(|(i, p)| self.tile(p, i < 2))
            .collect::<Vec<_>>();
        if self.compact() {
            return node(col(13.)).children(tiles);
        }
        let rest = tiles.split_off(2);
        let line1 = node(row(14.).width_pct(100.)).children(tiles);
        let line2 = if self.width == SizeClass::Medium {
            node(col(14.)).children(rest)
        } else {
            node(row(14.).width_pct(100.)).children(rest)
        };
        node(col(14.)).children((line1, line2))
    }
    pub fn selected(&self, c: &Catalog) -> Node {
        node(col(15.)).children((
            self.heading("Selected projects", ("/projects/", "All projects")),
            self.tiles(c),
        ))
    }
    pub fn summary(&self) -> Node {
        let c = self.ink;
        let fields = self.app.activity.figures().map(|(k, v)| {
            node(col(5.).width_pct(if self.compact() { 48. } else { 23. }))
                .children((self.small(k), text(v, 24., 620, c.ink)))
        });
        let grid = node(
            wrap(0.)
                .row_gap(16.)
                .justify_content(FlexJustify::SpaceBetween),
        )
        .children(Vec::from(fields));
        let head = node(spread()).children((
            self.section_title("Activity"),
            text("All stats →", 15., 570, c.blue),
        ));
        self.go(
            "All activity stats",
            STATS,
            col(16.).padding_y(3.),
            (line(c.line), head, grid, line(c.line)),
        )
        .test_id("open-activity")
    }
    pub fn reading(&self, name: &str, link: (&str, &str), items: &[Reading<'_>]) -> Node {
        let c = self.ink;
        let list = items
            .iter()
            .map(|i| {
                let copy = node(col(5.).flex_shrink(1.).flex_grow(1.)).children((
                    text(i.title, if self.compact() { 17. } else { 19. }, 560, c.ink),
                    self.small(format!("{}   ·   {}", i.kind, i.date)),
                ));
                let slug = i.href.trim_end_matches('/').rsplit('/').next().unwrap();
                let item = self
                    .go(
                        i.title,
                        i.href,
                        spread().padding_y(15.),
                        (copy, icon("arrow", 19., c.muted)),
                    )
                    .test_id(format!("read-{slug}"));
                (line(c.line), item)
            })
            .collect::<Vec<_>>();
        node(col(12.)).children((
            self.heading(name, link),
            node(col(0.)).children((list, line(c.line))),
        ))
    }
    pub fn about(&self, chapters: &[Chapter]) -> Node {
        let head = node(spread()).children((
            self.page_title("About me."),
            self.photo(if self.compact() { 81. } else { 115. }),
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
        node(col(25.)).children((
            head,
            self.body(ABOUT),
            self.socials(),
            self.summary(),
            chapters,
        ))
    }
}

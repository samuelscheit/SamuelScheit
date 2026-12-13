use super::*;
use crate::{
    activity::digits,
    screen::search::{Rank, Search},
};
use nativeview::{
    modules::media_fit::ImageFit,
    tables::{
        layout_ext::{GridSingleTrack, GridTrack, GridTrackUnit},
        media::MediaQuery,
        tables::BoxShadow,
    },
    ui::NativeTextInput,
    view::Match,
};

impl Ui {
    pub fn archive(&self) -> Node {
        let ui_filters = self.clone();
        let ui_mode = self.clone();
        let ui_items = self.clone();
        let state = self.state.search;
        let compact = self.compact();
        let filters = Match::new(
            move || state.with(|s| s.filter.clone()),
            move |active: &String| {
                let pills = FILTERS.map(|(key, name)| {
                    ui_filters.button(name, key == active, move || {
                        state.with_mut(|v| {
                            v.filter = key.into();
                            v.limit = PAGE_SIZE
                        })
                    })
                });
                node(wrap(6.)).children(Vec::from(pills))
            },
        );
        let c = self.ink;
        let search_box_style = if compact {
            row(8.)
                .flex_grow(1.)
                .flex_shrink(1.)
                .min_width_px(0.)
                .width_pct(100.)
                .height_px(40.)
                .padding_xy(12., 0.)
                .bg(c.paper)
                .border(1., c.line)
                .border_radius(12.)
        } else {
            row(8.)
                .width_px(240.)
                .height_px(40.)
                .padding_xy(12., 0.)
                .bg(c.paper)
                .border(1., c.line)
                .border_radius(12.)
                .at_with(MediaQuery::max_width(640), |m| {
                    m.width_pct(100.).flex_grow(1.).flex_shrink(1.)
                })
        };
        let search_input = view! {
            NativeTextInput(
                test_id:"project-search",
                accessibility_label:"Search projects",
                placeholder:"Search projects",
                value:move||state.with(|s|s.query.clone()),
                on_change:move|v:String|state.with_mut(|s|{s.query=v;s.limit=PAGE_SIZE}),
                nv_style:TypedStyle::new()
                    .flex_grow(1.)
                    .flex_shrink(1.)
                    .min_width_px(0.)
                    .height_pct(100.)
                    .bg(ColorRgba::TRANSPARENT)
                    .border_width(0.)
                    .padding(0.)
                    .font_size(14.)
                    .text_color(c.ink)
            )
        };
        let search = node(search_box_style).children((icon("search", 16., c.muted), search_input));
        let mode = Match::new(
            move || state.with(|s| s.list),
            move |&list: &bool| {
                let c = ui_mode.ink;
                let label = if list { "Grid view" } else { "List view" };
                tap(
                    label,
                    row(0.)
                        .width_px(40.)
                        .height_px(40.)
                        .flex_shrink(0.)
                        .justify_content(FlexJustify::Center)
                        .border(1., c.line)
                        .border_radius(12.)
                        .bg(c.paper)
                        .transition_colors()
                        .duration_ms(150)
                        .on_hover_with(move |h| h.bg(c.surface)),
                    icon(if list { "grid" } else { "list" }, 17., c.ink),
                    move || state.with_mut(|v| v.list = !v.list),
                )
            },
        );
        let right_style = if compact {
            row(8.).width_pct(100.)
        } else {
            row(8.).at_with(MediaQuery::max_width(640), |m| m.width_pct(100.))
        };
        let toolbar = node(spread().flex_wrap(FlexWrap::Wrap).width_pct(100.).gap(12.))
            .children((filters, node(right_style).children((search, mode))));
        let items = Match::new(
            move || state.get(),
            move |s: &Search| ui_items.archive_rows(s, state),
        );
        node(col(18.)).children((
            self.page_title("Projects."),
            self.body(WORK),
            toolbar,
            items,
        ))
    }
    fn archive_rows(&self, s: &Search, state: LocalSignal<Search>) -> Node {
        let c = self.ink;
        let terms = s.terms();
        let mut sections: Vec<AnyView> = vec![];
        let mut total = 0;
        for kind in [Kind::Projects, Kind::Clients, Kind::Contributions] {
            let mut rows = self.app.catalog.group(kind);
            rows.retain(|p| s.matches(p, &terms));
            if rows.is_empty() {
                continue;
            }
            let n = rows.len();
            total += n;
            let grid = kind != Kind::Contributions && !s.list;
            if kind == Kind::Contributions {
                rows.sort_by(|a, b| s.compare(&Rank::from(*a), &Rank::from(*b)));
                let sort = SORTS.map(|(key, label)| {
                    self.button(label, key == s.order, move || {
                        state.with_mut(|v| v.order = key.into())
                    })
                });
                sections.push(any(node(col(10.)).children((
                    self.section_title(&format!("Contributions · {n}")),
                    node(wrap(6.)).children(Vec::from(sort)),
                ))));
            } else if kind == Kind::Clients {
                sections.push(any(self.section_title("Client work")))
            }
            let paged = s.limited() && kind == Kind::Projects;
            if paged {
                rows.truncate(s.limit)
            }
            if grid && terms.is_empty() && kind == Kind::Projects {
                sections.push(any(self.tiles(&self.app.catalog)));
                rows.retain(|p| !p.featured());
            }
            if !rows.is_empty() {
                let cards = rows
                    .iter()
                    .map(|p| self.project_row(p, grid))
                    .collect::<Vec<_>>();
                let list_style = if grid {
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(vec![GridTrack::Repeat(
                            12,
                            GridSingleTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
                        )])
                        .gap(if self.compact() { 12. } else { 18. })
                        .align_items(FlexAlign::Stretch)
                        .width_pct(100.)
                } else {
                    col(12.).width_pct(100.)
                };
                sections.push(any(node(list_style).children(cards)));
            }
            if paged && n > s.limit {
                sections.push(any(node(spread()).children((
                    self.button("Show more projects", true, move || {
                        state.with_mut(|v| v.limit += 12)
                    }),
                    self.small(format!("{} of {n}", s.limit)),
                ))))
            }
        }
        let show_status = !s.query.is_empty() || s.filter != "All" || total == 0;
        let status = show_status.then(|| {
            node(col(18.)).children((
                node(spread()).children((
                    self.small(format!(
                        "{total} result{}",
                        if total == 1 { "" } else { "s" }
                    )),
                    (total == 0).then(|| {
                        self.button("Clear search and filters", false, move || {
                            state.set(Search::default())
                        })
                    }),
                )),
                line(c.line),
            ))
        });
        node(col(18.)).children((status, sections))
    }
    fn project_row(&self, p: &Project, grid: bool) -> Node {
        let c = self.ink;
        let poster = if grid {
            p.poster().map(|src| {
                node(
                    col(0.)
                        .width_pct(100.)
                        .aspect_ratio(2.0)
                        .overflow_clip()
                        .bg(c.surface),
                )
                .child(image(
                    &src,
                    &p.name,
                    col(0.)
                        .width_pct(100.)
                        .height_pct(100.)
                        .transition_transform()
                        .duration_ms(400)
                        .on_group_hover_with(|h| h.scale_xy(1.04, 1.04)),
                    if p.cover_art().is_some() {
                        ImageFit::Contain
                    } else {
                        ImageFit::Cover
                    },
                ))
            })
        } else {
            None
        };
        let mark = if let Some(id) = &p.icon {
            any(square(crate::brand(id), 32., 9.))
        } else {
            any(node(
                row(0.)
                    .width_px(32.)
                    .height_px(32.)
                    .border_radius(9.)
                    .bg(c.surface)
                    .justify_content(FlexJustify::Center),
            )
            .child(icon(p.glyph.as_deref().unwrap(), 18., c.blue)))
        };
        let name_text = Text(p.name.clone()).style(
            style(19., 595, c.ink)
                .flex_grow(1.)
                .transition_colors()
                .duration_ms(160)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let name = node(row(10.)).children((mark, name_text));
        let mut meta = format!("{} · {}", p.year, p.tech);
        if let Some(n) = p.stars.filter(|&n| n > 0) {
            meta.push_str(&format!(" · ★ {}", digits(n)))
        }
        if p.archived {
            meta.push_str(" · Archived")
        }
        let label = self.small(meta);
        let info = node(
            col(10.)
                .padding(22.)
                .flex_grow(1.)
                .justify_content(FlexJustify::SpaceBetween),
        )
        .children((
            node(col(10.)).children((name, text(p.headline(), 15., 450, c.mid))),
            label,
        ));
        let body = node(col(0.).width_pct(100.).height_pct(100.)).children((poster, info));
        let mut tile = col(0.)
            .width_pct(100.)
            .border_radius(18.)
            .bg(c.card)
            .border(1., c.line)
            .overflow_clip()
            .group()
            .box_shadows([BoxShadow {
                offset_x: 0.,
                offset_y: 2.,
                blur_radius: 5.,
                spread_radius: -4.,
                color: rgba(0x0e1432, 32).into(),
                inset: false,
            }])
            .transition_all()
            .duration_ms(220)
            .on_hover_with(|h| {
                h.box_shadows([BoxShadow {
                    offset_x: 0.,
                    offset_y: 12.,
                    blur_radius: 24.,
                    spread_radius: -11.,
                    color: rgba(0x11112a, 34).into(),
                    inset: false,
                }])
            });
        if grid {
            tile = tile
                .grid_column_span(4)
                .at_with(MediaQuery::max_width(900), |m| m.grid_column_span(6))
                .at_with(MediaQuery::max_width(640), |m| m.grid_column_span(12));
        }
        if p.kind == Kind::Contributions {
            let links = p
                .credits
                .iter()
                .map(|l| {
                    self.link(
                        &format!(
                            "{} {}{}",
                            digits(l.count),
                            l.label,
                            if l.count == 1 { "" } else { "s" }
                        ),
                        &l.href,
                    )
                })
                .collect::<Vec<_>>();
            node(tile).children((body, node(wrap(12.)).children(links)))
        } else {
            self.go(&p.name, &p.route, tile, body)
        }
    }
}

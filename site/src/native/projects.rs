use super::*;
use crate::{
    activity::digits,
    screen::search::{Rank, Search},
};
use nativeview::{modules::media_fit::ImageFit, ui::Input, view::Match};

impl Ui {
    pub fn archive(&self) -> Node {
        let ui = self.clone();
        let state = self.state.search;
        let search = view! {
            Input(
                test_id:"project-search",accessibility_label:"Search projects",label:"Search projects",placeholder:"Name, year or language",
                value:move||state.with(|s|s.query.clone()),
                on_change:move|v:String|state.with_mut(|s|{s.query=v;s.limit=PAGE_SIZE}),
                nv_style:TypedStyle::new().width_pct(100.0)
            )
        };
        let items = Match::new(
            move || state.get(),
            move |s: &Search| ui.archive_rows(s, state),
        );
        node(col(15.)).children((self.page_title("Projects."), self.body(WORK), search, items))
    }
    fn archive_rows(&self, s: &Search, state: LocalSignal<Search>) -> Node {
        let c = self.ink;
        let terms = s.terms();
        let mut sections: Vec<AnyView> = vec![];
        let filters = FILTERS.map(|(key, name)| {
            self.button(name, key == s.filter, move || {
                state.with_mut(|v| {
                    v.filter = key.into();
                    v.limit = PAGE_SIZE
                })
            })
        });
        let mode = self.button(if s.list { "Grid" } else { "List" }, false, move || {
            state.with_mut(|v| v.list = !v.list)
        });
        let controls = node(wrap(6.)).children((Vec::from(filters), mode));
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
                let size = if grid && !self.compact() { 2 } else { 1 };
                let chunks = rows
                    .chunks(size)
                    .map(|projects| {
                        let cards = projects
                            .iter()
                            .map(|p| self.project_row(p, grid))
                            .collect::<Vec<_>>();
                        let style = if size == 2 {
                            row(12.).align_items(FlexAlign::Stretch)
                        } else {
                            col(10.)
                        };
                        node(style.width_pct(100.)).children(cards)
                    })
                    .collect::<Vec<_>>();
                sections.push(any(node(col(12.)).children(chunks)));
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
        let status = node(spread()).children((
            self.small(format!(
                "{total} result{}",
                if total == 1 { "" } else { "s" }
            )),
            (total == 0).then(|| {
                self.button("Clear search and filters", false, move || {
                    state.set(Search::default())
                })
            }),
        ));
        node(col(18.)).children((controls, status, line(c.line), sections))
    }
    fn project_row(&self, p: &Project, grid: bool) -> Node {
        let c = self.ink;
        let poster = if grid {
            p.poster().map(|src| {
                image(
                    &src,
                    &p.name,
                    col(0.)
                        .height_px(140.)
                        .width_pct(100.)
                        .border_radius(10.)
                        .overflow(Overflow::Hidden)
                        .bg(c.surface),
                    if p.cover_art().is_some() {
                        ImageFit::Contain
                    } else {
                        ImageFit::Cover
                    },
                )
            })
        } else {
            None
        };
        let mark = if let Some(id) = &p.icon {
            square(crate::brand(id), 28., 7.)
        } else {
            icon(p.glyph.as_deref().unwrap(), 22., c.blue)
        };
        let name = node(row(9.)).children((mark, text(&p.name, 18., 620, c.ink)));
        let mut meta = format!("{} · {}", p.year, p.tech);
        if let Some(n) = p.stars.filter(|&n| n > 0) {
            meta.push_str(&format!(" · {} stars", digits(n)))
        }
        if p.archived {
            meta.push_str(" · Archived")
        }
        let label = self.small(meta);
        let body =
            node(col(8.)).children((poster, name, text(p.headline(), 15., 460, c.mid), label));
        let mut tile = self.panel().padding(15.);
        if grid && !self.compact() {
            tile = tile.width_auto().flex_grow(1.).flex_basis_pct(0.)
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

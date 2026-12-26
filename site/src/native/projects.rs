use super::*;
use crate::{
    activity::digits,
    screen::search::{Rank, Search},
};
use nativeview::{
    modules::media_fit::ImageFit,
    reactive::{Memo, ReadSignal},
    store::GridLine,
    tables::{
        layout_ext::{GridTrack, GridTrackUnit},
        media::MediaQuery,
        tables::{BoxShadow, TextAlign, WhiteSpace},
    },
    ui::NativeTextInput,
    view::{For, Match, RetainPolicy},
};

const MONO: &str =
    "\"Geist Mono\", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

const TONES: [(u32, u32); 7] = [
    (0xeeedfd, 0x6048c5),
    (0xffdfcd, 0xab3408),
    (0xdfedff, 0x1852b1),
    (0xffefb9, 0x915500),
    (0xfcdfe9, 0xa52a65),
    (0xebe9e6, 0x625b4f),
    (0xe8f4cd, 0x4f6c18),
];

fn brand_mark(p: &Project, size: f32, radius: f32, glyph_size: f32) -> AnyView {
    if let Some(id) = &p.icon {
        any(square(crate::brand(id), size, radius))
    } else {
        let (bg_hex, fg_hex) = TONES[p.order % TONES.len()];
        any(node(
            row(0.)
                .width_px(size)
                .height_px(size)
                .flex_shrink(0.)
                .border_radius(radius)
                .bg(rgb(bg_hex))
                .justify_content(FlexJustify::Center),
        )
        .child(icon(
            p.glyph.as_deref().unwrap_or("box"),
            glyph_size,
            rgb(fg_hex),
        )))
    }
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
mod web_sync {
    use super::*;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    fn decode_component(input: &str) -> String {
        let bytes = input.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'+' => {
                    out.push(b' ');
                    i += 1;
                }
                b'%' if i + 2 < bytes.len() => {
                    if let (Some(hi), Some(lo)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                        out.push((hi << 4) | lo);
                        i += 3;
                    } else {
                        out.push(b'%');
                        i += 1;
                    }
                }
                b => {
                    out.push(b);
                    i += 1;
                }
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    fn hex(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }

    fn encode_component(input: &str) -> String {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        let mut out = String::with_capacity(input.len());
        for &b in input.as_bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(b as char);
            } else if b == b' ' {
                out.push('+');
            } else {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0f) as usize] as char);
            }
        }
        out
    }

    fn parse_query(search: &str) -> Vec<(String, String)> {
        let trimmed = search.strip_prefix('?').unwrap_or(search);
        if trimmed.is_empty() {
            return Vec::new();
        }
        trimmed
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| match pair.split_once('=') {
                Some((k, v)) => (decode_component(k), decode_component(v)),
                None => (decode_component(pair), String::new()),
            })
            .collect()
    }

    fn get_param<'a>(params: &'a [(String, String)], key: &str) -> &'a str {
        params
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    }

    pub fn restore_from_url() -> Search {
        let Some(win) = web_sys::window() else {
            return Search::default();
        };
        let search_str = win.location().search().unwrap_or_default();
        let params = parse_query(&search_str);
        let type_param = get_param(&params, "type").to_lowercase();
        let sort_param = get_param(&params, "sort");
        let filter = FILTERS
            .iter()
            .find(|(k, _)| k.to_lowercase() == type_param)
            .map_or("All", |t| t.0);
        let order = SORTS
            .iter()
            .find(|(k, _)| *k == sort_param)
            .map_or("featured", |t| t.0);
        Search {
            filter: filter.into(),
            order: order.into(),
            limit: PAGE_SIZE,
            query: get_param(&params, "q").to_owned(),
            list: get_param(&params, "view") == "list",
        }
    }

    pub fn sync_to_url(s: &Search) {
        let Some(win) = web_sys::window() else {
            return;
        };
        if win.location().protocol().as_deref() == Ok("file:") {
            return;
        }
        let path = win
            .location()
            .pathname()
            .unwrap_or_else(|_| "/projects/".into());
        let hash = win.location().hash().unwrap_or_default();
        let mut pairs: Vec<String> = Vec::new();
        let filter_lower = s.filter.to_lowercase();
        if filter_lower != "all" {
            pairs.push(format!("type={}", encode_component(&filter_lower)));
        }
        if s.list {
            pairs.push("view=list".to_owned());
        }
        let q = s.query.trim();
        if !q.is_empty() {
            pairs.push(format!("q={}", encode_component(q)));
        }
        if s.order != "featured" {
            pairs.push(format!("sort={}", encode_component(&s.order)));
        }
        let next_url = if pairs.is_empty() {
            format!("{path}{hash}")
        } else {
            format!("{path}?{}{hash}", pairs.join("&"))
        };
        if let Ok(history) = win.history() {
            let prev_state = history.state().unwrap_or(JsValue::NULL);
            let _ = history.replace_state_with_url(&prev_state, "", Some(&next_url));
        }
    }

    fn find_search_input(doc: &web_sys::Document) -> Option<web_sys::HtmlElement> {
        let el = doc
            .query_selector(r#"input[data-testid="project-search"], [data-testid="project-search"] input, [data-testid="project-search"]"#)
            .ok()
            .flatten()?;
        el.dyn_into::<web_sys::HtmlElement>().ok()
    }

    pub fn mount(state: LocalSignal<Search>) {
        let restored = restore_from_url();
        if state.peek() != restored {
            state.set(restored);
        }

        nativeview::reactive::create_effect(move || {
            let s = state.get();
            sync_to_url(&s);
        });

        let Some(win) = web_sys::window() else {
            return;
        };
        let win_cb = win.clone();
        let cb = Closure::wrap(Box::new(move |e: web_sys::Event| {
            let key = js_sys::Reflect::get(&e, &JsValue::from_str("key"))
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default();
            let ctrl = js_sys::Reflect::get(&e, &JsValue::from_str("ctrlKey"))
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let meta = js_sys::Reflect::get(&e, &JsValue::from_str("metaKey"))
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let alt = js_sys::Reflect::get(&e, &JsValue::from_str("altKey"))
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let Some(doc) = win_cb.document() else {
                return;
            };
            let target_el = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok());

            if key == "/" && !ctrl && !meta && !alt {
                let in_editable = target_el.as_ref().is_some_and(|el| {
                    el.closest("input,textarea,select,[contenteditable]")
                        .ok()
                        .flatten()
                        .is_some()
                });
                if !in_editable && let Some(input) = find_search_input(&doc) {
                    e.prevent_default();
                    let _ = input.focus();
                    if let Ok(select_fn) =
                        js_sys::Reflect::get(&input, &JsValue::from_str("select"))
                        && let Some(func) = select_fn.dyn_ref::<js_sys::Function>()
                    {
                        let _ = func.call0(&input);
                    }
                }
            } else if key == "Escape" {
                let in_search = target_el.as_ref().is_some_and(|el| {
                    el.closest(
                        r#"[data-testid="project-search-box"], [data-testid="project-search"]"#,
                    )
                    .ok()
                    .flatten()
                    .is_some()
                });
                if in_search {
                    e.prevent_default();
                    state.with_mut(|s| {
                        s.query.clear();
                        s.limit = PAGE_SIZE;
                    });
                    if let Some(input) = find_search_input(&doc) {
                        let _ = input.blur();
                    }
                }
            }
        }) as Box<dyn FnMut(web_sys::Event)>);

        let _ = win.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        let win_cleanup = win;
        nativeview::reactive::on_cleanup(move || {
            let _ = win_cleanup
                .remove_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            drop(cb);
        });
    }
}

/// The catalog rows a search shows, as indexes into `Catalog::projects`, per archive section.
#[derive(Clone, PartialEq)]
struct Shown {
    projects: Vec<usize>,
    clients: Vec<usize>,
    contributions: Vec<usize>,
    /// Projects matching the search before paging.
    matched: usize,
    limit: usize,
    /// The featured tiles lead the project grid (their rows are left out of it).
    tiles: bool,
    /// More matching projects than the page shows.
    more: bool,
    total: usize,
    /// The search narrows the catalog (or finds nothing): show the result count.
    status: bool,
}

impl Shown {
    fn of(catalog: &Catalog, s: &Search, tiles: bool) -> Self {
        let terms = s.terms();
        let pick = |kind| {
            let mut rows = catalog.group(kind);
            rows.retain(|p| s.matches(p, &terms));
            rows
        };
        let ids = |rows: Vec<&Project>| rows.iter().map(|p| p.order).collect::<Vec<_>>();
        let mut projects = pick(Kind::Projects);
        let matched = projects.len();
        let paged = s.limited();
        if paged {
            projects.truncate(s.limit);
        }
        let tiles = tiles && !projects.is_empty();
        if tiles {
            projects.retain(|p| !p.featured());
        }
        let clients = pick(Kind::Clients);
        let mut contributions = pick(Kind::Contributions);
        contributions.sort_by(|a, b| s.compare(&Rank::from(*a), &Rank::from(*b)));
        let total = matched + clients.len() + contributions.len();
        Self {
            projects: ids(projects),
            clients: ids(clients),
            contributions: ids(contributions),
            matched,
            limit: s.limit,
            tiles,
            more: paged && matched > s.limit,
            total,
            status: !s.query.is_empty() || s.filter != "All" || total == 0,
        }
    }
}

impl Ui {
    pub fn archive(&self) -> Node {
        let ui_mode = self.clone();
        let ui_items = self.clone();
        let state = self.state.search;

        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        web_sync::mount(state);

        let filters = node(wrap(6.)).children(Vec::from(FILTERS.map(|(key, name)| {
            self.button(
                name,
                move || state.with(|s| s.filter == key),
                move || {
                    state.with_mut(|v| {
                        v.filter = key.into();
                        v.limit = PAGE_SIZE
                    })
                },
            )
        })));
        let c = self.ink;
        let focus_ring = ColorRgba::rgba(c.blue.r, c.blue.g, c.blue.b, 26);
        let search_box_style = row(9.)
            .width_px(250.)
            .height_px(44.)
            .padding_left(14.)
            .padding_right(11.)
            .bg(c.paper)
            .border(1., c.line)
            .border_radius(12.)
            .transition_all()
            .duration_ms(150)
            .ease_cubic_bezier(0.2, 0., 0., 1.)
            .on_focus_within_with(move |f| {
                f.border_color(c.blue).box_shadows([BoxShadow {
                    offset_x: 0.,
                    offset_y: 0.,
                    blur_radius: 0.,
                    spread_radius: 3.,
                    color: focus_ring.into(),
                    inset: false,
                }])
            })
            .at_with(MediaQuery::max_width(640), |m| {
                m.width_pct(100.).flex_grow(1.).flex_shrink(1.)
            });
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
                    .font_size(15.)
                    .text_color(c.ink)
            )
        };
        let kbd_hint = node(
            row(0.)
                .padding_x(6.)
                .border(1., c.line)
                .border_radius(5.)
                .flex_shrink(0.)
                .at_with(MediaQuery::max_width(640), |m| m.display(Display::None)),
        )
        .child(
            Text("/").style(
                style(12., 480, c.muted)
                    .font_family(MONO)
                    .line_height_ratio(1.5)
                    .letter_spacing(0.),
            ),
        );
        let search = node(search_box_style)
            .test_id("project-search-box")
            .children((icon("search", 16., c.muted), search_input, kbd_hint));
        let mode = Match::new(
            move || state.with(|s| s.list),
            move |&list: &bool| {
                let c = ui_mode.ink;
                let label = if list { "Grid view" } else { "List view" };
                tap(
                    label,
                    row(0.)
                        .width_px(44.)
                        .height_px(44.)
                        .flex_shrink(0.)
                        .justify_content(FlexJustify::Center)
                        .border(1., c.line)
                        .border_radius(12.)
                        .bg(c.paper)
                        .transition_colors()
                        .duration_ms(150)
                        .ease_cubic_bezier(0.2, 0., 0., 1.)
                        .on_hover_with(move |h| h.bg(c.surface)),
                    icon(if list { "grid" } else { "list" }, 18., c.ink),
                    move || state.with_mut(|v| v.list = !v.list),
                )
            },
        );
        let right_style = row(8.).at_with(MediaQuery::max_width(640), |m| m.width_pct(100.));
        let toolbar = node(spread().flex_wrap(FlexWrap::Wrap).width_pct(100.).gap(12.))
            .children((filters, node(right_style).children((search, mode))));
        // Only the layout (grid or list, featured tiles or not) remounts the rows; filtering,
        // searching, sorting and paging move, add and remove keyed rows.
        let items = Match::new(
            move || state.with(|s| (!s.list, s.terms().is_empty())),
            move |&(grid, plain): &(bool, bool)| ui_items.archive_rows(state, grid, plain),
        );
        node(col(18.)).children((
            self.page_title("Projects."),
            self.body(WORK),
            toolbar,
            items,
        ))
    }

    fn archive_rows(&self, state: LocalSignal<Search>, grid: bool, plain: bool) -> Node {
        let c = self.ink;
        let app = self.app.clone();
        let shown = Memo::new(move || state.with(|s| Shown::of(&app.catalog, s, grid && plain)));
        let base = self.clone();
        let rows = move |pick: fn(&Shown) -> &[usize], row: fn(&Ui, &Project, bool) -> Node| {
            let ui = base.clone();
            For::new(
                move || shown.with(|v| pick(v).to_vec()),
                |&i: &usize| i,
                move |i: ReadSignal<usize>| row(&ui, &ui.app.catalog.projects[i.peek()], grid),
            )
            .retain(RetainPolicy::new(128))
        };
        let list_style = if grid {
            TypedStyle::new()
                .display_grid()
                .grid_cols(columns(12))
                .gap(18.)
                .at_with(MediaQuery::compact(), |m| m.gap(12.))
                .align_items(FlexAlign::Stretch)
                .width_pct(100.)
        } else {
            col(0.).width_pct(100.)
        };
        let ui = self.clone();
        let status = Show::new(
            move || shown.with(|v| v.status),
            move || {
                node(col(18.)).children((
                    node(spread()).children((
                        ui.small(move || {
                            let total = shown.with(|v| v.total);
                            format!("{total} result{}", if total == 1 { "" } else { "s" })
                        }),
                        Show::new(move || shown.with(|v| v.total == 0), {
                            let ui = ui.clone();
                            move || {
                                ui.button("Clear search and filters", false, move || {
                                    state.set(Search::default())
                                })
                            }
                        }),
                    )),
                    line(c.line),
                ))
            },
        );
        let tiles = Node::new()
            .style(move || {
                let s = col(0.).width_pct(100.);
                if shown.with(|v| v.tiles) {
                    s
                } else {
                    s.display(Display::None)
                }
            })
            .child(self.tiles(&self.app.catalog));
        let projects_list = list_style.clone();
        let projects = Node::new()
            .style(move || {
                let s = projects_list.clone();
                if shown.with(|v| !v.projects.is_empty()) {
                    s
                } else {
                    s.display(Display::None)
                }
            })
            .child(rows(|v| &v.projects, Ui::project_row));
        let ui = self.clone();
        let more = Show::new(
            move || shown.with(|v| v.more),
            move || {
                node(spread().padding_top(16.)).children((
                    ui.button("Show more projects", true, move || {
                        state.with_mut(|v| v.limit += 12)
                    }),
                    ui.small(move || shown.with(|v| format!("{} of {}", v.limit, v.matched))),
                ))
            },
        );
        let clients = Node::new()
            .style(move || {
                let s = col(18.).width_pct(100.);
                if shown.with(|v| !v.clients.is_empty()) {
                    s
                } else {
                    s.display(Display::None)
                }
            })
            .children((
                node(col(0.).margin_top(28.)).child(self.section_title("Client work")),
                node(list_style.clone()).child(rows(|v| &v.clients, Ui::project_row)),
            ));
        let sort = SORTS.map(|(key, label)| {
            self.button(
                label,
                move || state.with(|s| s.order == key),
                move || state.with_mut(|v| v.order = key.into()),
            )
        });
        let bar_bg = ColorRgba::rgba(c.paper.r, c.paper.g, c.paper.b, 240);
        let header_bar = node(
            col(0.)
                .position_sticky()
                .inset_top_px(0.)
                .z_index(3)
                .width_pct(100.)
                .bg(bar_bg)
                .backdrop_blur(15.),
        )
        .children((
            node(
                spread()
                    .width_pct(100.)
                    .flex_wrap(FlexWrap::Wrap)
                    .gap(12.)
                    .padding_y(16.),
            )
            .children((
                node(row(8.).align_items(FlexAlign::FlexEnd)).children((
                    self.section_title("Contributions"),
                    Text(move || shown.with(|v| v.contributions.len().to_string())).style(
                        style(15., 480, c.muted)
                            .font_family(MONO)
                            .padding_bottom(3.),
                    ),
                )),
                node(wrap(6.)).children(Vec::from(sort)),
            )),
            line(c.ink),
        ));
        let contributions = Node::new()
            .style(move || {
                let s = col(0.).width_pct(100.).margin_top(28.);
                if shown.with(|v| !v.contributions.is_empty()) {
                    s
                } else {
                    s.display(Display::None)
                }
            })
            .children((
                header_bar,
                node(col(0.).width_pct(100.)).child(rows(
                    |v| &v.contributions,
                    |ui, p, _| ui.contribution_row(p),
                )),
            ));
        node(col(18.)).children((status, tiles, projects, more, clients, contributions))
    }

    fn contribution_row(&self, p: &Project) -> Node {
        let c = self.ink;
        let dark = c.paper.r < 128;
        let pull_color = if dark { rgb(0xc8a9ff) } else { rgb(0x8156cd) };

        let mark = brand_mark(p, 39., 10., 19.);

        let repo_title = Text(p.name.clone()).style(
            style(18., 595, c.ink)
                .line_height_ratio(1.3)
                .letter_spacing(-18. * 0.034)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let ext_icon = icon_inherit_with(
            "external",
            15.,
            col(0.)
                .flex_shrink(0.)
                .text_color(c.muted)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let repo_link = self.go(
            &p.name,
            &p.route,
            row(5.).group().align_items(FlexAlign::Center),
            (repo_title, ext_icon),
        );
        let repo_info = node(col(4.).min_width_px(0.)).children((
            repo_link,
            Text(p.headline().to_owned()).style(style(15., 450, c.mid).line_height_ratio(1.45)),
        ));

        let credit_links = p
            .credits
            .iter()
            .map(|l| {
                let text_label = format!(
                    "{} {}{}",
                    digits(l.count),
                    l.label,
                    if l.count == 1 { "" } else { "s" }
                );
                let icon_color = if l.icon == "pull" { pull_color } else { c.blue };
                let link_text = Text(text_label.clone()).style(
                    style(14., 525, c.ink)
                        .white_space(WhiteSpace::NoWrap)
                        .line_height_ratio(1.4)
                        .transition_colors()
                        .duration_ms(150)
                        .ease_cubic_bezier(0.2, 0., 0., 1.)
                        .on_group_hover_with(move |h| h.text_color(c.blue)),
                );
                let link_icon = icon_inherit_with(
                    l.icon,
                    16.,
                    col(0.)
                        .flex_shrink(0.)
                        .text_color(icon_color)
                        .transition_colors()
                        .duration_ms(150)
                        .ease_cubic_bezier(0.2, 0., 0., 1.)
                        .on_group_hover_with(move |h| h.text_color(c.blue)),
                );
                self.go(
                    &format!("{} · {text_label}", p.name),
                    &l.href,
                    row(6.).padding_y(6.).group(),
                    (link_icon, link_text),
                )
            })
            .collect::<Vec<_>>();
        // Narrow, the history has a line of its own below the description, and the year stays right.
        let narrow = MediaQuery::max_width(920);
        let history_links = node(
            wrap(20.)
                .align_items(FlexAlign::Center)
                .at_with(narrow, |m| {
                    m.column_gap(18.)
                        .row_gap(0.)
                        .grid_column_start(GridLine::Line(2))
                        .grid_row_start(GridLine::Line(2))
                }),
        )
        .children(credit_links)
        .test_id("credits");

        let year = Text(p.year.to_string()).style(
            style(14., 460, c.muted)
                .font_family(MONO)
                .text_align(TextAlign::Right)
                .at_with(narrow, |m| {
                    m.grid_column_start(GridLine::Line(3))
                        .grid_row_start(GridLine::Line(1))
                        .line_height_ratio(1.67)
                }),
        );

        let row_grid = node(
            TypedStyle::new()
                .display_grid()
                .grid_cols(vec![
                    GridTrack::Px(39.),
                    GridTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
                    GridTrack::Auto,
                    GridTrack::Px(48.),
                ])
                .gap(19.)
                .align_items(FlexAlign::Center)
                .width_pct(100.)
                .padding_y(22.)
                .at_with(narrow, |m| {
                    m.grid_cols(vec![
                        GridTrack::Px(34.),
                        GridTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
                        GridTrack::Px(44.),
                    ])
                    .column_gap(13.)
                    .row_gap(4.)
                    .align_items(FlexAlign::FlexStart)
                    .padding_y(16.)
                }),
        )
        .children((mark, repo_info, history_links, year));
        node(col(0.).width_pct(100.)).children((row_grid, line(c.line)))
    }

    fn project_row(&self, p: &Project, grid: bool) -> Node {
        let c = self.ink;
        let internal = p.route.starts_with('/');
        let arrow_name = if internal { "arrow" } else { "external" };

        let mut meta = format!("{} · {}", p.year, p.tech);
        if let Some(n) = p.stars.filter(|&n| n > 0) {
            meta.push_str(&format!(" · ★ {}", digits(n)))
        }
        if p.archived {
            meta.push_str(" · Archived")
        }

        if !grid {
            let thumb: AnyView = if let Some(src) = p.poster() {
                any(node(
                    col(0.)
                        .width_px(90.)
                        .height_px(58.)
                        .at_with(MediaQuery::max_width(640), |m| {
                            m.width_px(54.).height_px(45.)
                        })
                        .flex_shrink(0.)
                        .border_radius(9.)
                        .overflow_clip()
                        .bg(c.surface),
                )
                .child(image(
                    &src,
                    &p.name,
                    col(0.).width_pct(100.).height_pct(100.),
                    if p.cover_art().is_some() {
                        ImageFit::Contain
                    } else {
                        ImageFit::Cover
                    },
                )))
            } else {
                any(node(
                    row(0.)
                        .width_px(90.)
                        .height_px(58.)
                        .at_with(MediaQuery::max_width(640), |m| {
                            m.width_px(54.).height_px(45.)
                        })
                        .flex_shrink(0.)
                        .justify_content(FlexJustify::Center)
                        .align_items(FlexAlign::Center),
                )
                .child(brand_mark(p, 40., 10., 19.)))
            };

            let title = Text(p.name.clone()).style(
                responsive_style(19., 17., 595, c.ink)
                    .line_height_ratio(1.25)
                    .transition_colors()
                    .duration_ms(150)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_group_hover_with(move |h| h.text_color(c.blue)),
            );
            let summary = Text(p.headline().to_owned())
                .style(responsive_style(15., 14., 450, c.mid).line_height_ratio(1.45));
            let info = node(col(4.).flex_grow(1.).flex_shrink(1.).min_width_px(0.)).children((
                title,
                summary,
                text(meta, 12., 480, c.muted),
            ));
            let arrow = icon_inherit_with(
                arrow_name,
                18.,
                col(0.)
                    .flex_shrink(0.)
                    .text_color(c.muted)
                    .transition_colors()
                    .duration_ms(150)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_group_hover_with(move |h| h.text_color(c.blue)),
            );
            let row_style = row(20.)
                .at_with(MediaQuery::max_width(640), |m| m.gap(14.))
                .width_pct(100.)
                .padding_y(18.)
                .group();
            let link_row = self.go(&p.name, &p.route, row_style, (thumb, info, arrow));
            return node(col(0.).width_pct(100.)).children((link_row, line(c.line)));
        }

        let poster = p.poster().map(|src| {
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
                    .duration_ms(450)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_group_hover_with(|h| h.scale_xy(1.04, 1.04)),
                if p.cover_art().is_some() {
                    ImageFit::Contain
                } else {
                    ImageFit::Cover
                },
            ))
        });

        let mark = if poster.is_some() && p.icon.is_none() {
            None
        } else if poster.is_some() {
            Some(brand_mark(p, 26., 7., 16.))
        } else {
            Some(brand_mark(p, 32., 9., 18.))
        };
        let name_text = Text(p.name.clone()).style(
            style(19., 595, c.ink)
                .flex_grow(1.)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let arrow = icon_inherit_with(
            arrow_name,
            18.,
            col(0.)
                .flex_shrink(0.)
                .text_color(c.muted)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let name = node(row(10.)).children((mark, name_text, arrow));
        let label = self.small(meta);
        let info = node(
            col(10.)
                .padding(22.)
                .at_with(MediaQuery::max_width(640), |m| m.padding(18.))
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
            .ease_cubic_bezier(0.2, 0., 0., 1.)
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
        if p.kind == Kind::Clients {
            tile = tile
                .grid_column_span(6)
                .at_with(MediaQuery::max_width(640), |m| m.grid_column_span(12));
        } else {
            tile = tile
                .grid_column_span(4)
                .at_with(MediaQuery::max_width(900), |m| m.grid_column_span(6))
                .at_with(MediaQuery::max_width(640), |m| m.grid_column_span(12));
        }
        self.go(&p.name, &p.route, tile, body)
    }
}

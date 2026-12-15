//! Native controls use the same validated windows, labels and history series as the website.
use super::*;
use crate::activity::{history::METRICS, *};
use chrono::Datelike;
#[cfg(all(feature = "native", not(feature = "web")))]
use nativeview::ui::NativeSlider;
use nativeview::{
    abi::{Dimension, InteractionEvent},
    tables::{
        layout_ext::{GridLine, GridSingleTrack, GridTrack, GridTrackUnit},
        media::MediaQuery,
        tables::{
            AlignSelf, BoxShadow, Display, TextAlign, TextDecoration, UserSelect, WhiteSpace,
        },
    },
    view::Match,
};
use nativeview_svg::SvgPicture;

type State = LocalSignal<Options>;

const MONO_FONT: &str =
    "\"Geist Mono\", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

fn ease_out(s: TypedStyle) -> TypedStyle {
    s.ease_cubic_bezier(0.2, 0., 0., 1.)
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn query_param(search: &str, key: &str) -> Option<String> {
    let query = search.strip_prefix('?').unwrap_or(search);
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == key
        {
            return Some(v.to_owned());
        }
    }
    None
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn project_slug_from_hash(hash: &str) -> Option<String> {
    hash.strip_prefix("#project-")
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn options_from_url(data: &Activity, search: &str, hash: &str) -> Options {
    let mut s = Options::new(data);
    let metrics = [("tokens", ""), ("time", ""), ("listening", "")];
    let units = [("tokens", ""), ("time", "")];
    let views = [("cumulative", ""), ("monthly", "")];
    for (name, target, allowed) in [
        ("period", &mut s.period, &RANGES[..]),
        ("metric", &mut s.metric, &metrics[..]),
        ("order", &mut s.order, &units[..]),
        ("history", &mut s.history, &METRICS[..]),
        ("view", &mut s.view, &views[..]),
    ] {
        if let Some(v) = query_param(search, name)
            && allowed.iter().any(|(id, _)| *id == v)
        {
            *target = v;
        }
    }
    if let Some(raw) = query_param(search, "year")
        && let Ok(year) = raw.parse::<i32>()
        && data.github.years.contains_key(&year)
    {
        s.year = year;
    }
    if project_slug_from_hash(hash).is_some() {
        s.all_projects = true;
    }
    s
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn format_stats_query(s: &Options, default_year: i32) -> String {
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if s.period != "all" {
        pairs.push(("period", s.period.clone()));
    }
    if s.order != "tokens" {
        pairs.push(("order", s.order.clone()));
    }
    if s.metric != "tokens" {
        pairs.push(("metric", s.metric.clone()));
    }
    if s.history != "private" {
        pairs.push(("history", s.history.clone()));
    }
    if s.view != "cumulative" {
        pairs.push(("view", s.view.clone()));
    }
    if s.year != default_year {
        pairs.push(("year", s.year.to_string()));
    }
    if pairs.is_empty() {
        return String::new();
    }
    let mut out = String::from("?");
    for (i, (k, v)) in pairs.iter().enumerate() {
        if i > 0 {
            out.push('&');
        }
        out.push_str(k);
        out.push('=');
        out.push_str(v);
    }
    out
}

fn grid_cols_n(n: u16) -> Vec<GridTrack> {
    vec![GridTrack::Repeat(
        n,
        GridSingleTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
    )]
}

fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

fn mono(size: f32, weight: u16, color: Color) -> TypedStyle {
    style(size, weight, color)
        .font_family(MONO_FONT)
        .letter_spacing(-size * 0.035)
}

impl Ui {
    pub fn dashboard(&self) -> Node {
        let ui = self.clone();
        let c = self.ink;
        let data = &self.app.activity;
        let state = self.state.stats;
        let highlighted = LocalSignal::new(None::<String>);

        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        if let Some(win) = web_sys::window() {
            use nativeview::reactive::{SharedSignal, create_effect, use_shared_signal};
            use wasm_bindgen::{JsCast, JsValue, closure::Closure};

            let loc = win.location();
            let init_search = loc.search().unwrap_or_default();
            let init_hash = loc.hash().unwrap_or_default();
            let init_opts = options_from_url(data, &init_search, &init_hash);
            if state.peek() != init_opts {
                state.set(init_opts);
            }
            let init_slug = project_slug_from_hash(&init_hash);
            highlighted.set(init_slug.clone());

            let hash_shared = SharedSignal::new(init_slug);
            let hash_handle = use_shared_signal(&hash_shared);
            create_effect(move || {
                let slug = hash_handle.get();
                if slug.is_some() {
                    state.with_mut(|s| {
                        if !s.all_projects {
                            s.all_projects = true;
                        }
                    });
                }
                highlighted.set(slug);
            });

            let win_hash = win.clone();
            let hash_cb = Closure::wrap(Box::new(move |_e: web_sys::Event| {
                let h = win_hash.location().hash().unwrap_or_default();
                hash_shared.set(project_slug_from_hash(&h));
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = win
                .add_event_listener_with_callback("hashchange", hash_cb.as_ref().unchecked_ref());
            hash_cb.forget();

            let default_year = data.github.through.year();
            let win_sync = win.clone();
            let initialized = std::cell::Cell::new(false);
            create_effect(move || {
                let s = state.get();
                if !initialized.replace(true) {
                    return;
                }
                let loc = win_sync.location();
                if loc.protocol().as_deref() == Ok("file:") {
                    return;
                }
                let pathname = loc.pathname().unwrap_or_default();
                let current_search = loc.search().unwrap_or_default();
                let current_hash = loc.hash().unwrap_or_default();
                let next_search = format_stats_query(&s, default_year);
                let next_hash = if current_hash.starts_with("#project-") {
                    highlighted.set(None);
                    String::new()
                } else {
                    current_hash.clone()
                };
                let next_url = format!("{pathname}{next_search}{next_hash}");
                let current_url = format!("{pathname}{current_search}{current_hash}");
                if next_url != current_url
                    && let Ok(h) = win_sync.history()
                {
                    let prev_state = h.state().unwrap_or(JsValue::NULL);
                    let _ = h.replace_state_with_url(&prev_state, "", Some(&next_url));
                }
            });
        }

        let crumb = self.go(
            "About",
            "/about/",
            row(6.)
                .min_height_px(40.)
                .group()
                .align_self(AlignSelf::FlexStart),
            (
                icon("back", 16., c.muted),
                Text("About").style(
                    ease_out(
                        style(15., 500, c.muted)
                            .transition_colors()
                            .duration_ms(150),
                    )
                    .on_group_hover_with(move |h| h.text_color(c.blue)),
                ),
            ),
        );

        let title_style = style(64., 590, c.ink)
            .line_height_ratio(1.04)
            .letter_spacing(-64. * 0.055)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(44.).letter_spacing(-44. * 0.055)
            });
        let heading = node(row(0.).align_items(FlexAlign::Baseline))
            .aria(AriaProps::new().role(AriaRole::Heading).level(1u8))
            .children((
                Text("Activity").style(title_style.clone()),
                Text(".").style(title_style.text_color(c.blue)),
            ));

        let mut dot_style = col(0.).width_px(7.).height_px(7.).border_radius(3.5);
        if data.live {
            dot_style = dot_style.bg(rgb(0x75b830)).box_shadows([BoxShadow {
                offset_x: 0.,
                offset_y: 0.,
                blur_radius: 0.,
                spread_radius: 4.,
                color: rgba(0x75b830, 36).into(),
                inset: false,
            }]);
        } else {
            dot_style = dot_style.bg(rgb(0x9996a3));
        }
        let status = node(row(8.).margin_top(14.)).children((
            node(dot_style),
            text(
                format!(
                    "{}{}",
                    if data.live { "Live · " } else { "Updated " },
                    stamp(&data.collected)
                ),
                14.,
                480,
                c.muted,
            ),
        ));

        let ui_mode = self.clone();
        let mode = Match::new(
            move || state.with(|s| s.period.clone()),
            move |period: &String| {
                ui_mode.segmented(&RANGES, period, false, move |v| {
                    state.with_mut(|s| s.period = v.to_owned())
                })
            },
        );

        let header = node(
            spread()
                .width_pct(100.)
                .align_items(FlexAlign::Center)
                .flex_wrap(FlexWrap::Wrap)
                .gap(20.)
                .padding_top(16.)
                .padding_bottom(28.),
        )
        .children((node(col(0.)).children((heading, status)), mode));

        let data_views = Match::new(
            move || state.get(),
            move |s: &Options| {
                let a = &ui.app.activity;
                let w = &a.windows[&s.period];
                let mut langs = w.languages.clone();
                let excluded = langs.shift_remove("Unassigned").unwrap_or(0);

                let overview = ui.ai_overview(w);

                let row1 = node(ui.two_col_grid()).children((
                    ui.stat_card(
                        ui.card_top(None, "By model", ui.small("Token share")),
                        ui.shares(&w.models, true),
                    ),
                    ui.trend(w, state, s),
                ));

                let big_style = style(42., 550, ui.ink.ink)
                    .line_height_ratio(1.15)
                    .letter_spacing(-42. * 0.05)
                    .margin_top(18.)
                    .at_with(MediaQuery::compact(), |m| {
                        m.font_size(34.).letter_spacing(-34. * 0.05)
                    });
                let time_card = ui.stat_card(
                    ui.card_top(Some("clock"), "Tracked time", ui.small("WakaTime")),
                    node(col(0.).width_pct(100.)).children((
                        Text(hours(w.seconds, true)).style(big_style),
                        node(col(0.).margin_top(6.)).child(ui.small(format!(
                            "{} · {} active days",
                            range(w.from.max(a.first_time), a.last_time),
                            digits(w.time_days.into())
                        ))),
                        ui.shares(&w.categories, false),
                        node(col(0.).margin_top(18.)).child(ui.small(
                            "Estimated from WakaTime activity, including AI coding and browsing.",
                        )),
                    )),
                );

                let lang_note = if excluded > 0 {
                    format!(
                        "{} without a language label are excluded.",
                        hours(excluded, false)
                    )
                } else {
                    "Share of time with a recorded language.".into()
                };
                let lang_card = ui.stat_card(
                    ui.card_top(Some("code"), "Languages", ui.small("By tracked time")),
                    node(col(0.).width_pct(100.)).children((
                        ui.shares(&langs, false),
                        node(col(0.).margin_top(18.)).child(ui.small(lang_note)),
                    )),
                );

                let row2 = node(ui.two_col_grid()).children((time_card, lang_card));
                let projects = ui.project_stats(w, state, s, highlighted);
                let listening = ui.listening_section(w);
                let history = ui.history(state, s);
                let calendar = ui.calendar(state, s);

                let has_personal = a.personal.training.is_some();
                let bottom = if has_personal {
                    let personal = ui.personal_column();
                    let bottom_grid = TypedStyle::new()
                        .display_grid()
                        .grid_cols(vec![
                            GridTrack::minmax_zero_fr(2.4),
                            GridTrack::minmax_zero_fr(1.),
                        ])
                        .gap(20.)
                        .width_pct(100.)
                        .align_items(FlexAlign::Stretch)
                        .at_with(MediaQuery::max_width(830), |m| m.grid_cols(grid_cols_n(1)));
                    any(node(bottom_grid).children((calendar, personal)))
                } else {
                    any(calendar)
                };

                node(col(20.).width_pct(100.))
                    .children((overview, row1, row2, projects, listening, history, bottom))
            },
        );

        let methodology = self.methodology_band();

        node(col(0.).width_pct(100.)).children((crumb, header, data_views, methodology))
    }

    fn two_col_grid(&self) -> TypedStyle {
        TypedStyle::new()
            .display_grid()
            .grid_cols(grid_cols_n(2))
            .gap(20.)
            .width_pct(100.)
            .align_items(FlexAlign::Stretch)
            .at_with(MediaQuery::max_width(830), |m| m.grid_cols(grid_cols_n(1)))
    }

    fn stat_card(&self, header: Node, body: impl View + 'static) -> Node {
        let c = self.ink;
        node(
            col(0.)
                .width_pct(100.)
                .bg(c.card)
                .border(1., c.line)
                .border_radius(22.)
                .padding_xy(28., 26.)
                .at_with(MediaQuery::compact(), |m| {
                    m.border_radius(18.).padding_xy(18., 18.)
                }),
        )
        .children((header, body))
    }

    fn card_top(&self, icon_id: Option<&str>, title_str: &str, right: impl View + 'static) -> Node {
        let c = self.ink;
        let left = node(row(10.)).children((
            icon_id.map(|id| icon(id, 20., c.ink)),
            text(title_str, 21., 595, c.ink)
                .aria(AriaProps::new().role(AriaRole::Heading).level(2u8)),
        ));
        node(
            spread()
                .width_pct(100.)
                .align_items(FlexAlign::Center)
                .flex_wrap(FlexWrap::Wrap)
                .gap(10.)
                .min_height_px(36.),
        )
        .children((left, right))
    }

    fn segmented(
        &self,
        entries: &[(&'static str, &'static str)],
        selected: &str,
        compact_card: bool,
        update: impl Fn(&'static str) + Copy + 'static,
    ) -> Node {
        let c = self.ink;
        let items = entries
            .iter()
            .map(|&(key, label)| {
                self.segment_button(label, key == selected, compact_card, move || update(key))
            })
            .collect::<Vec<_>>();
        node(
            row(2.)
                .flex_wrap(FlexWrap::Wrap)
                .bg(c.surface)
                .border(1., c.line)
                .border_radius(if compact_card { 11. } else { 13. })
                .padding(if compact_card { 3. } else { 4. }),
        )
        .children(items)
    }

    fn segment_button(
        &self,
        label: &str,
        active: bool,
        compact_card: bool,
        action: impl Fn() + 'static,
    ) -> Node {
        let c = self.ink;
        let font_size = if compact_card { 13. } else { 14. };
        let mut s = ease_out(
            row(0.)
                .padding_xy(
                    if compact_card { 12. } else { 16. },
                    if compact_card { 7. } else { 9. },
                )
                .border_radius(if compact_card { 8. } else { 9. })
                .cursor(CursorKind::Pointer)
                .group()
                .transition_all()
                .duration_ms(150),
        )
        .on_active_with(|a| a.scale_xy(0.96, 0.96));
        if active {
            s = s.bg(c.card).box_shadows([BoxShadow {
                offset_x: 0.,
                offset_y: 1.,
                blur_radius: 2.,
                spread_radius: 0.,
                color: rgba(0x11112a, 22).into(),
                inset: false,
            }]);
        }
        let mut label_style = ease_out(
            style(font_size, 550, if active { c.ink } else { c.mid })
                .white_space(WhiteSpace::NoWrap)
                .transition_colors()
                .duration_ms(150),
        );
        if !active {
            label_style = label_style.on_group_hover_with(move |h| h.text_color(c.blue));
        }
        node(s)
            .aria(
                AriaProps::new()
                    .role(AriaRole::Button)
                    .label(label.to_owned()),
            )
            .on_press(move |_| action())
            .child(Text(label.to_owned()).style(label_style))
    }

    fn ai_overview(&self, w: &Window) -> Node {
        let c = self.ink;
        let a = &self.app.activity;
        let token_count = tokens(&w.usage);

        let top = node(
            spread()
                .width_pct(100.)
                .align_items(FlexAlign::Baseline)
                .flex_wrap(FlexWrap::Wrap)
                .gap(10.),
        )
        .children((
            text("AI usage", 26., 600, c.ink)
                .aria(AriaProps::new().role(AriaRole::Heading).level(2u8)),
            text(range(w.from.max(a.first_ai), w.to), 14., 480, c.muted),
        ));

        let four_grid = TypedStyle::new()
            .display_grid()
            .grid_cols(grid_cols_n(4))
            .row_gap(18.)
            .column_gap(22.)
            .width_pct(100.)
            .at_with(MediaQuery::max_width(800), |m| {
                m.grid_cols(grid_cols_n(2)).column_gap(12.)
            });

        let primary_style = style(29., 550, c.ink)
            .line_height_ratio(1.28)
            .letter_spacing(-29. * 0.045)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(20.).letter_spacing(-20. * 0.045)
            });
        let primary_items = [
            ("Tokens processed", digits(token_count)),
            ("Model calls", digits(w.usage[4])),
            ("Sessions started", digits(w.usage[5])),
            ("Active days", digits(w.ai_days.into())),
        ]
        .into_iter()
        .map(|(label, value)| {
            node(col(5.)).children((
                text(label, 14., 480, c.muted),
                Text(value).style(primary_style.clone()),
            ))
        })
        .collect::<Vec<_>>();

        let part_style = style(19., 545, c.ink)
            .line_height_ratio(1.35)
            .letter_spacing(-19. * 0.024)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(16.).letter_spacing(-16. * 0.024)
            });
        let part_items = PARTS
            .iter()
            .zip(w.usage)
            .map(|(&label, n)| {
                node(col(4.)).children((
                    text(label, 14., 480, c.muted),
                    Text(digits(n)).style(part_style.clone()),
                ))
            })
            .collect::<Vec<_>>();

        let note = if token_count != 0 {
            format!(
                "{} of the tokens were read from cache. Output includes reasoning tokens.",
                percent(w.usage[3], token_count)
            )
        } else {
            "No model calls recorded in this period.".into()
        };

        node(col(0.).width_pct(100.)).children((
            line(c.line),
            node(col(22.).width_pct(100.).padding_y(28.)).children((
                top,
                node(four_grid.clone()).children(primary_items),
                line(c.line),
                node(four_grid).children(part_items),
                text(note, 14., 480, c.muted),
            )),
        ))
    }

    fn shares(&self, values: &Counts, ai: bool) -> Node {
        let c = self.ink;
        let (items, total) = top_shares(values, 6);
        if total == 0 {
            return node(col(0.).margin_top(20.))
                .child(self.small("No data recorded in this period."));
        }
        let palette = [
            c.blue,
            rgb(0xff945b),
            rgb(0x5897ff),
            rgb(0xe06ba4),
            rgb(0xe8bc49),
            rgb(0x9e7bdc),
        ];
        let mut segments = vec![];
        let mut labels = vec![];
        for (i, (key, value)) in items.into_iter().enumerate() {
            let color = if key == "Other" {
                rgb(0x9795aa)
            } else {
                palette[i % palette.len()]
            };
            segments.push(node(
                col(0.)
                    .height_px(16.)
                    .min_width_px(3.)
                    .flex_basis_pct(0.)
                    .flex_grow(value as f32 / total as f32)
                    .border_radius(3.)
                    .bg(color),
            ));
            let dot = node(
                col(0.)
                    .width_px(9.)
                    .height_px(9.)
                    .border_radius(4.5)
                    .bg(color),
            );
            let amount = if ai {
                short(value)
            } else {
                hours(value, false)
            };
            let leader = node(
                col(0.)
                    .height_px(1.)
                    .flex_grow(1.)
                    .min_width_px(12.)
                    .bg(c.line),
            );
            labels.push(
                node(row(10.).width_pct(100.).padding_y(6.)).children((
                    dot,
                    text(key, 15., 480, c.ink),
                    leader,
                    Text(amount).style(
                        mono(14., 465, c.ink)
                            .text_align(TextAlign::Right)
                            .white_space(WhiteSpace::NoWrap)
                            .flex_shrink(0.),
                    ),
                    Text(percent(value, total)).style(
                        mono(13., 465, c.muted)
                            .width_px(54.)
                            .text_align(TextAlign::Right)
                            .white_space(WhiteSpace::NoWrap)
                            .flex_shrink(0.),
                    ),
                )),
            );
        }
        let bar = node(
            row(3.)
                .width_pct(100.)
                .border_radius(5.)
                .overflow(Overflow::Hidden)
                .margin_top(20.)
                .margin_bottom(14.),
        )
        .children(segments);
        node(col(0.).width_pct(100.))
            .children((bar, node(col(0.).width_pct(100.)).children(labels)))
    }

    fn bar_chart(
        &self,
        keys: &[String],
        values: &[f64],
        labels: Vec<String>,
        aria: &'static str,
        height: f32,
        tint: Color,
    ) -> Node {
        let c = self.ink;
        let max = values.iter().copied().fold(0., f64::max);
        if values.is_empty() || max == 0. {
            return node(col(0.).margin_top(20.)).child(self.small("No activity for this period."));
        }
        let last = values.len() - 1;
        let selected = LocalSignal::new(last as f64);
        let hovering = LocalSignal::new(false);

        let labels_for_readout = labels.clone();
        let readout = Text(move || {
            let idx = (selected.get().round() as usize).min(last);
            labels_for_readout[idx].clone()
        })
        .style(mono(13., 440, c.mid).margin_top(16.));

        let dense = values.len() > 50;
        let bar_radius = if dense { 1. } else { 3. };

        let gridlines = node(
            col(0.)
                .position_absolute()
                .inset_top_px(0.)
                .inset_left_px(0.)
                .inset_right_px(0.)
                .inset_bottom_px(0.)
                .pointer_events_none(),
        )
        .children(
            [0., 25., 50., 75.]
                .into_iter()
                .map(|pct| {
                    node(
                        col(0.)
                            .position_absolute()
                            .inset_top(Dimension::Percent(pct))
                            .inset_left_px(0.)
                            .inset_right_px(0.)
                            .height_px(1.)
                            .bg(c.line),
                    )
                })
                .collect::<Vec<_>>(),
        );

        let bars = values
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let h = if v == 0. {
                    2.
                } else {
                    ((v / max) * height as f64).max(3.) as f32
                };
                let bar = node(
                    col(0.)
                        .width_pct(100.)
                        .height_px(h)
                        .border_radius(bar_radius)
                        .bg(if v == 0. { c.line } else { tint })
                        .pointer_events_none()
                        .transition_opacity()
                        .duration_ms(120),
                )
                .opacity(move || {
                    if hovering.get() && (selected.get().round() as usize).min(last) != i {
                        0.55
                    } else {
                        1.
                    }
                });
                let indicator = node(
                    col(0.)
                        .position_absolute()
                        .inset_left(Dimension::Percent(12.))
                        .inset_right(Dimension::Percent(12.))
                        .inset_bottom_px(-6.)
                        .height_px(2.)
                        .bg(c.ink)
                        .pointer_events_none()
                        .transition_opacity()
                        .duration_ms(120),
                )
                .opacity(move || {
                    if (selected.get().round() as usize).min(last) == i {
                        1.
                    } else {
                        0.
                    }
                });
                node(
                    col(0.)
                        .position_relative()
                        .flex_basis_pct(0.)
                        .flex_grow(1.)
                        .height_pct(100.)
                        .justify_content(FlexJustify::FlexEnd)
                        .align_items(FlexAlign::Stretch)
                        .cursor(CursorKind::Crosshair),
                )
                .on_pointer(InteractionEvent::PointerEnter, move |_| {
                    hovering.set(true);
                    selected.set(i as f64);
                })
                .on_pointer(InteractionEvent::PointerDown, move |_| {
                    hovering.set(true);
                    selected.set(i as f64);
                })
                .on_press(move |_| selected.set(i as f64))
                .children((bar, indicator))
            })
            .collect::<Vec<_>>();

        let plot_bars = node(
            row(if dense { 1. } else { 3. })
                .position_relative()
                .height_px(height)
                .width_pct(100.)
                .align_items(FlexAlign::FlexEnd)
                .cursor(CursorKind::Crosshair)
                .user_select(UserSelect::None),
        )
        .on_pointer(InteractionEvent::PointerLeave, move |_| hovering.set(false))
        .children(bars);

        let plot_inner = node(
            col(0.)
                .position_relative()
                .width_pct(100.)
                .height_px(height),
        )
        .children((gridlines, plot_bars));

        let plot =
            node(col(0.).width_pct(100.).margin_top(16.)).children((plot_inner, line(c.line)));

        let mut tick_indices = vec![0, last.div_ceil(2), last];
        tick_indices.dedup();
        let ticks = tick_indices
            .into_iter()
            .map(|i| text(axis_label(&keys[i]), 13., 480, c.muted))
            .collect::<Vec<_>>();
        let axis = node(spread().width_pct(100.).margin_top(12.)).children(ticks);

        #[cfg(all(feature = "native", not(feature = "web")))]
        let slider = (last != 0).then(|| {
            view! {
                NativeSlider(
                    value:selected,
                    min:0.0,
                    max:last.max(1) as f64,
                    step:1.0,
                    label:aria,
                    tint:Some(tint),
                    on_change:move|n:f64|selected.set(n),
                    on_commit:move|n:f64|selected.set(n),
                    nv_style:TypedStyle::new().width_pct(100.).height_px(32.).margin_top(6.)
                )
            }
        });
        #[cfg(not(all(feature = "native", not(feature = "web"))))]
        let slider = {
            let _ = aria;
            None::<Node>
        };

        node(col(0.).width_pct(100.)).children((readout, plot, axis, slider))
    }

    fn trend(&self, w: &Window, state: State, s: &Options) -> Node {
        let has_listening = self.app.activity.first_listening.is_some();
        let entries: &[(&'static str, &'static str)] = if has_listening {
            &[
                ("tokens", "Tokens"),
                ("time", "Time"),
                ("listening", "Listening"),
            ]
        } else {
            &[("tokens", "Tokens"), ("time", "Time")]
        };
        let active_metric = if s.metric == "listening" && !has_listening {
            "tokens"
        } else {
            s.metric.as_str()
        };
        let controls = self.segmented(entries, active_metric, true, move |v| {
            state.with_mut(|s| s.metric = v.into())
        });
        let (data, tint) = match active_metric {
            "time" => (&w.time, self.ink.orange),
            "listening" => (&w.listening, rgb(0x22a858)),
            _ => (&w.tokens, self.ink.blue),
        };
        let is_tokens = active_metric == "tokens";
        let keys = data.keys().cloned().collect::<Vec<_>>();
        let values = data.values().map(|&n| n as f64).collect::<Vec<_>>();
        let labels = data
            .iter()
            .map(|(d, &n)| {
                format!(
                    "{} · {}",
                    bucket(d),
                    if is_tokens {
                        format!("{} tokens", digits(n))
                    } else {
                        hours(n, true)
                    }
                )
            })
            .collect();
        let title = if w.period == "daily" {
            "Daily activity"
        } else {
            "Monthly activity"
        };
        self.stat_card(
            self.card_top(None, title, controls),
            self.bar_chart(&keys, &values, labels, "Activity by date", 180., tint),
        )
    }

    fn listening_section(&self, w: &Window) -> Option<Node> {
        let a = &self.app.activity;
        let (first, last) = (a.first_listening?, a.last_listening?);
        let c = self.ink;
        let big_style = style(42., 550, c.ink)
            .line_height_ratio(1.15)
            .letter_spacing(-42. * 0.05)
            .margin_top(18.)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(34.).letter_spacing(-34. * 0.05)
            });

        let now_playing_badge = a.live.then(|| a.now_playing.as_ref()).flatten().map(|np| {
            let dot = node(
                col(0.)
                    .width_px(7.)
                    .height_px(7.)
                    .border_radius(3.5)
                    .bg(if np.playing { rgb(0x22a858) } else { c.muted }),
            );
            let label = if np.artist.is_empty() {
                np.track.clone()
            } else {
                format!("{} — {}", np.artist, np.track)
            };
            node(
                row(8.)
                    .margin_top(14.)
                    .padding_xy(12., 8.)
                    .border_radius(10.)
                    .bg(c.surface)
                    .border(1., c.line)
                    .align_items(FlexAlign::Center),
            )
            .children((
                dot,
                text(
                    format!(
                        "{}: {label}",
                        if np.playing { "Now playing" } else { "Paused" }
                    ),
                    13.,
                    500,
                    c.ink,
                ),
            ))
        });

        let listening_card = self.stat_card(
            self.card_top(Some("headphones"), "Listening", self.small("Spotify")),
            node(col(0.).width_pct(100.)).children((
                Text(hours(w.listening_seconds, true)).style(big_style),
                node(col(0.).margin_top(6.)).child(self.small(format!(
                    "{} · {} active days · {} streams",
                    range(w.from.max(first), w.to.min(last)),
                    digits(w.listening_days.into()),
                    digits(w.plays),
                ))),
                now_playing_badge,
                (!w.devices.is_empty()).then(|| self.shares(&w.devices, false)),
                node(col(0.).margin_top(18.)).child(self.small(
                    "Recorded Spotify playback grouped in Europe/Berlin; streams count plays of at least 30 seconds.",
                )),
            )),
        );

        if w.artists.is_empty() {
            Some(listening_card)
        } else {
            let artists_card = self.stat_card(
                self.card_top(
                    Some("headphones"),
                    "Top artists",
                    self.small("By listening time"),
                ),
                node(col(0.).width_pct(100.)).children((
                    self.shares(&w.artists, false),
                    node(col(0.).margin_top(18.)).child(
                        self.small("Share of resolved Spotify playback time by primary artist."),
                    ),
                )),
            );
            Some(node(self.two_col_grid()).children((listening_card, artists_card)))
        }
    }

    fn project_stats(
        &self,
        w: &Window,
        state: State,
        s: &Options,
        highlighted: LocalSignal<Option<String>>,
    ) -> Node {
        let c = self.ink;
        let controls = self.segmented(
            &[("tokens", "Tokens"), ("time", "Time")],
            &s.order,
            true,
            move |v| state.with_mut(|s| s.order = v.into()),
        );
        let data = w.project_rows(&s.order);
        let max = data.first().map_or(1, |v| v.weight.max(1));

        let desktop_cols = vec![
            GridTrack::minmax_zero_fr(1.8),
            GridTrack::minmax_zero_fr(1.3),
            GridTrack::minmax_zero_fr(0.8),
            GridTrack::minmax_zero_fr(0.8),
            GridTrack::minmax_zero_fr(1.0),
        ];
        let narrow_cols = vec![
            GridTrack::minmax_zero_fr(2.0),
            GridTrack::minmax_zero_fr(0.9),
            GridTrack::minmax_zero_fr(0.9),
            GridTrack::minmax_zero_fr(1.1),
        ];
        let mobile_cols = vec![
            GridTrack::minmax_zero_fr(2.0),
            GridTrack::minmax_zero_fr(0.9),
            GridTrack::minmax_zero_fr(1.1),
        ];
        let row_grid = TypedStyle::new()
            .display_grid()
            .grid_cols(desktop_cols)
            .column_gap(12.)
            .width_pct(100.)
            .align_items(FlexAlign::Center)
            .at_with(MediaQuery::max_width(830), move |m| {
                m.grid_cols(narrow_cols)
            })
            .at_with(MediaQuery::max_width(610), move |m| {
                m.grid_cols(mobile_cols)
            });

        let body = if data.is_empty() {
            any(node(col(0.).margin_top(20.))
                .child(self.small("No matching projects for this period.")))
        } else {
            let head_cell = |label: &str, right: bool, hide_mobile: bool| {
                let mut st = style(13., 470, c.muted).white_space(WhiteSpace::NoWrap);
                if right {
                    st = st.text_align(TextAlign::Right);
                }
                if hide_mobile {
                    st = st.at_with(MediaQuery::max_width(610), |m| m.display(Display::None));
                }
                Text(label.to_owned()).style(st)
            };
            let vol_col_style = col(0.)
                .width_pct(100.)
                .at_with(MediaQuery::max_width(830), |m| m.display(Display::None));
            let table_head = node(row_grid.clone().padding_y(10.).margin_top(14.)).children((
                head_cell("Project", false, false),
                node(vol_col_style.clone()),
                head_cell("Tokens", true, false),
                head_cell("Calls", true, true),
                head_cell("Tracked", true, false),
            ));

            let target_bg = ColorRgba::rgba(c.blue.r, c.blue.g, c.blue.b, 20);
            let clear_bg = ColorRgba::rgba(0, 0, 0, 0);
            let rows = data
                .iter()
                .take(if s.all_projects { data.len() } else { 5 })
                .map(|r| {
                    let row_slug = r.id.to_owned();
                    let p = &self.app.activity.projects[r.id];
                    let mark = if let Some(img) = &p.image {
                        any(square(img, 24., 7.))
                    } else {
                        any(icon("book", 20., c.muted))
                    };
                    let arrow = node(
                        ease_out(row(0.).transition_transform().duration_ms(180))
                            .on_group_hover_with(|h| h.translate(3., 0.))
                            .at_with(MediaQuery::max_width(610), |m| m.display(Display::None)),
                    )
                    .child(icon("arrow", 16., c.muted));
                    let proj_link = self.go(
                        &p.name,
                        &p.route,
                        row(10.).group().min_width_px(0.),
                        (
                            mark,
                            Text(p.name.clone()).style(
                                ease_out(
                                    style(15., 550, c.ink).transition_colors().duration_ms(160),
                                )
                                .on_group_hover_with(move |h| h.text_color(c.blue))
                                .at_with(MediaQuery::max_width(610), |m| m.font_size(14.)),
                            ),
                            arrow,
                        ),
                    );
                    let pct = (r.weight as f32 * 100. / max as f32).clamp(0., 100.);
                    let bar = node(vol_col_style.clone()).child(
                        node(
                            row(0.)
                                .width_pct(100.)
                                .height_px(8.)
                                .border_radius(4.)
                                .bg(c.surface)
                                .overflow(Overflow::Hidden),
                        )
                        .child(node(
                            col(0.)
                                .height_pct(100.)
                                .width_pct(pct)
                                .border_radius(4.)
                                .bg(c.blue),
                        )),
                    );
                    let num_cell = |v: String, hide_mobile: bool| {
                        let mut st = style(15., 480, c.ink)
                            .text_align(TextAlign::Right)
                            .white_space(WhiteSpace::NoWrap)
                            .at_with(MediaQuery::max_width(610), |m| m.font_size(14.));
                        if hide_mobile {
                            st = st
                                .at_with(MediaQuery::max_width(610), |m| m.display(Display::None));
                        }
                        Text(v).style(st)
                    };
                    let tok = if r.tokens > 0 {
                        short(r.tokens)
                    } else {
                        "—".into()
                    };
                    let calls = if r.usage[4] > 0 {
                        digits(r.usage[4])
                    } else {
                        "—".into()
                    };
                    let tracked = if r.usage[6] > 0 {
                        hours(r.usage[6], true)
                    } else {
                        "—".into()
                    };
                    node(col(0.).width_pct(100.)).children((
                        line(c.line),
                        node(row_grid.clone().padding_y(14.).border_radius(6.))
                            .bg(move || {
                                if highlighted.with(|h| h.as_deref() == Some(row_slug.as_str())) {
                                    target_bg
                                } else {
                                    clear_bg
                                }
                            })
                            .children((
                                proj_link,
                                bar,
                                num_cell(tok, false),
                                num_cell(calls, true),
                                num_cell(tracked, false),
                            )),
                    ))
                })
                .collect::<Vec<_>>();

            let more = (data.len() > 5).then(|| {
                let label = if s.all_projects {
                    "Show fewer projects".to_owned()
                } else {
                    format!("Show all {} projects", data.len())
                };
                node(
                    ease_out(
                        row(7.)
                            .min_height_px(40.)
                            .margin_top(6.)
                            .cursor(CursorKind::Pointer)
                            .align_self(AlignSelf::FlexStart)
                            .group()
                            .transition_transform()
                            .duration_ms(140),
                    )
                    .on_active_with(|a| a.scale_xy(0.96, 0.96)),
                )
                .aria(AriaProps::new().role(AriaRole::Button).label(label.clone()))
                .on_press(move |_| state.with_mut(|s| s.all_projects = !s.all_projects))
                .children((
                    Text(label).style(
                        style(14., 550, c.blue)
                            .on_group_hover_with(|h| h.text_decoration(TextDecoration::UNDERLINE)),
                    ),
                    node(
                        ease_out(row(0.).transition_transform().duration_ms(180))
                            .rotate(if s.all_projects { 180. } else { 0. }),
                    )
                    .child(icon("down", 16., c.blue)),
                ))
            });

            any(node(col(0.).width_pct(100.)).children((table_head, rows, more)))
        };

        self.stat_card(
            self.card_top(None, "By project", controls),
            node(col(0.).width_pct(100.)).children((
                body,
                node(col(0.).margin_top(14.)).child(self.small(
                    "Only projects with a write-up and matching records appear here. Overall totals also include other work. A dash means no matching data.",
                )),
            )),
        )
    }

    fn history(&self, state: State, s: &Options) -> Node {
        let c = self.ink;
        let g = &self.app.activity.github;
        let d = g.series(&s.history, &s.view).unwrap();
        let last_pt = d.points.last().unwrap();

        let controls = self.segmented(&METRICS, &s.history, true, move |v| {
            state.with_mut(|s| s.history = v.into())
        });
        let view_switch = self.segmented(
            &[("cumulative", "Cumulative"), ("monthly", "Monthly")],
            &s.view,
            true,
            move |v| state.with_mut(|s| s.view = v.into()),
        );

        let kpi_style = style(29., 550, c.ink)
            .line_height_ratio(1.28)
            .letter_spacing(-29. * 0.045)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(22.).letter_spacing(-22. * 0.045)
            });
        let kpi_title = format!("{}{}", d.name[..1].to_uppercase(), &d.name[1..]);
        let peak_kpi = d.peak.filter(|&i| d.points[i].count > 0).map(|i| {
            let p = &d.points[i];
            node(col(5.)).children((
                text("Busiest full month", 14., 480, c.muted),
                node(row(6.).align_items(FlexAlign::Baseline)).children((
                    Text(bucket(&p.key)).style(kpi_style.clone()),
                    text(format!("+{}", digits(p.count)), 16., 480, c.muted),
                )),
            ))
        });

        let kpis = node(wrap(20.).column_gap(40.).width_pct(100.).margin_top(20.)).children((
            node(col(5.)).children((
                text(kpi_title, 14., 480, c.muted),
                Text(digits(d.total)).style(kpi_style.clone()),
            )),
            node(col(5.)).children((
                text(
                    format!(
                        "{}{}",
                        bucket(&last_pt.key),
                        if last_pt.open { " so far" } else { "" }
                    ),
                    14.,
                    480,
                    c.muted,
                ),
                Text(format!("+{}", digits(last_pt.count))).style(kpi_style),
            )),
            peak_kpi,
        ));

        let path = d.curve(960., 240.);
        let blue_hex = hex(c.blue);
        let line_hex = hex(c.line);
        let muted_hex = hex(c.muted);
        let card_hex = hex(c.card);
        let extra = path.partial.map_or_else(String::new, |part| {
            format!(r#"<path d="{part}" stroke-dasharray="3 4"/>"#)
        });

        let labels: Vec<String> = d.points.iter().map(|p| p.label()).collect();
        let points_xy: Vec<(f64, f64)> = d.points.iter().map(|p| (p.x, p.y)).collect();
        let n_pts = points_xy.len();
        let last_idx = labels.len().saturating_sub(1);
        let selected = LocalSignal::new(last_idx as f64);
        let hovering = LocalSignal::new(false);

        let y_ticks = (0..5)
            .rev()
            .map(|i| {
                Text(short(i * d.step)).style(
                    style(12., 480, c.muted)
                        .text_align(TextAlign::Right)
                        .white_space(WhiteSpace::NoWrap),
                )
            })
            .collect::<Vec<_>>();
        let y_axis = node(
            col(0.)
                .width_px(40.)
                .height_px(220.)
                .at_with(MediaQuery::compact(), |m| m.height_px(160.))
                .justify_content(FlexJustify::SpaceBetween)
                .align_items(FlexAlign::FlexEnd),
        )
        .children(y_ticks);

        let path_area = path.area;
        let path_line = path.line;
        let graph_svg = Match::new(
            move || {
                (
                    (selected.get().round() as usize).min(last_idx),
                    hovering.get(),
                )
            },
            move |&(idx, is_hovering): &(usize, bool)| {
                let (px, py) = points_xy[idx];
                let cx = rounded(px * 960., 2);
                let cy = rounded(py * 240., 2);
                let crosshair = if is_hovering {
                    format!(
                        r##"<line x1="{cx}" y1="0" x2="{cx}" y2="240" stroke="{muted_hex}" stroke-width="1" stroke-dasharray="3 3" stroke-opacity="0.65"/>"##
                    )
                } else {
                    String::new()
                };
                let markup = format!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 240">
                    <defs><linearGradient id="history-area" x1="0" x2="0" y1="0" y2="1">
                        <stop stop-color="{blue_hex}" stop-opacity="0.17"/>
                        <stop offset="1" stop-color="{blue_hex}" stop-opacity="0.015"/>
                    </linearGradient></defs>
                    <g stroke="{line_hex}" stroke-width="1" fill="none">
                        <path d="M0 0H960 M0 60H960 M0 120H960 M0 180H960 M0 240H960"/>
                    </g>
                    <path d="{path_area}" fill="url(#history-area)"/>
                    <g stroke="{blue_hex}" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round">
                        <path d="{path_line}"/>{extra}
                    </g>
                    {crosshair}
                    <circle cx="{cx}" cy="{cy}" r="11" fill="{blue_hex}" fill-opacity="0.14"/>
                    <circle cx="{cx}" cy="{cy}" r="4.5" fill="{blue_hex}" stroke="{card_hex}" stroke-width="2"/>
                    </svg>"##,
                );
                vector(
                    SvgPicture::from_markup(&markup).expect("GitHub activity curve"),
                    col(0.)
                        .width_pct(100.)
                        .height_pct(100.)
                        .pointer_events_none(),
                    None,
                )
            },
        );

        let hit_cols = (0..n_pts)
            .map(|i| {
                let weight = if n_pts <= 1 {
                    1.0
                } else if i == 0 || i + 1 == n_pts {
                    0.5
                } else {
                    1.0
                };
                node(
                    col(0.)
                        .flex_basis_pct(0.)
                        .flex_grow(weight)
                        .height_pct(100.)
                        .cursor(CursorKind::Crosshair),
                )
                .on_pointer(InteractionEvent::PointerEnter, move |_| {
                    hovering.set(true);
                    selected.set(i as f64);
                })
                .on_pointer(InteractionEvent::PointerDown, move |_| {
                    hovering.set(true);
                    selected.set(i as f64);
                })
                .on_press(move |_| selected.set(i as f64))
            })
            .collect::<Vec<_>>();
        let hit_overlay = node(
            row(0.)
                .position_absolute()
                .inset_top_px(0.)
                .inset_left_px(0.)
                .inset_right_px(0.)
                .inset_bottom_px(0.),
        )
        .children(hit_cols);

        let graph = node(
            col(0.)
                .position_relative()
                .flex_grow(1.)
                .flex_shrink(1.)
                .flex_basis_pct(0.)
                .width_pct(100.)
                .height_px(220.)
                .at_with(MediaQuery::compact(), |m| m.height_px(160.))
                .cursor(CursorKind::Crosshair)
                .user_select(UserSelect::None),
        )
        .on_pointer(InteractionEvent::PointerLeave, move |_| hovering.set(false))
        .children((graph_svg, hit_overlay));

        let x_ticks = d
            .labels()
            .into_iter()
            .map(|(_, label)| text(label, 12., 480, c.muted))
            .collect::<Vec<_>>();
        let x_axis =
            node(spread().width_pct(100.).padding_left(52.).margin_top(10.)).children(x_ticks);

        let readout = Text(move || {
            let idx = (selected.get().round() as usize).min(last_idx);
            labels[idx].clone()
        })
        .style(mono(13., 440, c.mid));

        let foot = node(
            spread()
                .width_pct(100.)
                .flex_wrap(FlexWrap::Wrap)
                .gap(12.)
                .margin_top(18.),
        )
        .children((readout, view_switch));

        #[cfg(all(feature = "native", not(feature = "web")))]
        let slider = (last_idx != 0).then(|| {
            view! {
                NativeSlider(
                    value:selected,
                    min:0.0,
                    max:last_idx.max(1) as f64,
                    step:1.0,
                    label:"GitHub history by month",
                    tint:Some(c.blue),
                    on_change:move|n:f64|selected.set(n),
                    on_commit:move|n:f64|selected.set(n),
                    nv_style:TypedStyle::new().width_pct(100.).height_px(32.).margin_top(6.)
                )
            }
        });
        #[cfg(not(all(feature = "native", not(feature = "web"))))]
        let slider = None::<Node>;

        self.stat_card(
            self.card_top(Some("github"), "GitHub history", controls),
            node(col(0.).width_pct(100.)).children((
                kpis,
                node(
                    row(12.)
                        .width_pct(100.)
                        .margin_top(26.)
                        .align_items(FlexAlign::Stretch),
                )
                .children((y_axis, graph)),
                x_axis,
                foot,
                slider,
                node(col(0.).margin_top(14.)).child(self.small(d.note(g.through))),
            )),
        )
    }

    fn calendar(&self, state: State, s: &Options) -> Node {
        let c = self.ink;
        let dark = self.state.dark.get();
        let g = &self.app.activity.github;
        let year = g.year(s.year);

        let year_buttons = g
            .years
            .iter()
            .rev()
            .filter(|&(&k, v)| k == s.year || v.iter().any(|&n| n != 0))
            .map(|(&k, _)| {
                self.segment_button(&k.to_string(), s.year == k, true, move || {
                    state.with_mut(|s| s.year = k)
                })
            })
            .collect::<Vec<_>>();
        let year_picker = node(
            row(2.)
                .flex_wrap(FlexWrap::Wrap)
                .bg(c.surface)
                .border(1., c.line)
                .border_radius(11.)
                .padding(3.),
        )
        .children(year_buttons);

        let bands = if dark {
            [
                rgb(0x202023),
                rgb(0x363050),
                rgb(0x4d4087),
                rgb(0x7355bd),
                rgb(0x987bff),
                rgb(0xc1afff),
            ]
        } else {
            [
                rgb(0xf4f4f3),
                rgb(0xe3ddff),
                rgb(0xc9bbff),
                rgb(0xa38bfc),
                rgb(0x8061f0),
                rgb(0x5034bd),
            ]
        };

        let weeks = year.weeks.max(53);
        let max = year.days.iter().map(|e| e.1).max().unwrap_or(1).max(1);
        let mut months = vec![];
        let mut last_month_col = -4i32;
        let mut labels = Vec::with_capacity(year.days.len());
        for (i, &(day, n)) in year.days.iter().enumerate() {
            let cell = i + year.offset;
            let col_idx = cell / 7;
            if day.day() == 1
                && (col_idx as i32 + 1) > last_month_col + 2
                && col_idx + 1 < year.weeks
            {
                last_month_col = col_idx as i32 + 1;
                months.push((
                    col_idx + 1,
                    day.format("%b").to_string().replace("Sep", "Sept"),
                ));
            }
            labels.push(format!(
                "{} · {} contribution{}",
                date(day),
                digits(n),
                if n == 1 { "" } else { "s" }
            ));
        }

        let last_idx = labels.len().saturating_sub(1);
        let selected = LocalSignal::new(last_idx as f64);

        let month_row = node(
            TypedStyle::new()
                .display_grid()
                .grid_cols(grid_cols_n(weeks as u16))
                .column_gap(3.)
                .width_pct(100.)
                .margin_bottom(7.),
        )
        .children(
            months
                .into_iter()
                .map(|(col_start, name)| {
                    Text(name).style(
                        style(12., 480, c.muted)
                            .white_space(WhiteSpace::NoWrap)
                            .grid_column_start(GridLine::Line(col_start as i16)),
                    )
                })
                .collect::<Vec<_>>(),
        );

        let mut cells = Vec::with_capacity(7 * weeks);
        for row_idx in 0..7 {
            for col_idx in 0..weeks {
                let slot = col_idx * 7 + row_idx;
                if slot >= year.offset && slot - year.offset < year.days.len() {
                    let day_idx = slot - year.offset;
                    let n = year.days[day_idx].1;
                    let band = if n == 0 {
                        0
                    } else {
                        ((5. * (n as f64).ln_1p() / (max as f64).ln_1p()).ceil() as usize).min(5)
                    };
                    cells.push(
                        node(
                            col(0.)
                                .aspect_ratio(1.)
                                .border_radius(2.)
                                .bg(bands[band])
                                .cursor(CursorKind::Crosshair)
                                .outline_color(c.ink)
                                .outline_offset(1.),
                        )
                        .outline_width(move || {
                            if (selected.get().round() as usize).min(last_idx) == day_idx {
                                1.5
                            } else {
                                0.
                            }
                        })
                        .z_index(move || {
                            if (selected.get().round() as usize).min(last_idx) == day_idx {
                                Some(1)
                            } else {
                                None
                            }
                        })
                        .on_pointer(InteractionEvent::PointerEnter, move |_| {
                            selected.set(day_idx as f64);
                        })
                        .on_pointer(InteractionEvent::PointerDown, move |_| {
                            selected.set(day_idx as f64);
                        })
                        .on_press(move |_| selected.set(day_idx as f64)),
                    );
                } else {
                    cells.push(node(col(0.).aspect_ratio(1.)));
                }
            }
        }

        let heatmap_grid = node(
            TypedStyle::new()
                .display_grid()
                .grid_cols(grid_cols_n(weeks as u16))
                .grid_rows(vec![GridTrack::Repeat(7, GridSingleTrack::Auto)])
                .gap(3.)
                .width_pct(100.)
                .user_select(UserSelect::None),
        )
        .children(cells);

        let calendar_scroll = node(
            col(0.)
                .width_pct(100.)
                .overflow_x(Overflow::Auto)
                .padding_xy(5., 5.)
                .padding_bottom(10.)
                .margin_top(12.),
        )
        .child(
            node(col(0.).width_pct(100.).min_width_px(520.)).children((month_row, heatmap_grid)),
        );

        let readout = Text(move || {
            let idx = (selected.get().round() as usize).min(last_idx);
            labels[idx].clone()
        })
        .style(mono(13., 440, c.mid).margin_top(4.));

        #[cfg(all(feature = "native", not(feature = "web")))]
        let slider = (last_idx != 0).then(|| {
            view! {
                NativeSlider(
                    value:selected,
                    min:0.0,
                    max:last_idx.max(1) as f64,
                    step:1.0,
                    label:"Contributions by day",
                    tint:Some(c.blue),
                    on_change:move|n:f64|selected.set(n),
                    on_commit:move|n:f64|selected.set(n),
                    nv_style:TypedStyle::new().width_pct(100.).height_px(32.).margin_top(4.)
                )
            }
        });
        #[cfg(not(all(feature = "native", not(feature = "web"))))]
        let slider = None::<Node>;

        let stat_style = style(25., 565, c.ink)
            .letter_spacing(-25. * 0.043)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(20.).letter_spacing(-20. * 0.043)
            });
        let totals = node(wrap(12.).column_gap(36.).width_pct(100.).padding_top(16.)).children((
            node(col(3.)).children((
                text("Contributions", 13., 480, c.muted),
                Text(digits(year.count)).style(stat_style.clone()),
            )),
            node(col(3.)).children((
                text("Active days", 13., 480, c.muted),
                Text(year.active.to_string()).style(stat_style.clone()),
            )),
            node(col(3.)).children((
                text("Longest streak", 13., 480, c.muted),
                Text(format!(
                    "{} {}",
                    year.longest,
                    if year.longest == 1 { "day" } else { "days" }
                ))
                .style(stat_style),
            )),
        ));

        self.stat_card(
            self.card_top(Some("github"), "GitHub contributions", year_picker),
            node(col(0.).width_pct(100.)).children((
                calendar_scroll,
                readout,
                slider,
                node(col(0.).width_pct(100.).margin_top(16.)).child(line(c.line)),
                totals,
            )),
        )
    }

    fn personal_column(&self) -> Node {
        let data = &self.app.activity.personal;
        let big_style = style(42., 550, self.ink.ink)
            .line_height_ratio(1.15)
            .letter_spacing(-42. * 0.05)
            .margin_top(18.)
            .at_with(MediaQuery::compact(), |m| {
                m.font_size(34.).letter_spacing(-34. * 0.05)
            });
        let training = data.training.as_ref().map(|t| {
            let keys = (0..t.months.len())
                .map(|i| format!("{}-{:02}", t.from.year(), i + 1))
                .collect::<Vec<_>>();
            let labels = keys
                .iter()
                .zip(&t.months)
                .map(|(k, &n)| format!("{} · {} km", bucket(k), rounded(n, 1)))
                .collect();
            self.stat_card(
                self.card_top(
                    Some("activity"),
                    "Training",
                    self.small(t.from.year().to_string()),
                ),
                node(col(0.).width_pct(100.)).children((
                    Text(format!("{} km", rounded(t.kilometres, 1))).style(big_style),
                    node(col(0.).margin_top(6.))
                        .child(self.small(format!("{} activities", digits(t.activities)))),
                    self.bar_chart(
                        &keys,
                        &t.months,
                        labels,
                        "Monthly training distance",
                        80.,
                        self.ink.orange,
                    ),
                    node(col(0.).margin_top(14.))
                        .child(self.small(format!("Personal log · {}", range(t.from, t.through)))),
                )),
            )
        });
        node(col(16.).width_pct(100.)).children(training)
    }

    fn methodology_band(&self) -> Node {
        let ui = self.clone();
        let c = self.ink;
        let open = LocalSignal::new(false);
        let header = node(
            spread()
                .width_pct(100.)
                .padding_y(22.)
                .cursor(CursorKind::Pointer),
        )
        .aria(
            AriaProps::new()
                .role(AriaRole::Button)
                .label("How the numbers are counted".to_owned()),
        )
        .on_press(move |_| open.set(!open.peek()))
        .children((
            node(row(10.)).children((
                icon("info", 18., c.ink),
                text("How the numbers are counted", 15., 540, c.ink),
            )),
            Node::new()
                .style(move || {
                    ease_out(row(0.).transition_transform().duration_ms(180))
                        .rotate(if open.get() { 180. } else { 0. })
                })
                .child(icon("down", 18., c.muted)),
        ));
        let details = Match::new(
            move || open.get(),
            move |&is_open: &bool| {
                let c = ui.ink;
                is_open.then(|| {
                    let sections = ui
                        .app
                        .activity
                        .methodology()
                        .into_iter()
                        .map(|(title, paragraphs)| {
                            node(col(10.)).children((
                                text(title, 19., 590, c.ink),
                                paragraphs
                                    .into_iter()
                                    .map(|t| {
                                        Text(t).style(style(15., 425, c.mid).line_height_ratio(1.6))
                                    })
                                    .collect::<Vec<_>>(),
                            ))
                        })
                        .collect::<Vec<_>>();
                    node(col(20.).max_width_px(680.).padding_bottom(28.)).children(sections)
                })
            },
        );
        node(col(0.).width_pct(100.).margin_top(34.)).children((
            line(c.line),
            node(col(0.).width_pct(100.)).children((header, details)),
            line(c.line),
        ))
    }
}

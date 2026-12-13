//! Native controls use the same validated windows, labels and history series as the website.
use super::*;
use crate::activity::{history::METRICS, *};
use chrono::Datelike;
use nativeview::{
    tables::{
        layout_ext::{GridLine, GridSingleTrack, GridTrack, GridTrackUnit},
        media::MediaQuery,
        tables::{AlignSelf, BoxShadow, Display, TextAlign, WhiteSpace},
    },
    ui::NativeSlider,
    view::Match,
};
use nativeview_svg::SvgPicture;

type State = LocalSignal<Options>;

const MONO_FONT: &str = "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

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
                    style(15., 500, c.muted)
                        .transition_colors()
                        .duration_ms(150)
                        .on_group_hover_with(move |h| h.text_color(c.blue)),
                ),
            ),
        );

        let display_size = if self.compact() { 44. } else { 64. };
        let title_style = style(display_size, 590, c.ink)
            .line_height_ratio(1.04)
            .letter_spacing(-display_size * 0.055);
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

                let big_size = if ui.compact() { 34. } else { 42. };
                let time_card = ui.stat_card(
                    ui.card_top(Some("clock"), "Tracked time", ui.small("WakaTime")),
                    node(col(0.).width_pct(100.)).children((
                        Text(hours(w.seconds, true)).style(
                            style(big_size, 550, ui.ink.ink)
                                .line_height_ratio(1.15)
                                .letter_spacing(-big_size * 0.05)
                                .margin_top(18.),
                        ),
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
                let projects = ui.project_stats(w, state, s);
                let history = ui.history(state, s);
                let calendar = ui.calendar(state, s);

                let has_personal = a.personal.training.is_some() || a.personal.listening.is_some();
                let bottom = if has_personal {
                    let personal = ui.personal_column();
                    let bottom_grid = TypedStyle::new()
                        .display_grid()
                        .grid_cols(if ui.compact() {
                            grid_cols_n(1)
                        } else {
                            vec![
                                GridTrack::minmax_zero_fr(2.4),
                                GridTrack::minmax_zero_fr(1.),
                            ]
                        })
                        .gap(20.)
                        .width_pct(100.)
                        .align_items(FlexAlign::Stretch)
                        .at_with(MediaQuery::max_width(830), |m| m.grid_cols(grid_cols_n(1)));
                    any(node(bottom_grid).children((calendar, personal)))
                } else {
                    any(calendar)
                };

                node(col(20.).width_pct(100.))
                    .children((overview, row1, row2, projects, history, bottom))
            },
        );

        let methodology = self.methodology_band();

        node(col(0.).width_pct(100.)).children((crumb, header, data_views, methodology))
    }

    fn two_col_grid(&self) -> TypedStyle {
        TypedStyle::new()
            .display_grid()
            .grid_cols(grid_cols_n(if self.compact() { 1 } else { 2 }))
            .gap(20.)
            .width_pct(100.)
            .align_items(FlexAlign::Stretch)
            .at_with(MediaQuery::max_width(830), |m| m.grid_cols(grid_cols_n(1)))
    }

    fn stat_card(&self, header: Node, body: impl View + 'static) -> Node {
        let c = self.ink;
        let pad_x = if self.compact() { 18. } else { 28. };
        let pad_y = if self.compact() { 18. } else { 26. };
        node(
            col(0.)
                .width_pct(100.)
                .bg(c.card)
                .border(1., c.line)
                .border_radius(if self.compact() { 18. } else { 22. })
                .padding_xy(pad_x, pad_y),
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
        let mut s = row(0.)
            .padding_xy(
                if compact_card { 12. } else { 16. },
                if compact_card { 7. } else { 9. },
            )
            .border_radius(if compact_card { 8. } else { 9. })
            .cursor(CursorKind::Pointer)
            .group()
            .transition_all()
            .duration_ms(150)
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
        let mut label_style = style(font_size, 550, if active { c.ink } else { c.mid })
            .white_space(WhiteSpace::NoWrap)
            .transition_colors()
            .duration_ms(150);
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
            .grid_cols(grid_cols_n(if self.compact() { 2 } else { 4 }))
            .row_gap(18.)
            .column_gap(22.)
            .width_pct(100.)
            .at_with(MediaQuery::max_width(800), |m| {
                m.grid_cols(grid_cols_n(2)).column_gap(12.)
            });

        let primary_size = if self.compact() { 20. } else { 29. };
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
                Text(value).style(
                    style(primary_size, 550, c.ink)
                        .line_height_ratio(1.28)
                        .letter_spacing(-primary_size * 0.045),
                ),
            ))
        })
        .collect::<Vec<_>>();

        let part_size = if self.compact() { 16. } else { 19. };
        let part_items = PARTS
            .iter()
            .zip(w.usage)
            .map(|(&label, n)| {
                node(col(4.)).children((
                    text(label, 14., 480, c.muted),
                    Text(digits(n)).style(
                        style(part_size, 545, c.ink)
                            .line_height_ratio(1.35)
                            .letter_spacing(-part_size * 0.024),
                    ),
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

        let labels_for_readout = labels.clone();
        let readout = Text(move || {
            let idx = (selected.get().round() as usize).min(last);
            labels_for_readout[idx].clone()
        })
        .style(mono(13., 440, c.mid).margin_top(16.));

        let dense = values.len() > 50;
        let bar_radius = if dense { 1. } else { 3. };
        let values_owned = values.to_vec();
        let dim_tint = ColorRgba::rgba(tint.r, tint.g, tint.b, 95);
        let plot_bars = Match::new(
            move || (selected.get().round() as usize).min(last),
            move |&selected_idx: &usize| {
                let bars = values_owned
                    .iter()
                    .enumerate()
                    .map(|(i, &v)| {
                        let h = if v == 0. {
                            2.
                        } else {
                            ((v / max) * height as f64).max(3.) as f32
                        };
                        let bg = if v == 0. {
                            c.line
                        } else if i == selected_idx {
                            tint
                        } else {
                            dim_tint
                        };
                        node(
                            col(0.)
                                .flex_basis_pct(0.)
                                .flex_grow(1.)
                                .height_px(h)
                                .border_radius(bar_radius)
                                .cursor(CursorKind::Pointer)
                                .bg(bg),
                        )
                        .on_press(move |_| selected.set(i as f64))
                    })
                    .collect::<Vec<_>>();
                node(
                    row(if dense { 1. } else { 3. })
                        .height_px(height)
                        .width_pct(100.)
                        .align_items(FlexAlign::FlexEnd),
                )
                .children(bars)
            },
        );

        let plot =
            node(col(0.).width_pct(100.).margin_top(16.)).children((plot_bars, line(c.line)));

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
        let controls = self.segmented(
            &[("tokens", "Tokens"), ("time", "Time")],
            &s.metric,
            true,
            move |v| state.with_mut(|s| s.metric = v.into()),
        );
        let is_tokens = s.metric == "tokens";
        let data = if is_tokens { &w.tokens } else { &w.time };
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
            self.bar_chart(
                &keys,
                &values,
                labels,
                "Activity by date",
                180.,
                if is_tokens {
                    self.ink.blue
                } else {
                    self.ink.orange
                },
            ),
        )
    }

    fn project_stats(&self, w: &Window, state: State, s: &Options) -> Node {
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
        let row_grid = TypedStyle::new()
            .display_grid()
            .grid_cols(if self.compact() {
                narrow_cols.clone()
            } else {
                desktop_cols
            })
            .column_gap(12.)
            .width_pct(100.)
            .align_items(FlexAlign::Center)
            .at_with(MediaQuery::max_width(830), move |m| {
                m.grid_cols(narrow_cols)
            });

        let body = if data.is_empty() {
            any(node(col(0.).margin_top(20.))
                .child(self.small("No matching projects for this period.")))
        } else {
            let head_cell = |label: &str, right: bool| {
                let mut st = style(13., 470, c.muted).white_space(WhiteSpace::NoWrap);
                if right {
                    st = st.text_align(TextAlign::Right);
                }
                Text(label.to_owned()).style(st)
            };
            let vol_col_style = col(0.)
                .width_pct(100.)
                .at_with(MediaQuery::max_width(830), |m| m.display(Display::None));
            let table_head = node(row_grid.clone().padding_y(10.).margin_top(14.)).children((
                head_cell("Project", false),
                (!self.compact()).then(|| node(vol_col_style.clone())),
                head_cell("Tokens", true),
                head_cell("Calls", true),
                head_cell("Tracked", true),
            ));

            let rows = data
                .iter()
                .take(if s.all_projects { data.len() } else { 5 })
                .map(|r| {
                    let p = &self.app.activity.projects[r.id];
                    let mark = if let Some(img) = &p.image {
                        any(square(img, 24., 7.))
                    } else {
                        any(icon("book", 20., c.muted))
                    };
                    let arrow = node(
                        row(0.)
                            .transition_transform()
                            .duration_ms(180)
                            .on_group_hover_with(|h| h.translate(3., 0.)),
                    )
                    .child(icon("arrow", 16., c.muted));
                    let proj_link = self.go(
                        &p.name,
                        &p.route,
                        row(10.).group().min_width_px(0.),
                        (
                            mark,
                            Text(p.name.clone()).style(
                                style(15., 550, c.ink)
                                    .transition_colors()
                                    .duration_ms(160)
                                    .on_group_hover_with(move |h| h.text_color(c.blue)),
                            ),
                            arrow,
                        ),
                    );
                    let pct = (r.weight as f32 * 100. / max as f32).clamp(0., 100.);
                    let bar = (!self.compact()).then(|| {
                        node(vol_col_style.clone()).child(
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
                        )
                    });
                    let num_cell = |v: String| {
                        Text(v).style(
                            style(15., 480, c.ink)
                                .text_align(TextAlign::Right)
                                .white_space(WhiteSpace::NoWrap),
                        )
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
                        node(row_grid.clone().padding_y(14.)).children((
                            proj_link,
                            bar,
                            num_cell(tok),
                            num_cell(calls),
                            num_cell(tracked),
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
                    row(7.)
                        .min_height_px(40.)
                        .margin_top(6.)
                        .cursor(CursorKind::Pointer)
                        .align_self(AlignSelf::FlexStart)
                        .on_active_with(|a| a.scale_xy(0.96, 0.96)),
                )
                .aria(AriaProps::new().role(AriaRole::Button).label(label.clone()))
                .on_press(move |_| state.with_mut(|s| s.all_projects = !s.all_projects))
                .children((
                    text(label, 14., 550, c.blue),
                    node(
                        row(0.)
                            .transition_transform()
                            .duration_ms(180)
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

        let kpi_size = if self.compact() { 22. } else { 29. };
        let kpi_title = format!("{}{}", d.name[..1].to_uppercase(), &d.name[1..]);
        let peak_kpi = d.peak.filter(|&i| d.points[i].count > 0).map(|i| {
            let p = &d.points[i];
            node(col(5.)).children((
                text("Busiest full month", 14., 480, c.muted),
                node(row(6.).align_items(FlexAlign::Baseline)).children((
                    Text(bucket(&p.key)).style(
                        style(kpi_size, 550, c.ink)
                            .line_height_ratio(1.28)
                            .letter_spacing(-kpi_size * 0.045),
                    ),
                    text(format!("+{}", digits(p.count)), 16., 480, c.muted),
                )),
            ))
        });

        let kpis = node(wrap(20.).column_gap(40.).width_pct(100.).margin_top(20.)).children((
            node(col(5.)).children((
                text(kpi_title, 14., 480, c.muted),
                Text(digits(d.total)).style(
                    style(kpi_size, 550, c.ink)
                        .line_height_ratio(1.28)
                        .letter_spacing(-kpi_size * 0.045),
                ),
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
                Text(format!("+{}", digits(last_pt.count))).style(
                    style(kpi_size, 550, c.ink)
                        .line_height_ratio(1.28)
                        .letter_spacing(-kpi_size * 0.045),
                ),
            )),
            peak_kpi,
        ));

        let path = d.curve(960., 240.);
        let blue_hex = hex(c.blue);
        let line_hex = hex(c.line);
        let extra = path.partial.map_or_else(String::new, |part| {
            format!(r#"<path d="{part}" stroke-dasharray="3 4"/>"#)
        });
        let markup = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 240">
            <defs><linearGradient id="history-area" x1="0" x2="0" y1="0" y2="1">
                <stop stop-color="{blue_hex}" stop-opacity="0.17"/>
                <stop offset="1" stop-color="{blue_hex}" stop-opacity="0.015"/>
            </linearGradient></defs>
            <g stroke="{line_hex}" stroke-width="1" fill="none">
                <path d="M0 0H960 M0 60H960 M0 120H960 M0 180H960 M0 240H960"/>
            </g>
            <path d="{}" fill="url(#history-area)"/>
            <g stroke="{blue_hex}" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round">
                <path d="{}"/>{extra}
            </g>
            </svg>"##,
            path.area, path.line
        );

        let plot_h = if self.compact() { 160. } else { 220. };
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
                .height_px(plot_h)
                .justify_content(FlexJustify::SpaceBetween)
                .align_items(FlexAlign::FlexEnd),
        )
        .children(y_ticks);

        let graph = vector(
            SvgPicture::from_markup(&markup).expect("GitHub activity curve"),
            col(0.)
                .flex_grow(1.)
                .flex_shrink(1.)
                .flex_basis_pct(0.)
                .width_pct(100.)
                .height_px(plot_h)
                .overflow(Overflow::Hidden),
            None,
        );

        let x_ticks = d
            .labels()
            .into_iter()
            .map(|(_, label)| text(label, 12., 480, c.muted))
            .collect::<Vec<_>>();
        let x_axis =
            node(spread().width_pct(100.).padding_left(52.).margin_top(10.)).children(x_ticks);

        let labels: Vec<String> = d.points.iter().map(|p| p.label()).collect();
        let last_idx = labels.len().saturating_sub(1);
        let selected = LocalSignal::new(last_idx as f64);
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
        use std::fmt::Write;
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
                "#202023", "#363050", "#4d4087", "#7355bd", "#987bff", "#c1afff",
            ]
        } else {
            [
                "#f4f4f3", "#e3ddff", "#c9bbff", "#a38bfc", "#8061f0", "#5034bd",
            ]
        };

        let weeks = year.weeks.max(53);
        let max = year.days.iter().map(|e| e.1).max().unwrap_or(1).max(1);
        let mut body = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} 70">"#,
            10 * weeks
        );
        let mut months = vec![];
        let mut last_month_col = -4i32;
        let mut labels = vec![];
        for (i, &(day, n)) in year.days.iter().enumerate() {
            let cell = i + year.offset;
            let col_idx = cell / 7;
            let row_idx = cell % 7;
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
            let band = if n == 0 {
                0
            } else {
                ((5. * (n as f64).ln_1p() / (max as f64).ln_1p()).ceil() as usize).min(5)
            };
            let _ = write!(
                body,
                r##"<rect x="{}" y="{}" width="8" height="8" rx="1.8" fill="{}"/>"##,
                10 * col_idx,
                10 * row_idx,
                bands[band]
            );
            labels.push(format!(
                "{} · {} contribution{}",
                date(day),
                digits(n),
                if n == 1 { "" } else { "s" }
            ));
        }
        body.push_str("</svg>");

        let month_row = node(
            TypedStyle::new()
                .display_grid()
                .grid_cols(grid_cols_n(weeks as u16))
                .column_gap(3.)
                .width_pct(100.)
                .margin_top(18.)
                .margin_bottom(6.),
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

        let heatmap = vector(
            SvgPicture::from_markup(&body).unwrap(),
            col(0.)
                .width_pct(100.)
                .height_px(if self.compact() { 64. } else { 104. }),
            None,
        );

        let last_idx = labels.len().saturating_sub(1);
        let selected = LocalSignal::new(last_idx as f64);
        let readout = Text(move || {
            let idx = (selected.get().round() as usize).min(last_idx);
            labels[idx].clone()
        })
        .style(mono(13., 440, c.mid).margin_top(10.));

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

        let stat_size = if self.compact() { 20. } else { 25. };
        let totals = node(wrap(12.).column_gap(36.).width_pct(100.).padding_top(16.)).children((
            node(col(3.)).children((
                text("Contributions", 13., 480, c.muted),
                Text(digits(year.count))
                    .style(style(stat_size, 565, c.ink).letter_spacing(-stat_size * 0.043)),
            )),
            node(col(3.)).children((
                text("Active days", 13., 480, c.muted),
                Text(year.active.to_string())
                    .style(style(stat_size, 565, c.ink).letter_spacing(-stat_size * 0.043)),
            )),
            node(col(3.)).children((
                text("Longest streak", 13., 480, c.muted),
                Text(format!(
                    "{} {}",
                    year.longest,
                    if year.longest == 1 { "day" } else { "days" }
                ))
                .style(style(stat_size, 565, c.ink).letter_spacing(-stat_size * 0.043)),
            )),
        ));

        self.stat_card(
            self.card_top(Some("github"), "GitHub contributions", year_picker),
            node(col(0.).width_pct(100.)).children((
                month_row,
                heatmap,
                readout,
                slider,
                node(col(0.).width_pct(100.).margin_top(16.)).child(line(c.line)),
                totals,
            )),
        )
    }

    fn personal_column(&self) -> Node {
        let data = &self.app.activity.personal;
        let big_size = if self.compact() { 34. } else { 42. };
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
                    Text(format!("{} km", rounded(t.kilometres, 1))).style(
                        style(big_size, 550, self.ink.ink)
                            .line_height_ratio(1.15)
                            .letter_spacing(-big_size * 0.05)
                            .margin_top(18.),
                    ),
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
        let listening = data.listening.as_ref().map(|s| {
            self.stat_card(
                self.card_top(None, "Listening", node(col(0.))),
                node(col(0.).width_pct(100.)).children((
                    Text(format!("{} minutes", digits(s.minutes))).style(
                        style(big_size, 550, self.ink.ink)
                            .line_height_ratio(1.15)
                            .letter_spacing(-big_size * 0.05)
                            .margin_top(18.),
                    ),
                    node(col(0.).margin_top(6.))
                        .child(self.small(format!("Spotify Wrapped {}", s.year))),
                )),
            )
        });
        node(col(16.).width_pct(100.)).children((training, listening))
    }

    fn methodology_band(&self) -> Node {
        let ui = self.clone();
        let c = self.ink;
        let open = LocalSignal::new(false);
        let body = Match::new(
            move || open.get(),
            move |&is_open: &bool| {
                let c = ui.ink;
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
                .on_press(move |_| open.set(!is_open))
                .children((
                    node(row(10.)).children((
                        icon("info", 18., c.ink),
                        text("How the numbers are counted", 15., 540, c.ink),
                    )),
                    node(
                        row(0.)
                            .transition_transform()
                            .duration_ms(180)
                            .rotate(if is_open { 180. } else { 0. }),
                    )
                    .child(icon("down", 18., c.muted)),
                ));
                let details = is_open.then(|| {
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
                });
                node(col(0.).width_pct(100.)).children((header, details))
            },
        );
        node(col(0.).width_pct(100.).margin_top(34.)).children((line(c.line), body, line(c.line)))
    }
}

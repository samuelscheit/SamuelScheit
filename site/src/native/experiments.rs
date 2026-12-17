use super::*;
use crate::{
    article::{DISTRICTS, totals},
    demos::*,
};
use nativeview::{
    abi::Dimension,
    tables::{
        layout_ext::{GridSingleTrack, GridTrack, GridTrackUnit},
        media::MediaQuery,
        paint::GradientStop,
        tables::{PointerEvents, TextAlign},
    },
    ui::{Input, NativeSlider},
    view::Match,
};

const MONO: &str =
    "\"Geist Mono\", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

fn grid_repeat(n: u16) -> Vec<GridTrack> {
    vec![GridTrack::Repeat(
        n,
        GridSingleTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
    )]
}

impl Ui {
    pub fn fact(&self, k: &str, v: &str) -> Node {
        node(spread().width_pct(100.))
            .children((self.small(k.to_owned()), text(v, 15., 590, self.ink.ink)))
    }

    pub fn bar(&self, f: f64, color: Color) -> Node {
        let width = (100. * f.clamp(0., 1.)) as f32;
        node(
            col(0.)
                .width_pct(100.)
                .height_px(7.)
                .border_radius(4.)
                .bg(self.ink.surface),
        )
        .child(node(
            col(0.)
                .width_pct(width)
                .height_px(7.)
                .border_radius(4.)
                .bg(color),
        ))
    }

    fn sized_bar(&self, f: f64, height: f32, radius: f32, track: Color, fill: Color) -> Node {
        let width = (100. * f.clamp(0., 1.)) as f32;
        node(
            col(0.)
                .width_pct(100.)
                .height_px(height)
                .border_radius(radius)
                .overflow_clip()
                .bg(track),
        )
        .child(node(
            col(0.)
                .width_pct(width)
                .height_px(height)
                .border_radius(radius)
                .bg(fill),
        ))
    }

    fn experiment_shell(&self) -> TypedStyle {
        col(18.)
            .width_pct(100.)
            .padding(26.)
            .at_with(MediaQuery::compact(), |m| m.padding(18.))
            .border(1., self.ink.line)
            .border_radius(20.)
            .bg(self.ink.surface)
            .margin_y(8.)
    }

    fn experiment_title(&self, t: &str) -> TextView {
        Text(t.to_owned()).style(
            style(20., 595, self.ink.ink)
                .letter_spacing(-20. * 0.036)
                .line_height_ratio(1.28),
        )
    }

    fn experiment_caption(&self, caption: &str) -> Node {
        node(col(12.).width_pct(100.).padding_top(4.)).children((
            line(self.ink.line),
            Text(caption.to_owned()).style(style(13., 450, self.ink.muted).line_height_ratio(1.48)),
        ))
    }

    fn choice_button(&self, label: &str, active: bool, action: impl Fn() + 'static) -> Node {
        let c = self.ink;
        let mut s = row(0.)
            .padding_xy(14., 8.)
            .min_height_px(39.)
            .border_radius(9.)
            .border(1., if active { c.ink } else { c.line })
            .bg(if active { c.ink } else { c.paper })
            .transition_all()
            .duration_ms(160)
            .ease_cubic_bezier(0.2, 0., 0., 1.)
            .on_active_with(|a| a.scale_xy(0.97, 0.97));
        if !active {
            s = s.on_hover_with(move |h| h.bg(c.surface).border_color(c.mid));
        }
        tap(
            label,
            s,
            text(label, 14., 520, if active { c.paper } else { c.ink }),
            action,
        )
    }

    pub fn demo(&self, key: &str) -> AnyView {
        if let Some(e) = example(key) {
            return any(self.example(e));
        }
        let c = self.ink;
        match key {
            "spacebar" | "respond" => {
                let (steps, caption) = sequence(key);
                let items = steps
                    .into_iter()
                    .enumerate()
                    .map(|(i, (step_title, copy))| {
                        node(col(6.)).children((
                            Text(format!("0{}", i + 1))
                                .style(style(13., 500, c.blue).font_family(MONO).margin_bottom(2.)),
                            text(step_title, 17., 600, c.ink),
                            Text(copy).style(style(15., 440, c.mid).line_height_ratio(1.42)),
                        ))
                    })
                    .collect::<Vec<_>>();
                let grid = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(grid_repeat(3))
                        .gap(22.)
                        .width_pct(100.)
                        .at_with(MediaQuery::max_width(610), |m| {
                            m.grid_cols(grid_repeat(1)).gap(18.)
                        }),
                )
                .children(items);
                any(node(self.experiment_shell())
                    .children((grid, self.experiment_caption(caption))))
            }
            "tenorm" => {
                let header = node(
                    spread()
                        .width_pct(100.)
                        .padding_y(15.)
                        .flex_wrap(FlexWrap::Wrap),
                )
                .children((
                    text("German Federal Court of Justice", 14., 580, c.ink),
                    text("V ZR 8/19 · 18 September 2020", 14., 450, c.muted),
                ));
                let claims = CLAIMS
                    .into_iter()
                    .map(|(symbol, claim, result, reason)| {
                        let body = node(col(6.).flex_grow(1.).flex_shrink(1.)).children((
                            Text(claim).style(style(18., 620, c.ink).line_height_ratio(1.4)),
                            node(wrap(5.)).children((
                                text(format!("{result}."), 16., 630, c.ink),
                                Text(reason).style(style(16., 440, c.mid).line_height_ratio(1.55)),
                            )),
                            (symbol == "document").then(|| {
                                self.link(
                                    "\u{a7} 952",
                                    "https://www.gesetze-im-internet.de/bgb/__952.html",
                                )
                            }),
                        ));
                        let row_node = node(
                            row(16.)
                                .align_items(FlexAlign::FlexStart)
                                .padding_y(20.)
                                .width_pct(100.),
                        )
                        .children((
                            node(col(0.).padding_top(2.)).child(icon(symbol, 22., c.blue)),
                            body,
                        ));
                        node(col(0.).width_pct(100.)).children((line(c.line), row_node))
                    })
                    .collect::<Vec<_>>();
                any(node(col(0.).width_pct(100.).margin_y(12.)).children((
                    line(c.ink),
                    header,
                    claims,
                    line(c.ink),
                )))
            }
            "context" => {
                let shares = SHARES
                    .into_iter()
                    .enumerate()
                    .map(|(i, (k, v))| {
                        let fill = if i == 0 { rgb(0xff864f) } else { rgb(0x4a5aff) };
                        node(col(9.).width_pct(100.)).children((
                            node(spread().width_pct(100.)).children((
                                text(k, 15., 550, c.ink),
                                Text(format!("{v}%")).style(
                                    style(14., 550, c.ink)
                                        .font_family(MONO)
                                        .text_align(TextAlign::Right),
                                ),
                            )),
                            self.sized_bar(v / 100., 25., 4., c.surface, fill),
                        ))
                    })
                    .collect::<Vec<_>>();
                any(node(col(0.).width_pct(100.).margin_y(12.)).children((
                    line(c.line),
                    node(col(18.).padding_y(24.).width_pct(100.)).children((
                        text(CONTEXT_TITLE, 20., 610, c.ink),
                        node(col(16.).width_pct(100.)).children(shares),
                        Text(CONTEXT_NOTE).style(style(13., 450, c.muted).line_height_ratio(1.48)),
                    )),
                    line(c.line),
                )))
            }
            "prediction" => {
                let num_style = |color: Color| {
                    style(34., 560, color)
                        .letter_spacing(-34. * 0.055)
                        .at_with(MediaQuery::compact(), |m| {
                            m.font_size(25.).letter_spacing(-25. * 0.055)
                        })
                };
                let row0 = node(spread().width_pct(100.).flex_wrap(FlexWrap::Wrap)).children((
                    Text(FORECAST[0].0)
                        .style(style(16., 450, rgb(0xf0ebff)).line_height_ratio(1.35)),
                    Text(FORECAST[0].1).style(num_style(rgb(0xfffcfa))),
                ));
                let track = node(
                    col(0.)
                        .position_relative()
                        .width_pct(100.)
                        .height_px(36.)
                        .at_with(MediaQuery::compact(), |m| m.height_px(28.))
                        .border_radius(7.)
                        .overflow_clip()
                        .bg(rgb(0x8274fe))
                        .linear_gradient(
                            90.,
                            [
                                GradientStop::new(0.0, rgb(0x8274fe)),
                                GradientStop::new(0.75, rgb(0x9387ff)),
                                GradientStop::new(0.75, rgb(0xffbe76)),
                                GradientStop::new(1.0, rgb(0xffbe76)),
                            ],
                        ),
                )
                .child(node(
                    col(0.)
                        .position_absolute()
                        .inset_top_px(0.)
                        .inset_right_px(0.)
                        .inset_bottom_px(0.)
                        .inset_left_px(0.)
                        .pointer_events(PointerEvents::None)
                        .pattern_stripes(90., 16., 2., rgb(0x201b31)),
                ));
                let row1 = node(spread().width_pct(100.).flex_wrap(FlexWrap::Wrap)).children((
                    Text(FORECAST[1].0)
                        .style(style(16., 450, rgb(0xf0ebff)).line_height_ratio(1.35)),
                    Text(FORECAST[1].1).style(num_style(rgb(0xffbe76))),
                ));
                any(node(
                    col(18.)
                        .width_pct(100.)
                        .margin_y(12.)
                        .padding(30.)
                        .at_with(MediaQuery::compact(), |m| m.padding(20.))
                        .border_radius(20.)
                        .bg(rgb(0x201b31)),
                )
                .children((
                    row0,
                    track,
                    row1,
                    node(col(10.).padding_top(6.).width_pct(100.)).children((
                        line(rgba(0xffffff, 48)),
                        text(FORECAST_NOTE, 13., 450, rgb(0xc6bedd)),
                    )),
                )))
            }
            "quality" | "budget" => {
                let cards = trials(key)
                    .iter()
                    .map(|t| {
                        let commit_href = format!(
                            "https://github.com/samuelscheit/pi-harness/commit/{}",
                            t.commit
                        );
                        let commit_link = self.go(
                            &t.commit[..7],
                            &commit_href,
                            row(4.),
                            (
                                Text(t.commit[..7].to_owned())
                                    .style(style(13., 480, c.blue).font_family(MONO)),
                                icon("external", 14., c.blue),
                            ),
                        );
                        let head = node(spread().width_pct(100.).flex_wrap(FlexWrap::Wrap))
                            .children((text(&t.name, 20., 610, c.ink), commit_link));
                        let measures = t
                            .measures
                            .iter()
                            .map(|m| {
                                let rows = t
                                    .labels
                                    .iter()
                                    .zip(m.values)
                                    .enumerate()
                                    .map(|(i, (label, v))| {
                                        let fill =
                                            if i == 0 { rgb(0xa7abbe) } else { rgb(0x4a5aff) };
                                        node(
                                            TypedStyle::new()
                                                .display_grid()
                                                .grid_cols(vec![
                                                    GridTrack::Px(132.),
                                                    GridTrack::Fr(1.),
                                                    GridTrack::Px(66.),
                                                ])
                                                .gap(14.)
                                                .align_items(FlexAlign::Center)
                                                .width_pct(100.)
                                                .at_with(MediaQuery::max_width(600), |s| {
                                                    s.grid_cols(vec![
                                                        GridTrack::Fr(1.),
                                                        GridTrack::Auto,
                                                    ])
                                                    .gap(8.)
                                                }),
                                        )
                                        .children((
                                            text(label, 14., 440, c.mid),
                                            self.sized_bar(v / m.max, 17., 4., c.surface, fill),
                                            Text(m.value(v)).style(
                                                style(14., 550, c.ink)
                                                    .font_family(MONO)
                                                    .text_align(TextAlign::Right),
                                            ),
                                        ))
                                    })
                                    .collect::<Vec<_>>();
                                node(col(9.).width_pct(100.))
                                    .children((text(&m.title, 15., 550, c.ink), rows))
                            })
                            .collect::<Vec<_>>();
                        node(col(0.).width_pct(100.).margin_y(12.)).children((
                            line(c.line),
                            node(col(18.).padding_y(24.).width_pct(100.)).children((
                                head,
                                node(col(18.).width_pct(100.)).children(measures),
                                Text(t.result.clone())
                                    .style(style(15., 440, c.mid).line_height_ratio(1.48)),
                            )),
                            line(c.line),
                        ))
                    })
                    .collect::<Vec<_>>();
                any(node(col(12.).width_pct(100.)).children(cards))
            }
            "totals" => {
                let (parties, total) = totals();
                let header = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(vec![GridTrack::Fr(1.), GridTrack::Px(120.)])
                        .gap(12.)
                        .width_pct(100.)
                        .padding_xy(15., 11.)
                        .bg(c.surface)
                        .position_sticky()
                        .inset_top_px(0.)
                        .z_index(1),
                )
                .children((
                    text("Partei", 14., 600, c.ink),
                    Text("Differenz").style(style(14., 600, c.ink).text_align(TextAlign::Right)),
                ));
                let body = parties
                    .into_iter()
                    .map(|(k, n)| {
                        let r = node(
                            TypedStyle::new()
                                .display_grid()
                                .grid_cols(vec![GridTrack::Fr(1.), GridTrack::Px(120.)])
                                .gap(12.)
                                .width_pct(100.)
                                .padding_xy(15., 11.)
                                .transition_colors()
                                .duration_ms(120)
                                .on_hover_with(move |h| h.bg(c.surface)),
                        )
                        .children((
                            text(k, 14., 450, c.ink),
                            Text(format!("{n:+}")).style(
                                style(14., 480, c.ink)
                                    .font_family(MONO)
                                    .text_align(TextAlign::Right),
                            ),
                        ));
                        node(col(0.).width_pct(100.)).children((r, line(c.line)))
                    })
                    .collect::<Vec<_>>();
                let footer = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(vec![GridTrack::Fr(1.), GridTrack::Px(120.)])
                        .gap(12.)
                        .width_pct(100.)
                        .padding_xy(15., 11.)
                        .bg(c.surface),
                )
                .children((
                    text("Gesamt", 14., 600, c.ink),
                    Text(total.to_string()).style(
                        style(14., 600, c.ink)
                            .font_family(MONO)
                            .text_align(TextAlign::Right),
                    ),
                ));
                let table = node(
                    col(0.)
                        .width_pct(100.)
                        .max_height_px(520.)
                        .overflow_y(Overflow::Auto)
                        .overflow_x(Overflow::Auto)
                        .border(1., c.line)
                        .border_radius(12.)
                        .bg(c.paper),
                )
                .children((header, line(c.line), body, footer));
                any(node(col(12.).width_pct(100.).margin_y(12.))
                    .children((self.section_title("Gesamtdifferenzen nach Partei"), table)))
            }
            "election" => any(self.districts()),
            _ => panic!("missing native example {key}"),
        }
    }

    fn example(&self, e: &'static Experiment) -> Node {
        let state = LocalSignal::new(e.initial);
        let ui = self.clone();
        let c = self.ink;
        let controls = match e.control {
            Control::Choices(_, values) => any(Match::new(
                move || state.get() as usize,
                move |&current: &usize| {
                    let options = values
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            ui.choice_button(v, i == current, move || state.set(i as f64))
                        })
                        .collect::<Vec<_>>();
                    node(wrap(6.)).children(options)
                },
            )),
            Control::Range {
                label,
                aria,
                min,
                max,
                step,
            } => {
                let readout = Text(move || e.evaluate(state.get()).readout)
                    .style(style(14., 540, c.blue).font_family(MONO));
                let head = node(spread().width_pct(100.))
                    .children((text(label, 15., 500, c.ink), readout));
                let slider = view! {NativeSlider(
                    test_id:e.id,value:state,min:min,max:max,step:step,label:aria,tint:Some(c.blue),
                    on_change:move|n:f64|state.set(n),on_commit:move|n:f64|state.set(n),
                    nv_style:TypedStyle::new().width_pct(100.).height_px(36.)
                )};
                any(node(col(6.).width_pct(100.)).children((head, slider)))
            }
        };
        let ui = self.clone();
        let result = Match::new(
            move || state.get(),
            move |v: &f64| ui.render_experiment_body(e, *v),
        );
        let footer = if e.id == "frames" {
            None
        } else {
            Some(self.experiment_caption(e.caption))
        };
        node(self.experiment_shell())
            .test_id(format!("example-{}", e.id))
            .children((self.experiment_title(e.title), controls, result, footer))
    }

    fn render_experiment_body(&self, e: &'static Experiment, v: f64) -> Node {
        let c = self.ink;
        let r = e.evaluate(v);
        match e.id {
            "match" => {
                let num_style = style(34., 590, rgb(0xffffff))
                    .line_height_ratio(1.1)
                    .letter_spacing(-34. * 0.044)
                    .at_with(MediaQuery::compact(), |m| {
                        m.font_size(22.).letter_spacing(-22. * 0.044)
                    });
                let cells = r
                    .rows
                    .iter()
                    .map(|row| {
                        node(col(7.)).children((
                            text(row.label, 13., 480, rgb(0xe1d6fa)),
                            Text(row.value.clone()).style(num_style.clone()),
                        ))
                    })
                    .collect::<Vec<_>>();
                let scorecard = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(grid_repeat(3))
                        .gap(12.)
                        .width_pct(100.)
                        .padding(26.)
                        .at_with(MediaQuery::compact(), |m| m.padding(16.))
                        .border_radius(14.)
                        .bg(rgb(0x241043))
                        .linear_gradient(
                            130.,
                            [
                                GradientStop::new(0.05, rgb(0x241043)),
                                GradientStop::new(1.0, rgb(0x511698)),
                            ],
                        ),
                )
                .children(cells);
                let note = (!r.note.is_empty())
                    .then(|| Text(r.note).style(style(15., 440, c.mid).line_height_ratio(1.46)));
                node(col(14.).width_pct(100.)).children((scorecard, note))
            }
            "birthday" => {
                let lines = r
                    .rows
                    .iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let fill = if i == 0 { c.blue } else { c.orange };
                        node(col(7.).width_pct(100.)).children((
                            node(spread().width_pct(100.)).children((
                                text(row.label, 15., 480, c.ink),
                                Text(row.value.clone())
                                    .style(style(14., 500, c.ink).font_family(MONO)),
                            )),
                            self.sized_bar(row.fraction.unwrap_or(0.), 14., 4., c.line, fill),
                        ))
                    })
                    .collect::<Vec<_>>();
                let note = (!r.note.is_empty())
                    .then(|| Text(r.note).style(style(15., 440, c.mid).line_height_ratio(1.46)));
                node(col(14.).width_pct(100.)).children((node(col(12.)).children(lines), note))
            }
            "bench" => {
                let muted_bar = ColorRgba::rgba(c.ink.r, c.ink.g, c.ink.b, 115);
                let rows = r
                    .rows
                    .iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let fill = if i == 0 { c.blue } else { muted_bar };
                        node(
                            TypedStyle::new()
                                .display_grid()
                                .grid_cols(vec![
                                    GridTrack::Px(78.),
                                    GridTrack::Fr(1.),
                                    GridTrack::Px(85.),
                                ])
                                .at_with(MediaQuery::compact(), |m| {
                                    m.grid_cols(vec![
                                        GridTrack::Px(64.),
                                        GridTrack::Fr(1.),
                                        GridTrack::Px(68.),
                                    ])
                                })
                                .gap(12.)
                                .align_items(FlexAlign::Center)
                                .width_pct(100.),
                        )
                        .children((
                            responsive_text(row.label, 15., 13., 480, c.ink),
                            self.sized_bar(
                                row.fraction.unwrap_or(0.),
                                16.,
                                3.,
                                ColorRgba::TRANSPARENT,
                                fill,
                            ),
                            Text(row.value.clone()).style(
                                responsive_style(13., 12., 500, c.ink)
                                    .font_family(MONO)
                                    .text_align(TextAlign::Right),
                            ),
                        ))
                    })
                    .collect::<Vec<_>>();
                node(col(14.).width_pct(100.)).children(rows)
            }
            "motion" => {
                let clamped = v.clamp(0., 4.);
                let prepared_pct = (clamped.min(2.) / 5. * 100.) as f32;
                let dest_pct = ((1. + clamped) / 5. * 100.).clamp(0., 99.5) as f32;
                let visible = node(
                    col(0.)
                        .position_absolute()
                        .inset_top_px(0.)
                        .inset_bottom_px(0.)
                        .inset_left_px(0.)
                        .width_pct(20.)
                        .bg(rgb(0x355aff))
                        .border_radius(6.),
                );
                let prepared = node(
                    col(0.)
                        .position_absolute()
                        .inset_top_px(0.)
                        .inset_bottom_px(0.)
                        .inset_left(Dimension::Percent(20.))
                        .width_pct(prepared_pct)
                        .bg(rgb(0xbfccff)),
                );
                let marker = node(
                    col(0.)
                        .position_absolute()
                        .inset_top_px(-5.)
                        .inset_left(Dimension::Percent(dest_pct))
                        .width_px(3.)
                        .height_px(55.)
                        .bg(rgb(0xea5a24))
                        .z_index(1),
                );
                let ticks = (1..20)
                    .map(|i| {
                        node(
                            col(0.)
                                .position_absolute()
                                .inset_top_px(0.)
                                .inset_bottom_px(0.)
                                .inset_left(Dimension::Percent(i as f32 * 5.))
                                .width_px(1.)
                                .bg(c.line)
                                .pointer_events(PointerEvents::None),
                        )
                    })
                    .collect::<Vec<_>>();
                let track = node(
                    col(0.)
                        .position_relative()
                        .width_pct(100.)
                        .height_px(45.)
                        .border_radius(7.)
                        .border(1., c.line)
                        .bg(c.paper)
                        .margin_y(6.),
                )
                .children((visible, prepared, ticks, marker));
                let swatch = |color: Color, label: &str| {
                    node(row(6.)).children((
                        node(
                            col(0.)
                                .width_px(10.)
                                .height_px(10.)
                                .border_radius(3.)
                                .bg(color),
                        ),
                        text(label, 12., 480, c.mid),
                    ))
                };
                let legend = node(wrap(18.)).children((
                    swatch(rgb(0x355aff), "Visible"),
                    swatch(rgb(0xbfccff), "Prepare next"),
                    swatch(rgb(0xea5a24), "Predicted stop"),
                ));
                let note = (!r.note.is_empty())
                    .then(|| Text(r.note).style(style(15., 440, c.mid).line_height_ratio(1.46)));
                node(col(12.).width_pct(100.)).children((track, legend, note))
            }
            "frames" => {
                let stalled = v.round() as usize == 0;
                let timestamps = (44..48)
                    .map(|frame| {
                        let highlight = frame == 45;
                        node(col(2.).align_items(FlexAlign::Center)).children((
                            text(format!("Frame {frame}"), 12., 490, c.muted),
                            Text(format!("{:.3} s", frame as f64 / 30.)).style(
                                responsive_style(
                                    13.,
                                    11.,
                                    if highlight { 640 } else { 490 },
                                    if highlight { c.blue } else { c.ink },
                                )
                                .font_family(MONO)
                                .text_align(TextAlign::Center),
                            ),
                        ))
                    })
                    .collect::<Vec<_>>();
                let ts_grid = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(grid_repeat(4))
                        .gap(8.)
                        .width_pct(100.),
                )
                .children(timestamps);
                let word_pill = |word: &str, active: bool| {
                    let s = row(0.).padding_xy(5., 2.).border_radius(5.).bg(if active {
                        rgb(0xffdd6b)
                    } else {
                        ColorRgba::TRANSPARENT
                    });
                    node(s).child(responsive_text(
                        word,
                        17.,
                        13.,
                        620,
                        if active { rgb(0x211b45) } else { rgb(0xffffff) },
                    ))
                };
                let strips = r
                    .rows
                    .iter()
                    .enumerate()
                    .map(|(strip_idx, strip)| {
                        let stills = (44..48)
                            .map(|frame| {
                                let get_active = frame == 44
                                    || (strip_idx == 0 && stalled && (45..47).contains(&frame));
                                let ready_active = !get_active;
                                node(
                                    row(4.)
                                        .min_height_px(84.)
                                        .at_with(MediaQuery::compact(), |m| m.min_height_px(72.))
                                        .border_radius(9.)
                                        .justify_content(FlexJustify::Center)
                                        .align_items(FlexAlign::Center)
                                        .flex_wrap(FlexWrap::Wrap)
                                        .bg(rgb(0x29255c))
                                        .linear_gradient(
                                            145.,
                                            [
                                                GradientStop::new(0.0, rgb(0x29255c)),
                                                GradientStop::new(1.0, rgb(0x5243b9)),
                                            ],
                                        ),
                                )
                                .children((
                                    word_pill("Get", get_active),
                                    word_pill("ready", ready_active),
                                ))
                            })
                            .collect::<Vec<_>>();
                        let strip_grid = node(
                            TypedStyle::new()
                                .display_grid()
                                .grid_cols(grid_repeat(4))
                                .gap(8.)
                                .width_pct(100.),
                        )
                        .children(stills);
                        node(col(7.).width_pct(100.))
                            .children((text(strip.label, 14., 575, c.ink), strip_grid))
                    })
                    .collect::<Vec<_>>();
                let caption = node(col(8.).width_pct(100.).padding_top(6.)).children((
                    line(c.line),
                    Text(r.note).style(style(15., 450, c.mid).line_height_ratio(1.48)),
                    text(e.caption, 13., 450, c.muted),
                ));
                node(col(16.).width_pct(100.)).children((ts_grid, strips, caption))
            }
            "tiles" => {
                let zoom = v.round().clamp(0., 11.) as u32;
                let cells = (1_u32 << zoom).min(24) as f32;
                let spacing = (180. / cells).max(7.5);
                let figure = node(
                    col(0.)
                        .position_relative()
                        .width_pct(100.)
                        .aspect_ratio(1.0)
                        .border_radius(9.)
                        .overflow_clip()
                        .bg(rgb(0x5d4ce8))
                        .linear_gradient(
                            135.,
                            [
                                GradientStop::new(0.0, rgb(0xffc658)),
                                GradientStop::new(0.45, rgb(0xed65a6)),
                                GradientStop::new(1.0, rgb(0x5d4ce8)),
                            ],
                        ),
                )
                .child(node(
                    col(0.)
                        .position_absolute()
                        .inset_top_px(0.)
                        .inset_right_px(0.)
                        .inset_bottom_px(0.)
                        .inset_left_px(0.)
                        .pointer_events(PointerEvents::None)
                        .pattern_grid(spacing, 1., rgba(0xffffff, 150)),
                ));
                let stats = r
                    .rows
                    .iter()
                    .map(|row| {
                        node(col(2.)).children((
                            responsive_text(&row.value, 24., 20., 570, c.ink),
                            text(row.label, 14., 450, c.muted),
                        ))
                    })
                    .collect::<Vec<_>>();
                let pyramid = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(vec![GridTrack::Fr(1.), GridTrack::Fr(1.15)])
                        .gap(24.)
                        .align_items(FlexAlign::Center)
                        .width_pct(100.)
                        .at_with(MediaQuery::max_width(610), |s| {
                            s.grid_cols(grid_repeat(1)).gap(14.)
                        }),
                )
                .children((figure, node(col(14.)).children(stats)));
                let note = (!r.note.is_empty())
                    .then(|| Text(r.note).style(style(15., 440, c.mid).line_height_ratio(1.46)));
                node(col(14.).width_pct(100.)).children((pyramid, note))
            }
            "dispatch" => {
                let idx = v.round().clamp(0., 2.) as usize;
                let counts = [FILES[idx] as usize, 1usize];
                let rows = r
                    .rows
                    .iter()
                    .zip(counts)
                    .enumerate()
                    .map(|(i, (row, n))| {
                        let bubble_color = if i == 0 { rgb(0xeb6135) } else { c.blue };
                        let bubbles = (0..n)
                            .map(|_| icon("bubble", 18., bubble_color))
                            .collect::<Vec<_>>();
                        let grid = node(
                            TypedStyle::new()
                                .display_grid()
                                .grid_cols(grid_repeat(20))
                                .gap(4.)
                                .width_pct(100.)
                                .at_with(MediaQuery::max_width(610), |s| {
                                    s.grid_cols(grid_repeat(10))
                                }),
                        )
                        .children(bubbles);
                        node(col(8.).width_pct(100.)).children((
                            node(spread().width_pct(100.)).children((
                                text(row.label, 15., 480, c.ink),
                                text(&row.value, 15., 580, c.ink),
                            )),
                            grid,
                        ))
                    })
                    .collect::<Vec<_>>();
                let note = (!r.note.is_empty())
                    .then(|| Text(r.note).style(style(15., 440, c.mid).line_height_ratio(1.46)));
                node(col(16.).width_pct(100.)).children((rows, note))
            }
            _ => {
                let metrics = r
                    .rows
                    .iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let band = row
                            .fraction
                            .map(|f| self.bar(f, if i == 0 { c.blue } else { c.orange }));
                        node(col(6.)).children((self.fact(row.label, &row.value), band))
                    })
                    .collect::<Vec<_>>();
                let note = (!r.note.is_empty()).then(|| self.body(r.note));
                node(col(12.)).children((metrics, note))
            }
        }
    }

    fn districts(&self) -> Node {
        let c = self.ink;
        let state = LocalSignal::new((String::new(), 0usize));
        let input = view! { Input(
            test_id:"district",placeholder:"Wahlkreis oder Partei suchen",accessibility_label:"Wahlkreis oder Partei suchen",
            value:move||state.with(|v|v.0.clone()),on_change:move|q:String|state.set((q,0)),
            nv_style:TypedStyle::new()
                .width_pct(100.)
                .max_width_px(356.)
                .bg(c.paper)
                .border(1., c.line)
                .border_radius(10.)
                .padding_xy(14., 10.)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_hover_with(move |h| h.border_color(c.mid))
                .on_focus_within_with(move |f| f.border_color(c.blue))
        )};
        let ui = self.clone();
        let results = Match::new(
            move || state.get(),
            move |(q, start): &(String, usize)| {
                const SIZE: usize = 20;
                let q = normalized(q);
                let rows = DISTRICTS
                    .iter()
                    .filter(|row| {
                        let label = normalized(&format!("{} {}", row.wahlkreis, row.partei));
                        q.split_whitespace().all(|term| label.contains(term))
                    })
                    .collect::<Vec<_>>();
                let total = rows.len();
                let hi = (start + SIZE).min(total);
                let status = if total == 0 {
                    "Keine Einträge".to_string()
                } else {
                    format!("{}–{hi} von {total} Einträgen", start + 1)
                };
                let cols = vec![
                    GridTrack::Fr(1.6),
                    GridTrack::Fr(1.0),
                    GridTrack::Px(82.),
                    GridTrack::Px(86.),
                    GridTrack::Px(74.),
                ];
                let header = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(cols.clone())
                        .gap(10.)
                        .width_pct(100.)
                        .padding_xy(14., 11.)
                        .bg(ui.ink.surface)
                        .position_sticky()
                        .inset_top_px(0.)
                        .z_index(1),
                )
                .children((
                    text("Wahlkreis", 13., 600, ui.ink.ink),
                    text("Partei", 13., 600, ui.ink.ink),
                    Text("Bund").style(style(13., 600, ui.ink.ink).text_align(TextAlign::Right)),
                    Text("Kreis").style(style(13., 600, ui.ink.ink).text_align(TextAlign::Right)),
                    Text("Diff").style(style(13., 600, ui.ink.ink).text_align(TextAlign::Right)),
                ));
                let table_rows = rows[*start..hi]
                    .iter()
                    .map(|r| {
                        let surface = ui.ink.surface;
                        let row_node = node(
                            TypedStyle::new()
                                .display_grid()
                                .grid_cols(cols.clone())
                                .gap(10.)
                                .align_items(FlexAlign::Center)
                                .width_pct(100.)
                                .padding_xy(14., 10.)
                                .transition_colors()
                                .duration_ms(120)
                                .on_hover_with(move |h| h.bg(surface)),
                        )
                        .children((
                            text(&r.wahlkreis, 13.5, 480, ui.ink.ink),
                            text(&r.partei, 13.5, 450, ui.ink.mid),
                            ui.go(
                                &format!("Bund {}", r.federal),
                                &r.url(),
                                row(0.).justify_content(FlexJustify::FlexEnd),
                                Text(r.federal.to_string()).style(
                                    style(13., 480, ui.ink.blue)
                                        .font_family(MONO)
                                        .text_align(TextAlign::Right),
                                ),
                            ),
                            ui.go(
                                &format!("Wahlkreis {}", r.district),
                                &r.wahlkreis_source,
                                row(0.).justify_content(FlexJustify::FlexEnd),
                                Text(r.district.to_string()).style(
                                    style(13., 480, ui.ink.blue)
                                        .font_family(MONO)
                                        .text_align(TextAlign::Right),
                                ),
                            ),
                            Text(format!("{:+}", r.diff)).style(
                                style(13., 550, ui.ink.ink)
                                    .font_family(MONO)
                                    .text_align(TextAlign::Right),
                            ),
                        ));
                        node(col(0.).width_pct(100.)).children((row_node, line(ui.ink.line)))
                    })
                    .collect::<Vec<_>>();
                let table = node(
                    col(0.)
                        .width_pct(100.)
                        .max_height_px(520.)
                        .overflow_y(Overflow::Auto)
                        .overflow_x(Overflow::Auto)
                        .border(1., ui.ink.line)
                        .border_radius(12.)
                        .bg(ui.ink.paper),
                )
                .children((header, line(ui.ink.line), table_rows));
                let nav = node(spread().width_pct(100.)).children((
                    (*start > 0).then(|| {
                        ui.choice_button("Zurück", false, move || {
                            state.with_mut(|s| s.1 = s.1.saturating_sub(SIZE))
                        })
                    }),
                    (hi < total).then(|| {
                        ui.choice_button("Weiter", false, move || state.with_mut(|s| s.1 = hi))
                    }),
                ));
                node(col(12.).width_pct(100.)).children((ui.small(status), table, nav))
            },
        );
        node(col(14.).width_pct(100.).margin_y(12.)).children((
            self.section_title("Wahlergebnisse"),
            input,
            results,
        ))
    }
}

//! Native controls use the same validated windows, labels and history series as the website.
use super::*;
use crate::activity::{history::METRICS, *};
use chrono::Datelike;
use nativeview::{ui::NativeSlider, view::Match};
use nativeview_svg::SvgPicture;
type State = LocalSignal<Options>;

impl Ui {
    pub fn dashboard(&self) -> Node {
        let ui = self.clone();
        let data = &self.app.activity;
        let state = self.state.stats;
        let header = node(col(7.)).children((
            self.page_title("Activity."),
            self.small(format!("Updated {}", stamp(&data.collected))),
        ));
        let data_views = Match::new(
            move || state.get(),
            move |s: &Options| {
                let a = &ui.app.activity;
                let w = &a.windows[&s.period];
                let mut langs = w.languages.clone();
                let excluded = langs.shift_remove("Unassigned").unwrap_or(0);
                let mode = ui.choices(&RANGES, &s.period, move |v| {
                    state.with_mut(|s| s.period = v.to_owned())
                });
                let token_count = tokens(&w.usage);
                let summary = node(ui.panel()).children((
                    ui.section_title("AI usage"),
                    ui.small(range(w.from.max(a.first_ai), w.to)),
                    text(
                        digits(token_count),
                        if ui.compact() { 27. } else { 38. },
                        640,
                        ui.ink.ink,
                    ),
                    ui.small("Tokens processed"),
                    ui.fact("Model calls", &digits(w.usage[4])),
                    ui.fact("Sessions started", &digits(w.usage[5])),
                    ui.fact("Active days", &digits(w.ai_days.into())),
                    line(ui.ink.line),
                    PARTS
                        .iter()
                        .zip(w.usage)
                        .map(|(k, n)| ui.fact(k, &digits(n)))
                        .collect::<Vec<_>>(),
                    ui.small(format!(
                        "{} of the tokens were read from cache. Output includes reasoning tokens.",
                        percent(w.usage[3], token_count)
                    )),
                ));
                let time = node(ui.panel()).children((
                    ui.section_title("Tracked time"),
                    text(hours(w.seconds, true), 28., 620, ui.ink.ink),
                    ui.small(format!(
                        "WakaTime · {} · {} active days",
                        range(w.from.max(a.first_time), a.last_time),
                        w.time_days
                    )),
                    ui.shares(&w.categories, false),
                    ui.small("Estimated from WakaTime activity, including AI coding and browsing."),
                ));
                let panels = vec![
                    any(mode),
                    any(summary),
                    any(ui.card("By model", ui.shares(&w.models, true))),
                    any(ui.trend(w, state, s)),
                    any(time),
                    any(ui.card(
                        "Languages",
                        (
                            ui.shares(&langs, false),
                            ui.small(format!(
                                "{} without a language label are excluded.",
                                hours(excluded, false)
                            )),
                        ),
                    )),
                    any(ui.project_stats(w, state, s)),
                    any(ui.history(state, s)),
                    any(ui.calendar(state, s)),
                ];
                node(col(16.)).children(panels)
            },
        );
        let personal = data.personal.training.as_ref().map(|t| {
            let values = &t.months;
            let labels = values
                .iter()
                .enumerate()
                .map(|(i, &n)| {
                    format!(
                        "{} · {} km",
                        month(t.from.with_month(i as u32 + 1).unwrap()),
                        rounded(n, 1)
                    )
                })
                .collect();
            self.card(
                "Training",
                (
                    text(
                        format!("{} km", rounded(t.kilometres, 1)),
                        28.,
                        630,
                        self.ink.ink,
                    ),
                    self.small(format!(
                        "{} activities · {}",
                        t.activities,
                        range(t.from, t.through)
                    )),
                    self.bars(values),
                    self.scrub(labels, "Monthly training distance"),
                ),
            )
        });
        let listen = data.personal.listening.as_ref().map(|s| {
            self.card(
                "Listening",
                self.body(format!(
                    "{} minutes · Spotify Wrapped {}",
                    digits(s.minutes),
                    s.year
                )),
            )
        });
        let method = data
            .methodology()
            .into_iter()
            .map(|(title, paragraphs)| {
                node(col(7.)).children((
                    text(title, 16., 590, self.ink.ink),
                    paragraphs
                        .into_iter()
                        .map(|t| self.small(t))
                        .collect::<Vec<_>>(),
                ))
            })
            .collect::<Vec<_>>();
        node(col(16.)).children((
            header,
            data_views,
            personal,
            listen,
            self.card("How the numbers are counted", method),
        ))
    }
    fn card(&self, label: &str, items: impl View + 'static) -> Node {
        node(self.panel()).children((self.section_title(label), items))
    }
    fn choices(
        &self,
        entries: &[(&'static str, &'static str)],
        selected: &str,
        update: impl Fn(&'static str) + Copy + 'static,
    ) -> Node {
        let controls = entries
            .iter()
            .map(|&(key, label)| self.button(label, key == selected, move || update(key)))
            .collect::<Vec<_>>();
        node(wrap(6.)).children(controls)
    }
    fn shares(&self, values: &Counts, ai: bool) -> Node {
        let (items, total) = top_shares(values, 6);
        if total == 0 {
            return node(col(0.)).child(self.small("No data recorded in this period."));
        }
        let palette = [
            self.ink.blue,
            self.ink.orange,
            rgb(0x9b6bff),
            rgb(0xd75783),
            rgb(0xe9a122),
            self.ink.muted,
        ];
        let mut segments = vec![];
        let mut labels = vec![];
        for (i, (key, value)) in items.into_iter().enumerate() {
            let color = palette[i];
            segments.push(node(
                col(0.)
                    .height_px(10.)
                    .flex_basis_pct(0.)
                    .flex_grow(value as f32 / total as f32)
                    .border_radius(3.)
                    .bg(color),
            ));
            let dot = node(
                col(0.)
                    .width_px(8.)
                    .height_px(8.)
                    .border_radius(4.)
                    .bg(color),
            );
            let amount = if ai {
                short(value)
            } else {
                hours(value, false)
            };
            let left =
                node(row(8.).flex_shrink(1.)).children((dot, text(key, 15., 510, self.ink.ink)));
            labels.push(node(spread()).children((
                left,
                self.small(format!("{amount}  ·  {}", percent(value, total))),
            )));
        }
        node(col(10.)).children((node(row(3.).width_pct(100.)).children(segments), labels))
    }
    fn bars(&self, values: &[f64]) -> Node {
        let max = values.iter().copied().fold(1., f64::max);
        let bars = values
            .iter()
            .map(|&v| {
                let height = (v / max * 92.) as f32;
                node(
                    col(0.)
                        .flex_basis_pct(0.)
                        .flex_grow(1.)
                        .height_px(height.max(2.))
                        .border_radius(2.)
                        .bg(if v == 0. {
                            self.ink.line
                        } else {
                            self.ink.blue
                        }),
                )
            })
            .collect::<Vec<_>>();
        node(
            row(if values.len() > 50 { 1. } else { 3. })
                .height_px(96.)
                .width_pct(100.)
                .align_items(FlexAlign::FlexEnd),
        )
        .children(bars)
    }
    fn scrub(&self, labels: Vec<String>, aria: &'static str) -> Node {
        if labels.is_empty() {
            return node(col(0.)).child(self.small("No activity for this period."));
        }
        let last = labels.len() - 1;
        let selected = LocalSignal::new(last as f64);
        let description = Text(move || labels[(selected.get().round() as usize).min(last)].clone())
            .style(style(14., 520, self.ink.mid));
        let slider = view! {NativeSlider(value:selected,min:0.0,max:last.max(1) as f64,step:1.0,label:aria,tint:Some(self.ink.blue),
        on_change:move|n:f64|selected.set(n),on_commit:move|n:f64|selected.set(n),
        nv_style:TypedStyle::new().width_pct(100.).height_px(38.))};
        node(col(6.)).children((description, (last != 0).then_some(slider)))
    }
    fn trend(&self, w: &Window, state: State, s: &Options) -> Node {
        let controls = self.choices(
            &[("tokens", "Tokens"), ("time", "Time")],
            &s.metric,
            move |v| state.with_mut(|s| s.metric = v.into()),
        );
        let t = s.metric == "tokens";
        let data = if t { &w.tokens } else { &w.time };
        let values = data.values().map(|&n| n as f64).collect::<Vec<_>>();
        let labels = data
            .iter()
            .map(|(d, &n)| {
                format!(
                    "{} · {}",
                    bucket(d),
                    if t {
                        format!("{} tokens", digits(n))
                    } else {
                        hours(n, true)
                    }
                )
            })
            .collect();
        self.card(
            if w.period == "daily" {
                "Daily activity"
            } else {
                "Monthly activity"
            },
            (
                controls,
                self.bars(&values),
                self.scrub(labels, "Activity by date"),
            ),
        )
    }
    fn project_stats(&self, w: &Window, state: State, s: &Options) -> Node {
        let controls = self.choices(
            &[("tokens", "Tokens"), ("time", "Time")],
            &s.order,
            move |v| state.with_mut(|s| s.order = v.into()),
        );
        let data = w.project_rows(&s.order);
        let max = data.first().map_or(1, |v| v.weight.max(1));
        let rows = data
            .iter()
            .take(if s.all_projects { data.len() } else { 5 })
            .map(|r| {
                let p = &self.app.activity.projects[r.id];
                let mut metrics = vec![];
                if r.tokens != 0 {
                    metrics.push(format!("{} tokens", short(r.tokens)))
                }
                if r.usage[4] != 0 {
                    metrics.push(format!("{} calls", digits(r.usage[4])))
                }
                if r.usage[6] != 0 {
                    metrics.push(hours(r.usage[6], true))
                }
                node(col(4.)).children((
                    self.link(&p.name, &p.route),
                    self.small(metrics.join(" · ")),
                    self.bar(r.weight as f64 / max as f64, self.ink.blue),
                ))
            })
            .collect::<Vec<_>>();
        let more = (data.len() > 5).then(|| {
            self.button(
                if s.all_projects {
                    "Show fewer projects"
                } else {
                    "Show all projects"
                },
                false,
                move || state.with_mut(|s| s.all_projects = !s.all_projects),
            )
        });
        self.card("By project",(controls,rows,more,self.small("Only projects with a write-up and matching records appear here. Overall totals also include other work.")))
    }
    fn history(&self, state: State, s: &Options) -> Node {
        let g = &self.app.activity.github;
        let d = g.series(&s.history, &s.view).unwrap();
        let controls = self.choices(&METRICS, &s.history, move |v| {
            state.with_mut(|s| s.history = v.into())
        });
        let view = self.choices(
            &[("cumulative", "Cumulative"), ("monthly", "Monthly")],
            &s.view,
            move |v| state.with_mut(|s| s.view = v.into()),
        );
        let path = d.curve(560., 210.);
        let extra = path.partial.map_or_else(String::new, |part| {
            format!(r#"<path d="{part}" stroke-dasharray="4 6"/>"#)
        });
        let markup = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-3 -3 566 216">
            <g stroke="currentColor" stroke-opacity=".15" stroke-width="1" fill="none">
                <path d="M0 0H560 M0 52.5H560 M0 105H560 M0 157.5H560 M0 210H560"/>
            </g>
            <path d="{}" fill="currentColor" fill-opacity=".09"/>
            <g stroke="currentColor" stroke-width="4" fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="{}"/>{extra}</g>
            </svg>"##,
            path.area, path.line
        );
        let graph = vector(
            SvgPicture::from_markup(&markup).expect("GitHub activity curve"),
            col(0.)
                .width_pct(100.)
                .height_px(if self.compact() { 126. } else { 190. }),
            Some(self.ink.blue),
        );
        let labels = d.points.iter().map(|p| p.label()).collect();
        let peak = d.peak.filter(|&i| d.points[i].count > 0).map(|i| {
            self.fact(
                "Busiest full month",
                &format!(
                    "{} · +{}",
                    bucket(&d.points[i].key),
                    digits(d.points[i].count)
                ),
            )
        });
        self.card(
            "GitHub history",
            (
                controls,
                text(
                    format!("{} {}", digits(d.total), d.name),
                    20.,
                    590,
                    self.ink.ink,
                ),
                graph,
                self.scrub(labels, "GitHub history by month"),
                view,
                peak,
                self.small(d.note(g.through)),
            ),
        )
    }
    fn calendar(&self, state: State, s: &Options) -> Node {
        use std::fmt::Write;
        let g = &self.app.activity.github;
        let year = g.year(s.year);
        let years = g
            .years
            .keys()
            .rev()
            .map(|&k| {
                self.button(&k.to_string(), s.year == k, move || {
                    state.with_mut(|s| s.year = k)
                })
            })
            .collect::<Vec<_>>();
        let max = year.days.iter().map(|e| e.1).max().unwrap_or(1).max(1);
        let mut body = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} 70">"#,
            10 * year.weeks.max(53)
        );
        let mut labels = vec![];
        for (i, &(day, n)) in year.days.iter().enumerate() {
            let cell = i + year.offset;
            let alpha = if n == 0 {
                0.07
            } else {
                0.18 + 0.82 * (n as f64).ln_1p() / (max as f64).ln_1p()
            };
            let _ = write!(
                body,
                r##"<rect x="{}" y="{}" width="8" height="8" rx="1.8" fill="#516bff" opacity="{alpha:.2}"/>"##,
                10 * (cell / 7),
                10 * (cell % 7)
            );
            labels.push(format!(
                "{} · {} contribution{}",
                date(day),
                digits(n),
                if n == 1 { "" } else { "s" }
            ))
        }
        body.push_str("</svg>");
        let heatmap = vector(
            SvgPicture::from_markup(&body).unwrap(),
            col(0.)
                .width_pct(100.)
                .height_px(if self.compact() { 48. } else { 104. }),
            None,
        );
        self.card(
            "GitHub contributions",
            (
                node(wrap(5.)).children(years),
                heatmap,
                self.scrub(labels, "Contributions by day"),
                self.fact("Contributions", &digits(year.count)),
                self.fact("Active days", &year.active.to_string()),
                self.fact("Longest streak", &format!("{} days", year.longest)),
            ),
        )
    }
}

use super::*;
use crate::{
    article::{DISTRICTS, totals},
    demos::*,
};
use nativeview::{
    ui::{Input, NativeSlider},
    view::Match,
};
impl Ui {
    pub fn fact(&self, k: &str, v: &str) -> Node {
        node(spread().width_pct(100.)).children((self.small(k), text(v, 15., 590, self.ink.ink)))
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
    pub fn demo(&self, key: &str) -> AnyView {
        if let Some(e) = example(key) {
            return any(self.example(e));
        }
        let c = self.ink;
        let mut rows: Vec<AnyView> = vec![];
        match key {
            "spacebar" | "respond" => {
                let (steps, caption) = sequence(key);
                for (title, v) in steps {
                    rows.push(any(
                        node(col(4.)).children((text(title, 16., 590, c.blue), self.body(v)))
                    ))
                }
                rows.push(any(self.small(caption)));
            }
            "tenorm" => {
                rows.push(any(node(col(4.)).children((
                    text("German Federal Court of Justice", 17., 610, c.ink),
                    self.small("V ZR 8/19 · 18 September 2020"),
                ))));
                for (symbol, claim, result, reason) in CLAIMS {
                    let head = node(row(9.))
                        .children((icon(symbol, 21., c.blue), text(claim, 16., 590, c.ink)));
                    rows.push(any(node(col(9.)).children((
                        line(c.line),
                        head,
                        self.body(format!("{result}. {reason}")),
                        (symbol == "document").then(|| {
                            self.link(
                                "\u{a7} 952",
                                "https://www.gesetze-im-internet.de/bgb/__952.html",
                            )
                        }),
                    ))));
                }
            }
            "context" => {
                rows.push(any(text(CONTEXT_TITLE, 17., 600, c.ink)));
                for (k, v) in SHARES {
                    rows.push(any((
                        self.fact(k, &format!("{v}%")),
                        self.bar(v / 100., c.blue),
                    )))
                }
                rows.push(any(self.small(CONTEXT_NOTE)));
            }
            "prediction" => {
                for (k, v) in FORECAST {
                    rows.push(any((self.small(k), text(v, 22., 640, c.ink))))
                }
                rows.push(any(self.small(FORECAST_NOTE)));
            }
            "quality" | "budget" => {
                for t in trials(key) {
                    let mut measures = vec![];
                    for m in &t.measures {
                        let bars = t
                            .labels
                            .iter()
                            .zip(m.values)
                            .enumerate()
                            .map(|(i, (k, v))| {
                                (
                                    self.fact(k, &m.value(v)),
                                    self.bar(v / m.max, if i == 0 { c.muted } else { c.blue }),
                                )
                            })
                            .collect::<Vec<_>>();
                        measures
                            .push(node(col(6.)).children((text(&m.title, 15., 560, c.ink), bars)));
                    }
                    rows.push(any(node(col(14.)).children((
                        text(&t.name, 18., 630, c.ink),
                        measures,
                        self.body(&t.result),
                        self.link(
                            &t.commit[..7],
                            &format!(
                                "https://github.com/samuelscheit/pi-harness/commit/{}",
                                t.commit
                            ),
                        ),
                    ))));
                }
            }
            "totals" => {
                let (parties, total) = totals();
                rows.push(any(self.section_title("Gesamtdifferenzen nach Partei")));
                for (k, n) in parties {
                    rows.push(any(self.fact(&k, &n.to_string())))
                }
                rows.push(any((line(c.line), self.fact("Gesamt", &total.to_string()))));
            }
            "election" => return any(self.districts()),
            _ => panic!("missing native example {key}"),
        }
        any(node(self.panel()).children(rows))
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
                        .map(|(i, v)| ui.button(v, i == current, move || state.set(i as f64)))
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
                let readout =
                    Text(move || e.evaluate(state.get()).readout).style(style(16., 600, c.blue));
                let head = node(spread()).children((self.small(label), readout));
                let slider = view! {NativeSlider(
                    test_id:e.id,value:state,min:min,max:max,step:step,label:aria,tint:Some(c.blue),
                    on_change:move|n:f64|state.set(n),on_commit:move|n:f64|state.set(n),
                    nv_style:TypedStyle::new().width_pct(100.).height_px(42.)
                )};
                any(node(col(4.)).children((head, slider)))
            }
        };
        let ui = self.clone();
        let result = Match::new(
            move || state.get(),
            move |v: &f64| {
                let r = e.evaluate(*v);
                let metrics = r
                    .rows
                    .iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let band = row
                            .fraction
                            .map(|f| ui.bar(f, if i == 0 { c.blue } else { c.orange }));
                        node(col(6.)).children((ui.fact(row.label, &row.value), band))
                    })
                    .collect::<Vec<_>>();
                let note = (!r.note.is_empty()).then(|| ui.body(r.note));
                node(col(12.)).children((metrics, note))
            },
        );
        node(self.panel())
            .test_id(format!("example-{}", e.id))
            .children((
                text(e.title, 19., 620, c.ink),
                controls,
                result,
                self.small(e.caption),
            ))
    }
    fn districts(&self) -> Node {
        let state = LocalSignal::new((String::new(), 0usize));
        let input = view! { Input(
            test_id:"district",placeholder:"Wahlkreis oder Partei suchen",accessibility_label:"Wahlkreis oder Partei suchen",
            value:move||state.with(|v|v.0.clone()),on_change:move|q:String|state.set((q,0)),
            nv_style:TypedStyle::new().width_pct(100.)
        )};
        let ui = self.clone();
        let results = Match::new(
            move || state.get(),
            move |(q, start): &(String, usize)| {
                const SIZE: usize = 12;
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
                let list = rows[*start..hi]
                    .iter()
                    .map(|r| {
                        let title = format!("{} · {}", r.wahlkreis, r.partei);
                        let links = node(wrap(12.)).children((
                            ui.link(&format!("Bund {}", r.federal), &r.url()),
                            ui.link(&format!("Wahlkreis {}", r.district), &r.wahlkreis_source),
                        ));
                        node(col(5.)).children((
                            line(ui.ink.line),
                            text(title, 15., 590, ui.ink.ink),
                            links,
                            ui.small(format!("Differenz {:+}", r.diff)),
                        ))
                    })
                    .collect::<Vec<_>>();
                let nav = node(spread()).children((
                    (*start > 0).then(|| {
                        ui.button("Zurück", false, move || {
                            state.with_mut(|s| s.1 = s.1.saturating_sub(SIZE))
                        })
                    }),
                    (hi < total)
                        .then(|| ui.button("Weiter", false, move || state.with_mut(|s| s.1 = hi))),
                ));
                let status = if total == 0 {
                    "Keine Einträge".to_string()
                } else {
                    format!("{}–{hi} von {total} Einträgen", start + 1)
                };
                node(col(15.)).children((ui.small(status), list, nav))
            },
        );
        node(self.panel()).children((self.section_title("Wahlergebnisse"), input, results))
    }
}

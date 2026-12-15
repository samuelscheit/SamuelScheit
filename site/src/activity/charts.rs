use super::{
    history::{History, METRICS},
    *,
};
use crate::visual::icon;
use maud::{Markup, html};
pub const UNITS: [(&str, &str); 2] = [("tokens", "Tokens"), ("time", "Time")];
pub const TREND_UNITS: [(&str, &str); 3] = [
    ("tokens", "Tokens"),
    ("time", "Time"),
    ("listening", "Listening"),
];
pub fn options(name: &str, label: &str, entries: &[(&str, &str)], value: &str) -> Markup {
    html! {div.stat-options role="group" aria-label=(label){
        @for(k,v)in entries{button type="button" data-stat-action=(name) value=(k) aria-pressed=((*k==value).to_string()){(v)}}
    }}
}
pub fn shares(values: &Counts, is_tokens: bool) -> Markup {
    let (items, total) = top_shares(values, 6);
    if total == 0 {
        return html! {p.stat-empty{"No data recorded in this period."}};
    }
    let color = |k: &str, i: usize| format!("swatch sw-{}", if k == "Other" { 6 } else { i });
    html! {
        div.segments aria-hidden="true"{@for(i,&(k,v))in items.iter().enumerate(){i class=(color(k,i)) style=(format!("flex:{v}")){}}}
        dl.stat-shares{@for(i,&(k,v))in items.iter().enumerate(){div{
            dt{i class=(color(k,i)){}(k)}
            dd title=(if is_tokens{format!("{} tokens",digits(v))}else{hours(v,true)}){(if is_tokens{short(v)}else{hours(v,false)})}dd{(percent(v,total))}
        }}}
    }
}
fn plot(label: &str, kind: &str, len: usize, selected: &str, inner: Markup) -> Markup {
    html! {div.stat-plot role="slider" aria-label=(label) tabindex="0" aria-valuemin="1" aria-valuemax=(len) aria-valuenow=(len) aria-valuetext=(selected) data-plot=(kind){(inner)}}
}
fn bars(values: Vec<(String, f64, String)>, label: &str, style: &str) -> Markup {
    let max = values.iter().map(|v| v.1).fold(0., f64::max);
    if max == 0. {
        return html! {p.stat-empty{"No activity for this period."}};
    }
    let last = values.len() - 1;
    let text = &values[last].2;
    let bars = html! {@for(i,(_,v,desc)) in values.iter().enumerate(){
        span data-point=(i) data-text=(desc) data-current[i==last]{i.flat[*v==0.] style=(format!("height:{:.4}%",v*100./max)){}}
    }};
    let mut ticks = vec![0, last.div_ceil(2), last];
    ticks.dedup();
    html! {div.plot-reading data-reading=""{(text)}
        div class=(format!("activity-chart {style}")){
            (plot(label,"series",values.len(),text,bars))
            div.chart-labels aria-hidden="true"{@for i in ticks{span{(axis_label(&values[i].0))}}}
        }
    }
}
pub fn trend(w: &Window, metric: &str, has_listening: bool) -> Markup {
    let active = if metric == "listening" && !has_listening {
        "tokens"
    } else {
        metric
    };
    let t = active == "tokens";
    let (counts, label, style) = match active {
        "time" => (&w.time, "Time tracked by date", "track-hours"),
        "listening" => (&w.listening, "Listening time by date", "track-hours"),
        _ => (&w.tokens, "AI tokens by date", "track-tokens"),
    };
    let entries = counts
        .iter()
        .map(|(key, &v)| {
            let text = if t {
                format!("{} tokens", digits(v))
            } else {
                hours(v, true)
            };
            (key.clone(), v as f64, format!("{} · {text}", bucket(key)))
        })
        .collect();
    let choices: &[(&str, &str)] = if has_listening { &TREND_UNITS } else { &UNITS };
    html! {div.stat-card-top{h2{(if w.period=="daily"{"Daily activity"}else{"Monthly activity"})}(options("metric","Chart metric",choices,active))}
        (bars(entries,label,style))
    }
}
pub fn distance(t: &Training) -> Markup {
    let values = t
        .months
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let key = format!("{}-{:02}", t.from.year(), i + 1);
            let text = format!("{} · {} km", bucket(&key), rounded(n, 1));
            (key, n, text)
        })
        .collect();
    bars(values, "Monthly training distance", "track-hours")
}
pub fn calendar(g: &Github, year: i32) -> Markup {
    let y = g.year(year);
    let max = y.days.iter().map(|p| p.1).max().unwrap_or(1).max(1);
    let mut months = vec![];
    let mut last = -4;
    let mut cells = String::new();
    let mut text = String::new();
    for (i, &(d, n)) in y.days.iter().enumerate() {
        let col = (i + y.offset) / 7 + 1;
        let row = (i + y.offset) % 7 + 1;
        if d.day() == 1 && col as i32 > last + 2 && col < y.weeks {
            last = col as i32;
            months.push((col, d.format("%b").to_string().replace("Sep", "Sept")));
        }
        let band = (5. * (n as f64).ln_1p() / (max as f64).ln_1p()).ceil() as usize;
        text = format!(
            "{} · {} contribution{}",
            date(d),
            digits(n),
            if n == 1 { "" } else { "s" }
        );
        cells.push_str(&html!{span style=(format!("grid-column:{col};grid-row:{row}")) data-point=(i) data-text=(&text)
                class=(format!("density-{band}")) data-current[i+1==y.days.len()]{} }.into_string());
    }
    html! {div.stat-card-top{h2{(icon("github",20))" GitHub contributions"}
        label.stat-year{span.sr{"Contribution year"}select data-stat-year=""{
            @for(&k,v)in g.years.iter().rev(){@if year==k || v.iter().any(|&v|v!=0){option value=(k) selected[k==year]{(k)}}}
        }(icon("down",15))}}
        div.stat-grid-scroll{div.stat-calendar style=(format!("--weeks:{}",y.weeks.max(53))){
            div.stat-months aria-hidden="true"{@for (col,key)in months{span style=(format!("grid-column:{col}")){(key)}}}
            (plot("Contributions by day","calendar",y.days.len(),&text,maud::PreEscaped(cells)))
        }}
        div.plot-reading data-reading=""{(text)}
        dl.github-totals{div{dt{"Contributions"}dd{(digits(y.count))}}div{dt{"Active days"}dd{(y.active)}}div{dt{"Longest streak"}dd{(y.longest)(if y.longest==1{" day"}else{" days"})}}}
    }
}
pub fn curve(s: &History, width: f64, height: f64, id: &str, stroke: &str, grid: &str) -> Markup {
    let path = s.curve(width, height);
    html! {
        defs{linearGradient id=(id) x1="0" x2="0" y1="0" y2="1"{
            stop stop-color=(stroke) stop-opacity=".17"{}stop offset="1" stop-color=(stroke) stop-opacity=".015"{}
        }}
        g.curve-grid stroke=(grid) fill="none"{@for i in 0..5{path d=(format!("M0 {}H{width}",rounded(i as f64*height/4.,2))) vector-effect="non-scaling-stroke"{}}}
        path d=(path.area) fill=(format!("url(#{id})")){}
        g.curve-line fill="none" stroke=(stroke) stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"{
            path d=(path.line) vector-effect="non-scaling-stroke"{}
            @if let Some(partial)=path.partial{path d=(partial) stroke-dasharray="3 4" vector-effect="non-scaling-stroke"{}}
        }
    }
}
pub fn history_chart(g: &Github, o: &Options) -> Markup {
    let s = g.series(&o.history, &o.view).expect("known GitHub metric");
    let last = s.points.last().unwrap();
    let n = s.points.len();
    let title = format!("{}{}", s.name[..1].to_uppercase(), &s.name[1..]);
    let marks = html! {svg.history-curve viewBox="0 0 960 240" preserveAspectRatio="none" aria-hidden="true"{(curve(&s,960.,240.,"history-area","var(--blue)","var(--line)"))}@for(i,p)in s.points.iter().enumerate(){
        span data-point=(i) data-text=(p.label()) data-current[i+1==n] style=(format!("--dx:{}%;--dy:{}%",100.*p.x,100.*p.y)){}
    }};
    html! {
        div.stat-card-top{h2{(icon("github",20))" GitHub history"}(options("history","GitHub history metric",&METRICS,&o.history))}
        dl.history-totals{
            div{dt{(&title)}dd{(digits(s.total))}}
            div{dt{(bucket(&last.key))@if last.open{" so far"}}dd{"+"(digits(last.count))}}
            @if let Some(p)=s.peak.map(|i|&s.points[i]).filter(|p|p.count>0){div{dt{"Busiest full month"}dd{(bucket(&p.key))" " span{"+"(digits(p.count))}}}}
        }
        div.history-area style=(format!("--intervals:{}",(n-1).max(1))){
            div.history-y aria-hidden="true"{@for i in 0..5{span style=(format!("top:{}%",100-i*25)){(short(i*s.step))}}}
            (plot(&format!("{title} by month"),"history",n,&last.label(),marks))
            div.history-x aria-hidden="true"{@for(x,label) in s.labels(){span style=(format!("left:{}%",x*100.)){(label)}}}
        }
        div.history-foot{div.plot-reading data-reading=""{(last.label())}(options("view","History display",&[("cumulative","Cumulative"),("monthly","Monthly")],&o.view))}
        p.stat-note{(s.note(g.through))}
    }
}

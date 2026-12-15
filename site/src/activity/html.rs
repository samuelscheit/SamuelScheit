//! Server output and browser redraws share these strongly typed controls.
use super::{charts::*, *};
use crate::visual::icon;
use chrono::DateTime;
use maud::{Markup, html};
pub fn sync_time(a: &Activity, now: i64) -> Markup {
    let age = now
        - DateTime::parse_from_rfc3339(&a.collected)
            .unwrap()
            .timestamp_millis();
    let live = a.live && (-5000..150000).contains(&age);
    html! {span.sync-time.is-live[live] data-sync=""{(if live{"Live · "}else{"Updated "})time datetime=(&a.collected){(stamp(&a.collected))}}}
}
fn figures(list: &[(&str, String)], class: &str) -> Markup {
    html! {dl class=(class){@for (label,value) in list {div{dt{(label)}dd{(value)}}}}}
}
fn breakdown(usage: &[u64]) -> Markup {
    let list = PARTS
        .into_iter()
        .zip(usage.iter().copied().map(digits))
        .collect::<Vec<_>>();
    figures(&list, "token-parts")
}
pub fn summary(a: &Activity, url: &str) -> Markup {
    html! {div.chapter-year{"Activity"}div.summary-row{(figures(&a.figures(),"about-metrics"))a.text-link href=(url){"All stats "(icon("arrow",17))}}}
}
pub fn project_stats(a: &Activity, slug: &str, url: &str) -> Option<Markup> {
    let stats = a.all().projects.get(slug)?;
    let total = tokens(stats);
    if total == 0 && stats[6] == 0 {
        return None;
    }
    Some(html! {details.project-metrics{
        summary{
            span{(icon("activity",17))" Recorded activity"}
            span.metric-snippets{
                @if total>0{span{b{(short(total))}" AI tokens"}}
                @if stats[6]>0{span{b{(hours(stats[6],true))}" tracked"}}
            }(icon("down",17))
        }
        div.metric-details{
            @if total>0{(breakdown(stats))}
            p{
                @if total>0{(digits(total))" tokens across "(digits(stats[4]))" model calls in "(digits(stats[5]))" sessions. Cache reads account for "(percent(stats[3],total))". "}
                @if stats[6]>0{"Time is estimated from WakaTime. "}
                "Totals cover the available records for this project."
            }
            a href=(format!("{url}#project-{slug}")){"Compare projects "(icon("arrow",15))}
        }
    }})
}
fn overview(a: &Activity, w: &Window) -> Markup {
    let total = tokens(&w.usage);
    let list = [
        ("Tokens processed", digits(total)),
        ("Model calls", digits(w.usage[4])),
        ("Sessions started", digits(w.usage[5])),
        ("Active days", digits(w.ai_days.into())),
    ];
    html! {
        section.usage-summary aria-label="AI token usage"{
            div.section-top{h2{"AI usage"}span{(range(w.from.max(a.first_ai),w.to))}}
            (figures(&list,"ai-overview"))(breakdown(&w.usage))
            p.stat-note{@if total!=0{(percent(w.usage[3],total))" of the tokens were read from cache. Output includes reasoning tokens."}
                @else{"No model calls recorded in this period."}}
        }
    }
}
pub fn project_table(a: &Activity, w: &Window, state: &Options) -> Markup {
    let rows = w.project_rows(&state.order);
    let top = rows.first().map_or(1, |r| r.weight.max(1));
    html! {
        div.stat-card-top{h2{"By project"}(options("order","Order projects by",&UNITS,&state.order))}
        @if rows.is_empty(){p.stat-empty{"No matching projects for this period."}}
        @else{
            table.activity-table id="project-table"{
                thead{tr{th scope="col"{"Project"}th.volume scope="col"{span.sr{"Relative "(&state.order)}}
                    th scope="col"{"Tokens"}th scope="col"{"Calls"}th scope="col"{"Tracked"}}}
                tbody{@for(i,r)in rows.iter().enumerate(){
                    @let p=&a.projects[r.id];
                    tr.additional[!state.all_projects && i>=5] id=(format!("project-{}",r.id)){
                        th scope="row"{a href=(&p.route){
                            @if let Some(img)=&p.image{img alt="" width="24" height="24" src=(img);}@else{(icon("book",20))}
                            span{(&p.name)}" "(icon("arrow",16))
                        }}
                        td.volume{span style=(format!("--weight:{}%",r.weight as f64*100./top as f64)){}}
                        td title=(digits(r.tokens)){(if r.tokens>0{short(r.tokens)}else{"—".to_string()})}
                        td{(if r.usage[4]>0{digits(r.usage[4])}else{"—".to_string()})}
                        td{(if r.usage[6]>0{hours(r.usage[6],true)}else{"—".to_string()})}
                    }
                }}
            }
            @if rows.len()>5{button.stat-more data-stat-action="more" aria-expanded=(state.all_projects.to_string()) aria-controls="project-table"{
                @if state.all_projects{"Show fewer projects"}@else{"Show all "(rows.len())" projects"}(icon("down",16))
            }}
        }
        p.stat-note{"Only projects with a write-up and matching records appear here. Overall totals also include other work. A dash means no matching data."}
    }
}
fn personal(p: &Personal) -> Markup {
    html! {@if let Some(t)=&p.training{
        aside.outside-stats{
            section.stat-card.training-tile{
                div.stat-card-top{h2{(icon("activity",20))" Training"}span{(t.from.year())}}
                div.time-sum{(rounded(t.kilometres,1))" km"}p.stat-note{(digits(t.activities))" activities"}
                (distance(t))p.stat-note{"Personal log · "(range(t.from,t.through))}
            }
        }
    }}
}
fn methodology(a: &Activity) -> Markup {
    html! {details.stat-method id="counting"{
        summary{(icon("info",18))" How the numbers are counted "(icon("down",18))}
        div{@for (title,paragraphs) in a.methodology(){h3{(title)}@for text in paragraphs{p{(text)}}}}
    }}
}
pub fn metrics(a: &Activity, s: &Options) -> Markup {
    let w = &a.windows[&s.period];
    let mut languages = w.languages.clone();
    let unknown = languages.shift_remove("Unassigned").unwrap_or(0);
    html! {div.stat-dashboard{
        (overview(a,w))
        div.stat-columns{
            section.stat-card.model-card{div.stat-card-top{h2{"By model"}span{"Token share"}}(shares(&w.models,true))}
            section.stat-card.trend-card data-trend=""{(trend(w,&s.metric,a.first_listening.is_some()))}
        }
        div.stat-columns{
            section.stat-card.time-card{
                div.stat-card-top{h2{(icon("clock",20))" Tracked time"}span{"WakaTime"}}
                div.time-sum{(hours(w.seconds,true))}
                p.stat-note{(range(w.from.max(a.first_time),a.last_time))" · "(digits(w.time_days.into()))" active days"}
                (shares(&w.categories,false))p.stat-note{"Estimated from WakaTime activity, including AI coding and browsing."}
            }
            section.stat-card{
                div.stat-card-top{h2{(icon("code",20))" Languages"}span{"By tracked time"}}
                (shares(&languages,false))
                p.stat-note{@if unknown>0{(hours(unknown,false))" without a language label are excluded."}@else{"Share of time with a recorded language."}}
            }
        }
        section.stat-card.stat-projects id="projects" data-project-table=""{(project_table(a,w,s))}
        @if let (Some(first), Some(last)) = (a.first_listening, a.last_listening) {
            div.stat-columns{
                section.stat-card.listening-card{
                    div.stat-card-top{h2{(icon("headphones",20))" Listening"}span{"Spotify"}}
                    div.time-sum{(hours(w.listening_seconds,true))}
                    p.stat-note{(range(w.from.max(first),w.to.min(last)))" · "(digits(w.listening_days.into()))" active days · "(digits(w.plays))" streams"}
                    @if !w.devices.is_empty(){(shares(&w.devices,false))}
                }
                @if !w.artists.is_empty(){
                    section.stat-card{
                        div.stat-card-top{h2{(icon("headphones",20))" Top artists"}span{"By listening time"}}
                        (shares(&w.artists,false))
                    }
                }
            }
        }
    }}
}
pub fn dashboard(a: &Activity, s: &Options, now: i64) -> Markup {
    html! {
        a.crumb href="/about/"{(icon("back",16))" About"}
        header.stats-header.page-intro{div{h1{"Activity" span.dot{"."}}(sync_time(a,now))}(options("period","Time period",&RANGES,&s.period))}
        div data-metrics=""{(metrics(a,s))}
        section.stat-card.history-card id="github-history" data-history=""{(history_chart(&a.github,s))}
        div.calendar-area{section.stat-card.git-card data-github=""{(calendar(&a.github,s.year))}(personal(&a.personal))}
        (methodology(a))
    }
}

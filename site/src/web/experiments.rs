use crate::{
    article::{DISTRICTS, totals},
    demos::*,
    visual::icon,
};
use maud::{Markup, html};
pub fn demo(name: &str) -> Markup {
    if let Some(e) = example(name) {
        return interactive(e);
    }
    match name {
        "election" => html! {section.election-data{
            div{input id="district" type="search" aria-label="Wahlkreis oder Partei suchen" placeholder="Wahlkreis oder Partei suchen";output id="found" for="district"{(DISTRICTS.len())" Einträge"}}
            div.table-wrap role="region" aria-label="Wahlergebnisse nach Wahlkreis" tabindex="0"{table{
                thead{tr{th{"Wahlkreis"}th{"Partei"}th{"Bund"}th{"Wahlkreis"}th{"Differenz"}}}
                tbody{@for row in DISTRICTS.iter(){
                    tr{th scope="row"{(&row.wahlkreis)}td{(&row.partei)}td{a href=(row.url()){(row.federal)}}td{a href=(&row.wahlkreis_source){(row.district)}}td{(row.diff)}}
                }}
            }}
        }},
        "totals" => {
            let (rows, sum) = totals();
            html! {div.table-wrap aria-label="Gesamtdifferenzen nach Partei" role="region" tabindex="0"{table{
                thead{tr{th{"Partei"}th{"Stimmen"}}}tbody{@for (party,count) in rows{tr{th scope="row"{(party)}td{(count)}}}}tfoot{tr{th{"Gesamt"}td{(sum)}}}
            }}}
        }
        "spacebar" | "respond" => {
            let (steps, caption) = sequence(name);
            html! {figure.sequence{ol{@for (title,detail) in steps{li{strong{(title)}span{(detail)}}}}figcaption{(caption)}}}
        }
        "tenorm" => html! {figure.judgment{
            figcaption{"German Federal Court of Justice " span{"V ZR 8/19 · 18 September 2020"}}
            dl{@for(glyph,request,answer,reason) in CLAIMS{
                div{dt{(icon(glyph,23))(request)}dd{strong{(answer)"."}" "
                    @if let Some((before,after))=reason.split_once("\u{a7} 952"){
                        (before)a href="https://www.gesetze-im-internet.de/bgb/__952.html"{"\u{a7} 952"}(after)
                    }@else{(reason)}
                }}
            }}
        }},
        "context" => html! {figure.context-shares{
            strong{(CONTEXT_TITLE)}
            @for (label,value) in SHARES{div{span{(label)}b{(value)"%"}div aria-hidden="true"{i style=(format!("width:{value}%")){}}}}
            figcaption{(CONTEXT_NOTE)}
        }},
        "prediction" => html! {figure.forecast{
            @for (i,(k,v)) in FORECAST.iter().enumerate(){@if i==1{div.forecast-track aria-hidden="true"{i{}}}div{span{(k)}strong{(v)}}}
            figcaption{(FORECAST_NOTE)}
        }},
        "budget" | "quality" => html! {@for t in trials(name){
            figure.trial{
                div.trial-title{strong{(&t.name)}
                    a href=(format!("https://github.com/samuelscheit/pi-harness/commit/{}",t.commit)) target="_blank" rel="noopener noreferrer"
                        aria-label=(format!("{} · View experiment record for {}",&t.commit[..7],t.name)){(&t.commit[..7])" "(icon("external",14))}
                }
                @for m in &t.measures{
                    div.measure{span{(&m.title)}
                        @for (label,v) in t.labels.iter().zip(m.values){
                            div.measure-row{span{(label)}div aria-hidden="true"{i style=(format!("width:{:.3}%",100.*v/m.max)){}}b{(m.value(v))}}
                        }
                    }
                }
                figcaption{(&t.result)}
            }
        }},
        _ => panic!("no such demonstration {name}"),
    }
}
fn interactive(e: &Experiment) -> Markup {
    let r = e.evaluate(e.initial);
    let css = if e.id == "dispatch" {
        "dispatch".into()
    } else {
        format!("demo-{}", e.id)
    };
    html! {figure class=(format!("experiment {css}")) data-demo=(e.id) data-stalled[e.id=="frames"]{
        div.experiment-title{(e.title)}
        @match e.control{
            Control::Choices(label,values)=>div.explore-options role="group" aria-label=(label){
                @for(i,v)in values.iter().enumerate(){
                    button type="button" aria-pressed=((e.initial as usize==i).to_string()) data-choice=(i){(v)}
                }
            },
            Control::Range{label,aria,min,max,step}=>label.range-label{
                (label)" "@if e.id=="motion"{output id="scroll-value"{(&r.readout)}}@else{output{(&r.readout)}}
                input type="range" min=(min) max=(max) value=(e.initial) step=(step) aria-label=(aria);
            }
        }
        @match e.id{
            "birthday"=>div.birthday-lines aria-live="polite"{@for a in &r.rows{
                div{span{(a.label)}strong{(&a.value)}i style=(format!("--chance:{}%",a.fraction.unwrap()*100.)){}}
            }},
            "match"=>div.example-score aria-live="polite"{@for a in &r.rows{div{small{(a.label)}strong{(&a.value)}}}},
            "bench"=>div.bench-chart aria-live="polite"{@for a in &r.rows{
                div{span{(a.label)}i style=(format!("--pct:{}%",a.fraction.unwrap()*100.)){}b{(&a.value)}}
            }},
            "motion"=>{
                div.track aria-hidden="true"{div.visible-screen{}div.prepared-screens{}div.destination{}}
                div.key{span{"Visible"}span{"Prepare next"}span{"Predicted stop"}}
            },
            "tiles"=>div.pyramid{
                div.tile-figure aria-hidden="true"{}div{@for(a,id)in r.rows.iter().zip(["tile-dimension","tile-count","pixel-count"]){
                    p{strong id=(id){(&a.value)}(a.label)}
                }}
            },
            "dispatch"=>div aria-live="polite"{@for(i,files)in FILES.iter().enumerate(){
                @let result=e.evaluate(i as f64);
                div.dispatch-result hidden[i!=e.initial as usize]{
                    @for (a,starts) in result.rows.iter().zip([*files,1]){
                        div.dispatch-row{span{(a.label)}strong{(&a.value)}div.bubbles aria-hidden="true"{@for _ in 0..starts{(icon("bubble",26))}}}
                    }
                    p.experiment-note{(result.note)}
                }
            }},
            "frames"=>{
                div.filmstrip.timestamps aria-hidden="true"{@for frame in 44..48{div{small{"Frame "(frame)}(format!("{:.3} s",frame as f64/30.))}}}
                @for (i,row) in r.rows.iter().enumerate(){
                    div.strip-label{(row.label)}
                    div.filmstrip aria-hidden="true"{@for frame in 44..48{
                        div.still.before[frame==44].missed[i==0 && (45..47).contains(&frame)]{span{"Get"}span{"ready"}}
                    }}
                }
            },
            _=>{}
        }
        @if !r.note.is_empty() && !matches!(e.id,"frames"|"dispatch"){p.experiment-note aria-live="polite"{(r.note)}}
        @if e.id=="frames"{figcaption aria-live="polite"{span.stall-result{(STALLED)}span.smooth-result{(SMOOTH)}small{(e.caption)}}}
        @else{figcaption{(e.caption)}}
    }}
}

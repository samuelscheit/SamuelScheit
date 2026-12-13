use super::dom::*;
use crate::{
    demos::{Experiment, example},
    visual::icon,
};
use nativeview_reactive::{LocalSignal, create_effect};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlDialogElement, HtmlInputElement};

pub fn mount() {
    for block in all("[data-demo]") {
        if let Some(experiment) = example(&block.attr("data-demo")) {
            wire(block, experiment)
        }
    }
    if let Some(input) = get("#district") {
        election(input.unchecked_into())
    }
    contents();
    images();
}
fn wire(block: Element, ex: &'static Experiment) {
    let selected = LocalSignal::new(ex.initial);
    for button in block.many("[data-choice]") {
        let index = button.attr("data-choice").parse::<f64>().unwrap();
        on(&button, "click", move |_| selected.set(index));
    }
    if let Some(input) = block.find("input[type=range]") {
        on(&input, "input", move |e| {
            if let Some(v) = target(&e) {
                selected.set(v.unchecked_into::<HtmlInputElement>().value_as_number())
            }
        })
    }
    create_effect(move || {
        let n = selected.get();
        let r = ex.evaluate(n);
        for (i, b) in block.many("[data-choice]").iter().enumerate() {
            b.set("aria-pressed", i == n as usize)
        }
        if let Some(output) = block.find("output") {
            output.write(r.readout)
        }
        if !matches!(ex.id, "dispatch" | "frames")
            && let Some(note) = block.find(".experiment-note")
        {
            note.write(r.note)
        }
        match ex.id {
            "birthday" | "bench" | "match" => {
                let sel = match ex.id {
                    "birthday" => ".birthday-lines>div",
                    "bench" => ".bench-chart>div",
                    _ => ".example-score>div",
                };
                for (col, row) in block.many(sel).iter().zip(r.rows) {
                    col.child("strong,b").write(row.value);
                    if let Some(f) = row.fraction {
                        col.child("i").css(
                            if ex.id == "birthday" {
                                "--chance"
                            } else {
                                "--pct"
                            },
                            &format!("{}%", f * 100.),
                        )
                    } else {
                        col.child("small").write(row.label)
                    }
                }
            }
            "motion" => {
                block
                    .child(".prepared-screens")
                    .css("width", &format!("{}%", r.rows[0].fraction.unwrap() * 100.));
                block
                    .child(".destination")
                    .css("left", &format!("{}%", r.rows[1].fraction.unwrap() * 100.));
            }
            "tiles" => {
                for (id, row) in ["#tile-dimension", "#tile-count", "#pixel-count"]
                    .into_iter()
                    .zip(r.rows)
                {
                    block.child(id).write(row.value)
                }
                block
                    .child(".tile-figure")
                    .css("--cells", &(1_u32 << (n as u32)).min(24).to_string());
            }
            "dispatch" => {
                for (i, result) in block.many(".dispatch-result").iter().enumerate() {
                    result.flag("hidden", n as usize != i)
                }
            }
            "frames" => block.flag("data-stalled", n == 0.),
            _ => unreachable!(),
        }
    });
}
fn election(input: HtmlInputElement) {
    let rows = all(".election-data tbody tr")
        .into_iter()
        .map(|row| {
            let text = ["th", "td"]
                .map(|s| row.child(s).text_content().unwrap_or_default())
                .join(" ")
                .to_lowercase();
            (row, text)
        })
        .collect::<Vec<_>>();
    on(&input, "input", move |e| {
        let query = target(&e)
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .value()
            .to_lowercase();
        let mut count = 0;
        for (row, label) in &rows {
            let found = query.split_whitespace().all(|word| label.contains(word));
            row.flag("hidden", !found);
            count += usize::from(found);
        }
        one("#found").write(format!(
            "{count} {}",
            if count == 1 { "Eintrag" } else { "Einträge" }
        ));
        one(".election-data .table-wrap").set_scroll_top(0);
    })
}
fn contents() {
    let headings = all(".article-toc a[href^='#']:not(.to-top)")
        .into_iter()
        .filter_map(|link| {
            let heading =
                document().get_element_by_id(link.attr("href").trim_start_matches('#'))?;
            Some((link, heading))
        })
        .collect::<Vec<_>>();
    if headings.is_empty() {
        return;
    }
    let selected = Cell::new(usize::MAX);
    let queued = Rc::new(Cell::new(false));
    let update = Rc::new(move || {
        let top = (window()
            .inner_height()
            .ok()
            .and_then(|n| n.as_f64())
            .unwrap_or(0.)
            * 0.27)
            .max(98.);
        let at = headings
            .iter()
            .rposition(|(_, heading)| heading.get_bounding_client_rect().top() <= top)
            .unwrap_or(0);
        if selected.replace(at) != at {
            for (i, (link, _)) in headings.iter().enumerate() {
                if i == at {
                    link.set("aria-current", "location")
                } else {
                    let _ = link.remove_attribute("aria-current");
                }
            }
        }
    });
    update();
    for event in ["scroll", "resize", "load"] {
        let queued = queued.clone();
        let update = update.clone();
        on(&window(), event, move |_| {
            if queued.replace(true) {
                return;
            }
            let queued = queued.clone();
            let update = update.clone();
            frame(move || {
                queued.set(false);
                update()
            })
        })
    }
}
fn images() {
    let shots = all(".product-shot img,.evidence img");
    if shots.is_empty() {
        return;
    }
    let Ok(dialog) = document()
        .create_element("dialog")
        .unwrap()
        .dyn_into::<HtmlDialogElement>()
    else {
        return;
    };
    dialog.set_class_name("image-dialog");
    dialog.set("aria-label", "Image detail");
    let close = document().create_element("button").unwrap();
    close.set("aria-label", "Close image");
    close.set("type", "button");
    close.set_class_name("icon-button");
    close.set_inner_html(&icon("close", 22).into_string());
    let img = document().create_element("img").unwrap();
    let _ = dialog.append_child(&close);
    let _ = dialog.append_child(&img);
    let _ = document().body().unwrap().append_child(&dialog);
    for shot in shots {
        let zoom = document().create_element("button").unwrap();
        zoom.set("type", "button");
        zoom.set_class_name("image-open");
        zoom.set("aria-label", format!("Enlarge {}", shot.attr("alt")));
        let _ = shot.replace_with_with_node_1(&zoom);
        let _ = zoom.append_child(&shot);
    }
    on(&document(), "click", move |e| {
        let Some(t) = target(&e) else { return };
        if let Some(zoom) = t.parent(".image-open") {
            let shot = zoom.child("img");
            img.set("src", shot.attr("src"));
            img.set("alt", shot.attr("alt"));
            let _ = dialog.show_modal();
        } else if t.parent(".image-dialog").is_some() {
            dialog.close()
        }
    })
}

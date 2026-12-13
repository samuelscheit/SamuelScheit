use super::*;
use nativeview::{
    style::tw,
    ui::{Input, InputSlots},
    view::{Match, Show},
};
impl Ui {
    pub(in crate::native) fn inbox(&self, panel: Panel) -> AnyView {
        let d = self.state.inbox;
        let c = self.ink;
        let close = tap(
            "Back to site",
            row(7.).padding_y(9.),
            (
                icon("back", 17., c.blue),
                text("Back to site", 15., 550, c.blue),
            ),
            move || d.panel.set(Panel::Closed),
        )
        .test_id("close-inbox");
        let top = node(
            spread()
                .width_pct(100.)
                .max_width_px(850.)
                .padding_xy(38., 10.)
                .at_with(MediaQuery::compact(), |m| m.padding_x(18.)),
        )
        .children((close, self.small("Private  ·  This device")));
        let view = match panel {
            Panel::Closed => unreachable!(),
            Panel::Unavailable(busy) => node(col(18.)).children((
                self.page_title("Inbox."),
                self.body(if busy {
                    "Another window has the inbox open. Close it and try again."
                } else {
                    "Your device’s local storage is unavailable. Existing notes are untouched."
                }),
                self.button("Try again", true, move || d.open()),
            )),
            Panel::List => self.inbox_list(d),
            Panel::Edit => self.editor(d),
            Panel::Discard => node(col(16.)).children((
                self.section_title("Discard changes?"),
                self.body("You’ll lose the edits made since the last save."),
                node(wrap(10.)).children((
                    self.button("Keep editing", true, move || d.panel.set(Panel::Edit))
                        .test_id("keep-editing"),
                    self.button("Discard changes", false, move || d.discard())
                        .test_id("discard-changes"),
                )),
            )),
            Panel::Review(v, approved) => self.review(d, v, approved),
            Panel::Confirm(v) => self.remove(d, v),
        };
        let content = node(
            col(14.)
                .padding_xy(38., 20.)
                .at_with(MediaQuery::compact(), |m| m.padding_x(18.))
                .max_width_px(850.)
                .width_pct(100.),
        )
        .child(view);
        self.window(top, content, "inbox-scroll")
    }
    fn notice(&self, d: Desk) -> impl View + use<> {
        let c = self.ink;
        Show::new(
            move || !d.notice.get().is_empty(),
            move || {
                Text(move || d.notice.get())
                    .test_id("inbox-notice")
                    .style(style(14., 490, c.blue))
            },
        )
    }
    fn kind_color(&self, kind: Kind) -> Color {
        let c = self.ink;
        match kind {
            Kind::Note => c.blue,
            Kind::Idea => c.orange,
            Kind::Journal => {
                if self.state.dark.peek() {
                    rgb(0xb9a2ff)
                } else {
                    rgb(0x7141e3)
                }
            }
        }
    }
    fn capture_choices(&self, d: Desk) -> Node {
        let c = self.ink;
        let choices = KINDS.map(|kind| {
            let (glyph, hint) = match kind {
                Kind::Note => ("pen-line", "Keep a link, a reminder or a thought."),
                Kind::Idea => ("blocks", "Describe a problem you want to solve."),
                Kind::Journal => ("book", "Record a technical decision or discovery."),
            };
            let ink = self.kind_color(kind);
            let tile = node(
                col(0.)
                    .width_px(40.)
                    .height_px(40.)
                    .border_radius(12.)
                    .bg(c.surface)
                    .align_items(FlexAlign::Center)
                    .justify_content(FlexJustify::Center),
            )
            .child(icon(glyph, 21., ink));
            let label = node(col(4.).flex_grow(1.).flex_shrink(1.).flex_basis_pct(0.))
                .children((text(kind.label(), 17., 600, c.ink), self.small(hint)));
            tap(
                kind.label(),
                self.panel().flex_row().align_items(FlexAlign::Center),
                (tile, label, icon("arrow", 17., c.mid)),
                move || d.editor(kind),
            )
            .test_id(format!("capture-{kind:?}"))
        });
        node(col(12.)).children((
            self.body("Choose what to write."),
            Vec::from(choices),
            self.small(
                "Drafts stay on this device. Review a version before copying or exporting it.",
            ),
        ))
    }
    fn inbox_list(&self, d: Desk) -> Node {
        let head = node(spread()).children((
            self.page_title("Inbox."),
            self.button("+ New", true, move || {
                d.editor(d.filter.peek().unwrap_or_default())
            })
            .test_id("new-entry"),
        ));
        if d.with(Inbox::is_empty) {
            return node(col(14.)).children((head, self.notice(d), self.capture_choices(d)));
        }
        let ui = self.clone();
        let filters = Match::new(
            move || d.filter.get(),
            move |selected: &Option<Kind>| {
                let buttons = std::iter::once(None)
                    .chain(KINDS.map(Some))
                    .map(|k| {
                        ui.button(k.map_or("All", Kind::label), k == *selected, move || {
                            d.filter.set(k)
                        })
                    })
                    .collect::<Vec<_>>();
                node(wrap(6.)).children(buttons)
            },
        );
        let ui = self.clone();
        let list = Match::new(
            move || (d.query.get(), d.filter.get()),
            move |(q, k): &(String, Option<Kind>)| {
                let rows = d.with(|db| {
                    db.list(*k, q)
                        .into_iter()
                        .map(|e| ui.list_item(e, d))
                        .collect::<Vec<_>>()
                });
                if rows.is_empty() {
                    return node(ui.panel()).children((
                        ui.section_title("No matches"),
                        ui.body("Try another phrase or choose a different kind of entry."),
                        ui.button("Clear search and filters", false, move || {
                            d.query.set(String::new());
                            d.filter.set(None)
                        }),
                    ));
                }
                node(col(12.)).children(rows)
            },
        );
        let search = view! {
            Input(
                slots:InputSlots::default().field(tw!("min-h-11 rounded-xl")),
                test_id:"inbox-search", placeholder:"Search notes", accessibility_label:"Search notes",
                value:d.query, on_change:move|q:String|d.query.set(q),
                nv_style:TypedStyle::new().width_pct(100.)
            )
        };
        node(col(16.)).children((head, self.notice(d), search, filters, list))
    }
    fn list_item(&self, entry: &Entry, d: Desk) -> Node {
        let v = entry.version;
        let title = entry.content.name();
        let kind = entry.content.kind;
        let c = self.ink;
        let tone = self.kind_color(kind);
        let date = entry
            .updated
            .with_timezone(&chrono_tz::Europe::Berlin)
            .format("%-d %b · %H:%M")
            .to_string();
        let badge = node(row(7.)).children((
            node(
                col(0.)
                    .bg(tone)
                    .width_px(8.)
                    .height_px(8.)
                    .border_radius(4.),
            ),
            self.small(kind.label()),
        ));
        let head = node(spread()).children((badge, self.small(date)));
        let snippet = entry
            .content
            .body
            .lines()
            .skip(usize::from(entry.content.title.trim().is_empty()))
            .collect::<Vec<_>>()
            .join(" ");
        let excerpt = (!snippet.is_empty())
            .then(|| self.small(snippet.chars().take(105).collect::<String>()));
        let action = if entry.approved {
            "Reviewed  ·  Export"
        } else {
            "Open draft"
        };
        let last =
            node(row(6.)).children((text(action, 14., 520, c.blue), icon("arrow", 14., c.blue)));
        tap(
            &format!("{title}, {}", kind.label()),
            self.panel(),
            (head, text(title, 20., 600, c.ink), excerpt, last),
            move || d.review(v),
        )
        .test_id(format!("note-{}", v.id))
    }
    fn editor(&self, d: Desk) -> Node {
        let editing = d.form.with_untracked(|f| f.version.is_some());
        let title = node(spread()).children((
            self.section_title(if editing { "Edit draft" } else { "New draft" }),
            self.button("Cancel", false, move || d.cancel_edit())
                .test_id("cancel-edit"),
        ));
        let ui = self.clone();
        let kinds = Match::new(
            move || d.form.with(|f| f.draft.kind),
            move |&kind: &Kind| {
                node(wrap(6.)).children(Vec::from(KINDS.map(|k| {
                    ui.button(k.label(), kind == k, move || {
                        d.form.with_mut(|f| f.draft.kind = k)
                    })
                    .test_id(format!("kind-{k:?}"))
                })))
            },
        );
        let fields = view! {
            Input(
                slots:InputSlots::default().field(tw!("min-h-11 rounded-xl")),
                test_id:"entry-title",label:"Title",placeholder:"Optional",accessibility_label:"Title",
                value:move||d.form.with(|f|f.draft.title.clone()),
                on_change:move|v:String|d.form.with_mut(|f|f.draft.title=v),
                nv_style:TypedStyle::new().width_pct(100.)
            )
            Input(
                test_id:"entry-body",label:"Text",multiline:true,accessibility_label:"Note text",placeholder:"What’s on your mind?",
                value:move||d.form.with(|f|f.draft.body.clone()),
                on_change:move|v:String|d.form.with_mut(|f|f.draft.body=v),
                slots:InputSlots::default().field(tw!("min-h-36 rounded-xl")),
                nv_style:TypedStyle::new().width_pct(100.)
            )
        };
        let buttons = node(wrap(10.)).children((
            self.button("Save locally", true, move || d.save(false))
                .test_id("save-draft"),
            self.button("Review text", false, move || d.save(true))
                .test_id("review-draft"),
        ));
        node(col(15.)).children((
            title,
            kinds,
            fields,
            buttons,
            self.notice(d),
            self.small(
                "Only saved drafts survive closing the app. Review saves a local copy first.",
            ),
        ))
    }
    fn review(&self, d: Desk, v: Version, approved: bool) -> Node {
        let draft = d.with(|db| db.entry(v).unwrap().content.clone());
        let top = node(spread()).children((
            self.button("← Inbox", false, move || d.list(""))
                .test_id("back-inbox"),
            self.button("Edit", false, move || d.edit(v))
                .test_id("edit-draft"),
        ));
        let explanation = if approved {
            "Approved for export. Editing creates a new draft for review."
        } else {
            "Check the exact Markdown below. Approval only applies to this version."
        };
        let body = Text(draft.markdown())
            .test_id("export-preview")
            .style(style(16., 430, self.ink.ink).line_height_ratio(1.45));
        let actions = if approved {
            node(wrap(8.)).children((
                self.button("Copy Markdown", true, move || d.copy(v))
                    .test_id("copy-markdown"),
                self.button("Export .md", false, move || d.export(v))
                    .test_id("export-markdown"),
            ))
        } else {
            node(wrap(8.)).child(
                self.button("Approve this version", true, move || d.approve(v))
                    .test_id("approve"),
            )
        };
        let remove = tap(
            "Delete draft",
            row(6.).padding_y(12.),
            text("Delete draft", 14., 530, self.ink.mid),
            move || d.panel.set(Panel::Confirm(v)),
        )
        .test_id("delete-draft");
        node(col(16.)).children((
            top,
            self.page_title(if approved { "Reviewed." } else { "Review." }),
            self.small(format!("{}  ·  Version {}", draft.kind.label(), v.revision)),
            self.body(explanation),
            node(self.panel().bg(self.ink.surface)).child(body),
            actions,
            self.notice(d),
            remove,
        ))
    }
    fn remove(&self, d: Desk, v: Version) -> Node {
        let title = d.with(|db| db.entry(v).unwrap().content.name());
        let choices = node(wrap(8.)).children((
            self.button("Keep draft", false, move || d.review(v))
                .test_id("keep-draft"),
            self.button("Delete permanently", true, move || d.remove(v))
                .test_id("confirm-delete"),
        ));
        node(col(18.)).children((self.section_title("Delete this draft?"),self.body(title),self.small("This removes the draft from this device. Existing exports stay where you saved them."),choices,self.notice(d)))
    }
}

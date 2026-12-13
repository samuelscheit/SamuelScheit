//! Native-only capture and export. No public route, network client or publish action.
mod export;
mod store;
mod ui;
use super::*;
use anyhow::{Context, Result, bail};
use nativeview::{app::DirectHostHandle, reactive::Signal};
use nativeview_clipboard::{ClipboardBackend, DirectClipboardClient};
use nativeview_filesystem::{DirectFilesystemClient, FilesystemBackend, StandardPathKind};
use std::path::PathBuf;
use store::{Draft, Entry, Inbox, KINDS, Kind, Removal, Version};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Panel {
    Closed,
    List,
    Edit,
    Discard,
    Review(Version, bool),
    Confirm(Version),
    Unavailable(bool),
}
#[derive(Clone, Default)]
struct Form {
    version: Option<Version>,
    draft: Draft,
}
#[derive(Clone, Copy)]
pub(super) struct Desk {
    pub panel: LocalSignal<Panel>,
    db: LocalSignal<Option<Inbox>>,
    form: LocalSignal<Form>,
    filter: LocalSignal<Option<Kind>>,
    query: LocalSignal<String>,
    notice: Signal<String>,
    host: LocalSignal<DirectHostHandle>,
}
impl Desk {
    pub fn new() -> Self {
        Self {
            panel: LocalSignal::new(Panel::Closed),
            db: LocalSignal::new(None),
            form: LocalSignal::new(Form::default()),
            filter: LocalSignal::new(None),
            query: LocalSignal::new(String::new()),
            notice: Signal::new(String::new()),
            host: LocalSignal::new(nativeview::app::use_direct_host()),
        }
    }
    fn directory(self, kind: StandardPathKind) -> Result<PathBuf> {
        let host = self.host.peek();
        let client = host
            .client::<DirectFilesystemClient>()
            .context("No filesystem service on this device")?;
        let path = client
            .standard_path(kind)
            .map_err(|s| anyhow::anyhow!("Storage unavailable ({s:?})"))?;
        let path = PathBuf::from(path);
        anyhow::ensure!(path.is_absolute(), "Invalid local app directory");
        Ok(path)
    }
    pub fn open(self) {
        self.notice.set(String::new());
        if self.db.with_untracked(Option::is_none) {
            match self
                .directory(StandardPathKind::Data)
                .and_then(|p| Inbox::open(&p))
            {
                Ok(db) => self.db.set(Some(db)),
                Err(error) => {
                    let busy = matches!(
                        error.downcast_ref::<std::fs::TryLockError>(),
                        Some(std::fs::TryLockError::WouldBlock)
                    );
                    self.panel.set(Panel::Unavailable(busy));
                    return;
                }
            }
        }
        let editing = self
            .form
            .with_untracked(|f| f.version.is_some() || f.draft != Draft::default());
        self.panel
            .set(if editing { Panel::Edit } else { Panel::List })
    }
    fn with<T>(self, f: impl FnOnce(&Inbox) -> T) -> T {
        self.db
            .with_untracked(|db| f(db.as_ref().expect("opened inbox")))
    }
    fn write<T>(self, f: impl FnOnce(&mut Inbox) -> Result<T>) -> Option<T> {
        match self.db.with_mut(|db| f(db.as_mut().expect("opened inbox"))) {
            Ok(v) => Some(v),
            Err(e) => {
                self.notice.set(format!("Couldn’t save changes. {e}"));
                None
            }
        }
    }
    fn editor(self, kind: Kind) {
        self.edit_form(Form {
            version: None,
            draft: Draft {
                kind,
                ..Draft::default()
            },
        })
    }
    fn edit(self, v: Version) {
        let draft = self.with(|db| db.entry(v).unwrap().content.clone());
        self.edit_form(Form {
            version: Some(v),
            draft,
        })
    }
    fn edit_form(self, form: Form) {
        self.form.set(form);
        self.notice.set(String::new());
        self.panel.set(Panel::Edit)
    }
    fn cancel_edit(self) {
        let changed = self.form.with_untracked(|form| match form.version {
            Some(v) => self.with(|db| db.entry(v).is_ok_and(|e| e.content != form.draft)),
            None => !form.draft.title.is_empty() || !form.draft.body.is_empty(),
        });
        if changed {
            self.panel.set(Panel::Discard)
        } else {
            self.discard()
        }
    }
    fn discard(self) {
        if let Some(v) = self.form.with_untracked(|form| form.version) {
            self.review(v)
        } else {
            self.list("")
        }
    }
    fn list(self, msg: &str) {
        self.form.set(Form::default());
        self.notice.set(msg.to_string());
        self.panel.set(Panel::List)
    }
    fn save(self, review: bool) {
        let form = self.form.peek();
        if form.draft.body.trim().is_empty() {
            self.notice.set("Add some text before saving.".into());
            return;
        }
        let Some(v) = self.write(|book| book.save(form.version, form.draft)) else {
            return;
        };
        self.query.set(String::new());
        self.filter.set(None);
        if review {
            self.review(v)
        } else {
            self.list("Saved on this device.")
        }
    }
    fn review(self, v: Version) {
        self.form.set(Form::default());
        self.notice.set(String::new());
        let approved = self.with(|db| db.entry(v).unwrap().approved);
        self.panel.set(Panel::Review(v, approved))
    }
    fn approve(self, v: Version) {
        if self.write(|db| db.approve(v)).is_some() {
            self.review(v)
        }
    }
    fn remove(self, v: Version) {
        if let Some(outcome) = self.write(|db| db.remove(v)) {
            self.list(match outcome {
                Removal::Complete => "Deleted from this device.",
                Removal::CleanupPending => "Removed from Inbox. Storage cleanup couldn’t finish.",
            })
        }
    }
    fn copy(self, v: Version) {
        let Ok(file) = self.with(|db| db.export(v)) else {
            self.notice.set("Review this version first.".into());
            return;
        };
        let host = self.host.peek();
        let copied = host
            .client::<DirectClipboardClient>()
            .is_some_and(|c| c.write_text(&file.markdown).is_ok());
        self.notice.set(
            if copied {
                "Markdown copied."
            } else {
                "The clipboard is unavailable."
            }
            .into(),
        );
    }
    fn export(self, v: Version) {
        self.notice.set(String::new());
        if let Err(e) = self.export_file(v) {
            self.notice.set(format!("Couldn’t export. {e}"))
        }
    }
    fn export_file(self, v: Version) -> Result<()> {
        let file = self.with(|db| db.export(v))?;
        if cfg!(any(target_os = "ios", target_os = "android")) {
            self.present_export(file.attachment(&self.directory(StandardPathKind::Cache)?)?)
        } else {
            let folder = self
                .directory(StandardPathKind::Downloads)?
                .join(export::DESKTOP_FOLDER);
            file.save(&folder)?;
            self.notice.set(format!(
                "Saved in Downloads / {} / {}",
                export::DESKTOP_FOLDER,
                file.name
            ));
            Ok(())
        }
    }
    fn present_export(self, file: export::Attachment) -> Result<()> {
        use nativeview::modules::share::{
            DirectShareClient, ShareAsyncBackend, ShareOutcome, SharePayload,
        };
        let host = self.host.peek();
        let Some(client) = host.client::<DirectShareClient>() else {
            bail!("Your device can’t open the export sheet.")
        };
        let notice = self.notice;
        let payload = SharePayload {
            title: Some("Export Markdown".into()),
            text: None,
            url: None,
            file_paths: vec![file.path.to_string_lossy().into_owned()],
            subject: None,
        };
        let _ = client.share(
            payload,
            Box::new(move |result| {
                let msg = match &result {
                    Ok(r) if r.outcome == ShareOutcome::Completed => "Shared Markdown.",
                    Ok(_) => "Export cancelled.",
                    Err(_) => "Unable to export. You can still copy the Markdown.",
                };
                let _ = notice.try_set(msg.to_owned());
                // Android's chooser reports selection before the recipient reads
                // the URI. Leave successful handoffs in the device's private cache.
                if cfg!(target_os = "android")
                    && matches!(result, Ok(ref r) if r.outcome == ShareOutcome::Completed)
                {
                    let _ = file.directory.keep();
                } else {
                    drop(file.directory);
                }
            }),
        );
        Ok(())
    }
}

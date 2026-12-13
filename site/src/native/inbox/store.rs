//! Device-local drafts. An approval belongs to an exact saved revision. The only
//! operation that can give the export UI bytes checks it again at the time of use.
use crate::catalog::{normalized, slugify};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Utc};
use nativeview_storage::{KvStore, MAX_BATCH_OPS};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

const PREFIX: &[u8] = b"entry/";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Note,
    Idea,
    Journal,
}
pub const KINDS: [Kind; 3] = [Kind::Note, Kind::Idea, Kind::Journal];
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Note => "Quick note",
            Self::Idea => "Project idea",
            Self::Journal => "Journal draft",
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub kind: Kind,
    pub title: String,
    pub body: String,
}
impl Draft {
    pub fn name(&self) -> String {
        let full = if self.title.trim().is_empty() {
            self.body.trim().lines().next().unwrap_or_default()
        } else {
            self.title.trim()
        };
        if full.chars().count() > 64 {
            format!("{}…", full.chars().take(63).collect::<String>())
        } else {
            full.into()
        }
    }
    pub fn markdown(&self) -> String {
        if self.title.trim().is_empty() {
            format!("{}\n", self.body.trim_end())
        } else {
            format!("# {}\n\n{}\n", self.title.trim(), self.body.trim_end())
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub id: u64,
    pub revision: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub version: Version,
    pub content: Draft,
    pub updated: DateTime<Utc>,
    pub approved: bool,
}
impl Entry {
    fn key(&self) -> Vec<u8> {
        format!("entry/{}", self.version.id).into_bytes()
    }
    pub fn matches(&self, kind: Option<Kind>, query: &str) -> bool {
        if kind.is_some_and(|k| k != self.content.kind) {
            return false;
        }
        let terms = normalized(query);
        if terms.trim().is_empty() {
            return true;
        }
        let text = normalized(&format!(
            "{} {} {}",
            self.content.kind.label(),
            self.content.title,
            self.content.body
        ));
        terms.split_whitespace().all(|word| text.contains(word))
    }
}
pub struct Export {
    pub name: String,
    pub markdown: String,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Removal {
    Complete,
    CleanupPending,
}

pub struct Inbox {
    db: KvStore,
    entries: BTreeMap<u64, Entry>,
    // Keep an independent handle. Compaction replaces the log's inode.
    _writer: Option<fs::File>,
}
impl Inbox {
    pub fn open(root: &Path) -> Result<Self> {
        let dir = root.join("com.samuelscheit.portfolio");
        fs::create_dir_all(&dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
        }
        let writer = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("inbox.lock"))?;
        writer.try_lock()?;
        Self::load(KvStore::open(dir.join("inbox.nv-wal"))?, Some(writer))
    }
    fn load(db: KvStore, writer: Option<fs::File>) -> Result<Self> {
        ensure!(
            db.open_info().key_count <= MAX_BATCH_OPS as u64,
            "inbox exceeds scan capacity"
        );
        let mut entries = BTreeMap::new();
        for row in db.scan_prefix(PREFIX, MAX_BATCH_OPS as u32) {
            let item: Entry = serde_json::from_slice(&row.value)?;
            ensure!(item.key() == row.key, "invalid local note identifier");
            entries.insert(item.version.id, item);
        }
        Ok(Self {
            db,
            entries,
            _writer: writer,
        })
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn list(&self, filter: Option<Kind>, query: &str) -> Vec<&Entry> {
        let mut result: Vec<_> = self
            .entries
            .values()
            .filter(|e| e.matches(filter, query))
            .collect();
        result.sort_by_key(|e| std::cmp::Reverse((e.updated, e.version.id)));
        result
    }
    pub fn entry(&self, v: Version) -> Result<&Entry> {
        let e = self.entries.get(&v.id).context("entry no longer exists")?;
        ensure!(e.version == v, "draft changed since review");
        Ok(e)
    }
    fn commit(&mut self, entry: Entry) -> Result<Version> {
        let v = entry.version;
        self.db.put(&entry.key(), &serde_json::to_vec(&entry)?)?;
        self.entries.insert(v.id, entry);
        if self.db.log_bytes() > 4 * 1024 * 1024
            && self.db.log_bytes()
                > self
                    .entries
                    .values()
                    .map(|e| e.content.body.len() as u64)
                    .sum::<u64>()
                    * 3
        {
            // The put is already durable. Retrying compaction on a later write is safe.
            let _ = self.db.compact();
        }
        Ok(v)
    }
    pub fn save(&mut self, previous: Option<Version>, draft: Draft) -> Result<Version> {
        ensure!(!draft.body.trim().is_empty(), "write something first");
        ensure!(
            !draft.title.contains(['\n', '\r']),
            "use a single line for the title"
        );
        let now = Utc::now();
        let version = if let Some(v) = previous {
            if self.entry(v)?.content == draft {
                return Ok(v);
            }
            Version {
                id: v.id,
                revision: v
                    .revision
                    .checked_add(1)
                    .context("revision limit reached")?,
            }
        } else {
            ensure!(self.entries.len() < MAX_BATCH_OPS, "inbox full");
            let id = (now.timestamp_micros() as u64).max(
                self.entries
                    .last_key_value()
                    .map_or(1, |(&k, _)| k.saturating_add(1)),
            );
            ensure!(!self.entries.contains_key(&id), "duplicate local ID");
            Version { id, revision: 1 }
        };
        self.commit(Entry {
            version,
            content: draft,
            updated: now,
            approved: false,
        })
    }
    pub fn approve(&mut self, v: Version) -> Result<()> {
        let mut item = self.entry(v)?.clone();
        item.approved = true;
        self.commit(item)?;
        Ok(())
    }
    pub fn export(&self, v: Version) -> Result<Export> {
        let item = self.entry(v)?;
        ensure!(item.approved, "review this revision before export");
        let title = slugify(&item.content.name());
        let slug = if title.is_empty() { "draft" } else { &title };
        let name = format!("{slug}-{}-v{}.md", v.id, v.revision);
        Ok(Export {
            name,
            markdown: item.content.markdown(),
        })
    }
    pub fn remove(&mut self, v: Version) -> Result<Removal> {
        let key = self.entry(v)?.key();
        ensure!(self.db.delete(&key)?, "could not delete note");
        self.entries.remove(&v.id);
        // The deletion is durable. Even if cleanup runs out of space the UI
        // must leave this revision and never offer it for review or export.
        Ok(match self.db.compact() {
            Ok(_) => Removal::Complete,
            Err(_) => Removal::CleanupPending,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approval_cannot_be_reused_after_edits_or_deletion() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = Inbox::open(dir.path()).unwrap();
        assert!(book.save(None, Draft::default()).is_err());
        let mut draft = Draft {
            title: "../../Über Café".into(),
            kind: Kind::Idea,
            body: "Mixed 日本語\n\n  * one".into(),
        };
        let v = book.save(None, draft.clone()).unwrap();
        assert!(book.export(v).is_err());
        assert_eq!(book.list(Some(Kind::Idea), "uber 日本語").len(), 1);
        assert!(book.list(Some(Kind::Note), "").is_empty());
        book.approve(v).unwrap();
        drop(book);
        let mut book = Inbox::open(dir.path()).unwrap();
        let note = book.export(v).unwrap();
        assert_eq!(note.markdown, draft.markdown());
        assert!(!note.name.contains('/') && !note.name.contains(".."));
        assert_eq!(book.save(Some(v), draft.clone()).unwrap(), v);
        draft.body.push_str(" updated");
        let next = book.save(Some(v), draft).unwrap();
        assert!(book.approve(v).is_err() && book.export(v).is_err() && book.export(next).is_err());
        book.approve(next).unwrap();
        assert!(book.export(next).unwrap().markdown.ends_with(" updated\n"));
        assert_eq!(book.remove(next).unwrap(), Removal::Complete);
        drop(book);
        let book = Inbox::open(dir.path()).unwrap();
        assert!(book.list(None, "").is_empty() && book.export(next).is_err())
    }
    #[test]
    fn only_one_process_can_change_a_local_inbox_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = Inbox::open(dir.path()).unwrap();
        let a = book
            .save(
                None,
                Draft {
                    body: "Persist".into(),
                    ..Draft::default()
                },
            )
            .unwrap();
        assert!(Inbox::open(dir.path()).is_err());
        book.remove(a).unwrap();
        assert!(
            Inbox::open(dir.path()).is_err(),
            "compaction must keep the writer lock"
        );
        drop(book);
        assert!(Inbox::open(dir.path()).unwrap().list(None, "").is_empty());
    }

    #[test]
    fn deletion_survives_failed_space_reclamation() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = Inbox::open(dir.path()).unwrap();
        let v = book
            .save(
                None,
                Draft {
                    body: "Private entry".into(),
                    ..Draft::default()
                },
            )
            .unwrap();
        let obstacle = dir
            .path()
            .join("com.samuelscheit.portfolio/inbox.nv-wal.compact.tmp");
        fs::create_dir(&obstacle).unwrap();
        assert_eq!(book.remove(v).unwrap(), Removal::CleanupPending);
        assert!(book.entry(v).is_err());
        drop(book);
        fs::remove_dir(&obstacle).unwrap();
        assert!(Inbox::open(dir.path()).unwrap().entry(v).is_err());
    }

    #[test]
    fn duplicate_titles_are_distinct_and_untitled_notes_stay_exact() {
        let mut book = Inbox::load(KvStore::in_memory(), None).unwrap();
        let d = Draft {
            body: "One line\nAnother line".to_string(),
            ..Default::default()
        };
        let a = book.save(None, d.clone()).unwrap();
        let b = book.save(None, d).unwrap();
        assert_ne!(a, b);
        book.approve(a).unwrap();
        assert_eq!(book.export(a).unwrap().markdown, "One line\nAnother line\n");
        assert!(book.export(b).is_err());
    }
}

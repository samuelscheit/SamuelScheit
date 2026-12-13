//! Write only a reviewed snapshot. A partial write never replaces a previous export.
use super::store::Export;
use anyhow::{Result, ensure};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use tempfile::{NamedTempFile, TempDir};

pub(super) const DESKTOP_FOLDER: &str = "Samuel Scheit Exports";

pub(super) struct Attachment {
    pub path: PathBuf,
    pub directory: TempDir,
}

impl Export {
    pub(super) fn save(&self, directory: &Path) -> Result<PathBuf> {
        fs::create_dir_all(directory)?;
        ensure!(!directory.is_symlink(), "Choose a regular export folder.");
        let dest = directory.join(&self.name);
        let mut staging = NamedTempFile::new_in(directory)?;
        staging.write_all(self.markdown.as_bytes())?;
        staging.as_file().sync_all()?;
        match staging.persist_noclobber(&dest) {
            Ok(_) => {}
            Err(e) if e.error.kind() == ErrorKind::AlreadyExists => {
                let info = fs::symlink_metadata(&dest)?;
                ensure!(
                    info.is_file()
                        && info.len() == self.markdown.len() as u64
                        && fs::read(&dest)? == self.markdown.as_bytes(),
                    "A different file already exists at this destination."
                );
            }
            Err(e) => return Err(e.error.into()),
        }
        Ok(dest)
    }

    pub(super) fn attachment(&self, cache: &Path) -> Result<Attachment> {
        let root = cache.join("nv_share");
        fs::create_dir_all(&root)?;
        ensure!(!root.is_symlink(), "Invalid local export folder.");
        let directory = tempfile::Builder::new()
            .prefix("export-")
            .tempdir_in(root)?;
        let path = self.save(directory.path())?;
        Ok(Attachment { path, directory })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Export {
        Export {
            name: "test-note-v2.md".into(),
            markdown: "# Café\n\n日本語 👋\n".into(),
        }
    }

    #[test]
    fn repeat_exports_leave_unrelated_files_alone() {
        let dir = tempfile::tempdir().unwrap();
        let file = sample();
        let dest = file.save(dir.path()).unwrap();
        assert_eq!(fs::read_to_string(&dest).unwrap(), file.markdown);
        assert_eq!(file.save(dir.path()).unwrap(), dest);
        fs::write(&dest, "User revision").unwrap();
        assert!(file.save(dir.path()).is_err());
        assert_eq!(fs::read_to_string(&dest).unwrap(), "User revision");
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn export_cannot_follow_a_symlink_even_for_identical_contents() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let file = sample();
        let external = dir.path().join("elsewhere");
        fs::write(&external, &file.markdown).unwrap();
        symlink(&external, dir.path().join(&file.name)).unwrap();
        assert!(file.save(dir.path()).is_err());
        let alias = dir.path().join("alias");
        symlink(dir.path(), &alias).unwrap();
        assert!(file.save(&alias).is_err());
    }

    #[test]
    fn cancelling_one_sheet_leaves_another_export_intact() {
        let dir = tempfile::tempdir().unwrap();
        let file = sample();
        let a = file.attachment(dir.path()).unwrap();
        let b = file.attachment(dir.path()).unwrap();
        assert_ne!(a.path, b.path);
        let old = a.path.clone();
        drop(a);
        assert!(!old.exists());
        assert_eq!(fs::read_to_string(&b.path).unwrap(), file.markdown);
        let folder = b.directory.path().to_owned();
        drop(b);
        assert!(!folder.exists());
    }
}

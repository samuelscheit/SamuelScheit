use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use portfolio::{activity::Activity, catalog::Catalog, screen::Portfolio};
use serde::de::DeserializeOwned;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub struct Site {
    pub repo: PathBuf,
    pub site: PathBuf,
}
impl Site {
    #[cfg(test)]
    pub fn new() -> Self {
        Self::from_repo(None)
    }
    pub fn from_repo(repo: Option<&Path>) -> Self {
        let repo = repo.map(Path::to_path_buf).unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .to_path_buf()
        });
        Self {
            site: repo.join("site"),
            repo,
        }
    }
    pub fn data(&self, name: &str) -> PathBuf {
        self.site.join("data").join(format!("{name}.json"))
    }
    pub fn read<T: DeserializeOwned>(&self, name: &str) -> Result<T> {
        serde_json::from_slice(&fs::read(self.data(name))?)
            .with_context(|| format!("invalid {name}.json"))
    }
    pub fn app(&self) -> Result<Portfolio> {
        let catalog = Catalog::read(&fs::read_to_string(self.data("projects"))?)?;
        let activity = Activity::new(
            &catalog,
            self.read("activity")?,
            self.read("calendar")?,
            self.read("personal-totals")?,
            false,
        )?;
        Ok(Portfolio { catalog, activity })
    }
    pub fn resource(&self, path: &str) -> Result<String> {
        let file = self.site.join(path.trim_start_matches('/'));
        let kind = match file.extension().and_then(|v| v.to_str()) {
            Some("svg") => "image/svg+xml",
            Some("woff2") => "font/woff2",
            Some("webp") => "image/webp",
            Some("png") => "image/png",
            Some("jpg") => "image/jpeg",
            _ => anyhow::bail!("unsupported resource {path}"),
        };
        let bytes = fs::read(&file).with_context(|| format!("missing asset {path}"))?;
        Ok(format!("data:{kind};base64,{}", STANDARD.encode(bytes)))
    }
}
pub fn atomic(path: &Path, data: impl AsRef<[u8]>) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("missing output folder")?)?;
    tmp.write_all(data.as_ref())?;
    tmp.flush()?;
    tmp.persist(path)?;
    Ok(())
}
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> Result<()> {
    let path = path.as_ref();
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}
/// Build only into a new directory. A failed render or validation retains the last complete export.
pub fn replace_dir(target: &Path, render: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let parent = target.parent().context("missing parent")?;
    let staging = tempfile::Builder::new()
        .prefix(".build-")
        .tempdir_in(parent)?;
    let next = staging.path().join("next");
    let previous = staging.path().join("previous");
    fs::create_dir(&next)?;
    render(&next)?;
    let replacing = target.exists();
    if replacing {
        ensure!(
            target.is_dir() && !target.is_symlink(),
            "expected real build directory"
        );
        fs::rename(target, &previous)?;
    }
    if let Err(e) = fs::rename(next, target) {
        if replacing {
            fs::rename(previous, target)?
        }
        return Err(e.into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn failed_export_preserves_original() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("build");
        super::write(target.join("old"), "good").unwrap();
        let failed = super::replace_dir(&target, |p| {
            super::write(p.join("new"), "incomplete")?;
            anyhow::bail!("failed")
        });
        assert!(failed.is_err());
        assert_eq!(std::fs::read_to_string(target.join("old")).unwrap(), "good");
        assert!(!target.join("new").exists())
    }
}

//! Foreground-only local updates for an existing static build.
use super::{Instant, Path, Result, Site, atomic, collect, ensure};
use std::{
    fs,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
pub fn watch(
    site: &Site,
    output: Option<&Path>,
    export: Option<&Path>,
    spotify: Option<&Path>,
    once: bool,
    open: bool,
) -> Result<()> {
    let default = site.site.join("preview");
    let folder = output.unwrap_or(&default);
    let path = folder.join("about/stats/index.html");
    let page = fs::read_to_string(&path)?;
    ensure!(
        page.contains("data-activity=\"dashboard\"")
            && page.contains("https://samuelscheit.com/about/stats/")
            && page.contains("data-activity-source")
            && page.contains("data-nv-ssr-hash"),
        "select a generated NVE portfolio directory"
    );
    let output = folder.join("activity-data.js");
    let stopped = Arc::new(AtomicBool::new(false));
    let done = Arc::clone(&stopped);
    let main = thread::current();
    if !once {
        ctrlc::set_handler(move || {
            done.store(true, Ordering::SeqCst);
            main.unpark()
        })?;
    }
    let mut current = site.app()?.activity;
    if open {
        let file = path.canonicalize()?;
        #[cfg(target_os = "macos")]
        std::process::Command::new("open").arg(&file).status()?;
        #[cfg(target_os = "linux")]
        std::process::Command::new("xdg-open").arg(&file).status()?;
        #[cfg(target_os = "windows")]
        std::process::Command::new("explorer.exe")
            .arg(&file)
            .status()?;
    }
    loop {
        let start = Instant::now();
        match collect(site, export, spotify, !once) {
            Ok(snapshot) => {
                current.snapshot = snapshot;
                current.live = !once && !stopped.load(Ordering::SeqCst);
            }
            Err(e) if once => return Err(e),
            Err(e) => {
                eprintln!("Keeping the last verified snapshot. {e}");
                current.live = false;
            }
        }
        atomic(&output, current.payload()?)?;
        if once || stopped.load(Ordering::SeqCst) {
            break;
        }
        thread::park_timeout(
            Duration::from_secs(60)
                .saturating_sub(start.elapsed())
                .max(Duration::from_secs(10)),
        );
        if stopped.load(Ordering::SeqCst) {
            break;
        }
    }
    if current.live {
        current.live = false;
        atomic(&output, current.payload()?)?
    }
    Ok(())
}

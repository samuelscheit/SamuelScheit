//! Only this local publisher reads developer histories and credentials.
mod activity;
mod build;
mod files;
mod github;
mod profile;
use anyhow::Result;
use clap::{Parser, Subcommand};
use files::Site;
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Build Samuel Scheit’s NativeView portfolio and refresh public activity")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Refresh curated GitHub facts and, where available, local activity. Rebuild the preview.
    Refresh {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        github_only: bool,
        #[arg(long, env = "WAKATIME_EXPORT")]
        wakatime: Option<PathBuf>,
    },
    /// Inspect local counters or replace the checked-in public snapshot.
    Activity {
        #[arg(long, env = "WAKATIME_EXPORT")]
        wakatime: Option<PathBuf>,
        #[arg(long)]
        stdout: bool,
    },
    /// Keep a local review build current while this command is open.
    Live {
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long, env = "WAKATIME_EXPORT")]
        wakatime: Option<PathBuf>,
        #[arg(long)]
        once: bool,
        #[arg(long)]
        open: bool,
    },
    /// Generate README fragments plus a clickable profile for GitHub.
    Profile,
    /// Generate the hosted site. Add --portable for a version that also works from Finder.
    Build {
        #[arg(long)]
        portable: bool,
        #[arg(long, conflicts_with = "portable")]
        both: bool,
    },
}
fn main() -> Result<()> {
    let site = Site::new();
    match Cli::parse().command {
        Action::Refresh {
            check,
            github_only,
            wakatime,
        } => {
            github::refresh(&site, check)?;
            if check {
                return Ok(());
            }
            if !github_only && activity::available(wakatime.as_deref())? {
                activity::publish(&site, wakatime.as_deref(), false)?;
            }
            build::generate(&site, true, false)
        }
        Action::Activity { wakatime, stdout } => {
            activity::publish(&site, wakatime.as_deref(), stdout)?;
            if stdout {
                Ok(())
            } else {
                build::generate(&site, true, false)
            }
        }
        Action::Live {
            output,
            wakatime,
            once,
            open,
        } => activity::watch(&site, output.as_deref(), wakatime.as_deref(), once, open),
        Action::Profile => profile::export(&site, &site.app()?),
        Action::Build { portable, both } => build::generate(&site, portable, both),
    }
}

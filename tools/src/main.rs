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
    /// Override the repository root (useful when running an installed binary in a clean worktree).
    #[arg(long, global = true, env = "SCHEIT_REPO")]
    repo: Option<PathBuf>,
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
        /// Update data files and GitHub profile only, skipping the local WASM/preview site build.
        #[arg(long)]
        no_build: bool,
        #[arg(long, env = "WAKATIME_EXPORT")]
        wakatime: Option<PathBuf>,
        #[arg(long, env = "SPOTIFY_EXPORT")]
        spotify: Option<PathBuf>,
    },
    /// Fast local-only intake: index AI logs, supplement WakaTime cache, and sync Spotify plays.
    Collect {
        #[arg(long, env = "WAKATIME_EXPORT")]
        wakatime: Option<PathBuf>,
        #[arg(long, env = "SPOTIFY_EXPORT")]
        spotify: Option<PathBuf>,
    },
    /// Inspect local counters or replace the checked-in public snapshot.
    Activity {
        #[arg(long, env = "WAKATIME_EXPORT")]
        wakatime: Option<PathBuf>,
        #[arg(long, env = "SPOTIFY_EXPORT")]
        spotify: Option<PathBuf>,
        #[arg(long)]
        stdout: bool,
    },
    /// Connect Spotify OAuth2 PKCE or sync playback history into the local ledger.
    Spotify {
        #[command(subcommand)]
        command: SpotifyAction,
    },
    /// Keep a local review build current while this command is open.
    Live {
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long, env = "WAKATIME_EXPORT")]
        wakatime: Option<PathBuf>,
        #[arg(long, env = "SPOTIFY_EXPORT")]
        spotify: Option<PathBuf>,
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
#[derive(Subcommand)]
enum SpotifyAction {
    /// Authorize Spotify via local OAuth2 PKCE (http://127.0.0.1:8888/callback).
    Auth {
        #[arg(long, env = "SPOTIFY_CLIENT_ID")]
        client_id: Option<String>,
        #[arg(long, env = "SPOTIFY_CLIENT_SECRET")]
        client_secret: Option<String>,
    },
    /// Import a Spotify export and/or sync recent plays from the Spotify Web API.
    Sync {
        #[arg(long, env = "SPOTIFY_EXPORT")]
        export: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let site = Site::from_repo(cli.repo.as_deref());
    match cli.command {
        Action::Refresh {
            check,
            github_only,
            no_build,
            wakatime,
            spotify,
        } => {
            github::refresh(&site, check)?;
            if check {
                return Ok(());
            }
            if !github_only && activity::available(wakatime.as_deref())? {
                activity::publish(&site, wakatime.as_deref(), spotify.as_deref(), false)?;
            }
            if no_build {
                profile::export(&site, &site.app()?)
            } else {
                build::generate(&site, true, false)
            }
        }
        Action::Collect { wakatime, spotify } => {
            activity::collect_local(wakatime.as_deref(), spotify.as_deref())
        }
        Action::Activity {
            wakatime,
            spotify,
            stdout,
        } => {
            activity::publish(&site, wakatime.as_deref(), spotify.as_deref(), stdout)?;
            if stdout {
                Ok(())
            } else {
                build::generate(&site, true, false)
            }
        }
        Action::Spotify { command } => match command {
            SpotifyAction::Auth {
                client_id,
                client_secret,
            } => activity::spotify::auth(client_id.as_deref(), client_secret.as_deref()),
            SpotifyAction::Sync { export } => activity::spotify::sync(export.as_deref()),
        },
        Action::Live {
            output,
            wakatime,
            spotify,
            once,
            open,
        } => activity::watch(
            &site,
            output.as_deref(),
            wakatime.as_deref(),
            spotify.as_deref(),
            once,
            open,
        ),
        Action::Profile => profile::export(&site, &site.app()?),
        Action::Build { portable, both } => build::generate(&site, portable, both),
    }
}

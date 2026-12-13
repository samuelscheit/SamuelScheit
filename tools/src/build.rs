use super::files::{Site, replace_dir, write};
use crate::profile::{self, Profile, Target};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{Datelike, Utc};
use portfolio::{
    DOMAIN,
    screen::{Portfolio, Route},
    web::{self, Assets},
};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
use walkdir::WalkDir;

const STYLE_ORDER: [&str; 11] = [
    "base",
    "covers",
    "projects",
    "reading",
    "story",
    "experiments",
    "editorial",
    "trials",
    "activity",
    "charts",
    "history",
];
fn stylesheet(site: &Site, portable: bool) -> Result<String> {
    let mut css = String::new();
    for name in STYLE_ORDER {
        css.push_str(&fs::read_to_string(
            site.site.join(format!("styles/{name}.css")),
        )?);
        css.push('\n');
    }
    let mut css = web::minify_css(&css);
    if portable {
        for font in ["geist", "mono"] {
            let file = format!("fonts/{font}.woff2");
            css = css.replace(&format!("./{file}"), &site.resource(&file)?)
        }
    }
    Ok(css)
}
fn asset(dir: &Path, name: &str, bytes: impl AsRef<[u8]>) -> Result<String> {
    let bytes = bytes.as_ref();
    let hash = format!("{:x}", Sha256::digest(bytes));
    write(dir.join(name), bytes)?;
    Ok(format!("/{name}?v={}", &hash[..12]))
}
struct Bindings {
    glue: String,
    wasm: Vec<u8>,
}
impl Bindings {
    fn compile(site: &Site) -> Result<Self> {
        let target = site.repo.join("target/wasm");
        // rustc keeps the source locations used by panic messages even without
        // debug sections. Never embed a publisher's absolute paths in the browser app.
        let mut flags = std::env::var("CARGO_ENCODED_RUSTFLAGS").ok().map_or_else(
            || {
                std::env::var("RUSTFLAGS")
                    .unwrap_or_default()
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            },
            |flags| {
                flags
                    .split('\x1f')
                    .filter(|v| !v.is_empty())
                    .map(str::to_owned)
                    .collect()
            },
        );
        if let Some(home) = std::env::home_dir() {
            flags.push(format!("--remap-path-prefix={}=/build", home.display()));
        }
        flags.push(format!(
            "--remap-path-prefix={}=/portfolio",
            site.repo.display()
        ));
        let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
            .current_dir(&site.repo)
            .args([
                "build",
                "--locked",
                "-p",
                "portfolio",
                "--no-default-features",
                "--features",
                "browser",
                "--target",
                "wasm32-unknown-unknown",
                "--profile",
                "browser",
            ])
            .env("CARGO_TARGET_DIR", &target)
            .env("CARGO_ENCODED_RUSTFLAGS", flags.join("\x1f"))
            .status()
            .context("starting the browser build")?;
        ensure!(status.success(), "browser compilation failed");
        let source = target.join("wasm32-unknown-unknown/browser/portfolio.wasm");
        let out = tempfile::tempdir()?;
        wasm_bindgen_cli_support::Bindgen::new()
            .input_path(source)
            .out_name("portfolio")
            .typescript(false)
            .remove_name_section(true)
            .no_modules(true)?
            .generate(out.path())?;
        let glue = fs::read_to_string(out.path().join("portfolio.js"))?;
        let wasm = fs::read(out.path().join("portfolio_bg.wasm"))?;
        Ok(Self { glue, wasm })
    }
    fn write(&self, dir: &Path, portable: bool) -> Result<String> {
        let mut js = self.glue.clone();
        // file:// cannot fetch a sibling .wasm file. Pass those same compiled bytes
        // synchronously to wasm-bindgen, retaining ordinary streaming on a web host.
        if portable {
            js.push_str("\nwasm_bindgen.initSync({module:Uint8Array.from(atob('");
            STANDARD.encode_string(&self.wasm, &mut js);
            js.push_str("'),c=>c.charCodeAt(0))});\n");
        } else {
            let wasm_url = asset(dir, "portfolio.wasm", &self.wasm)?;
            js.push_str(&format!(
                "\nwasm_bindgen({{module_or_path:'{wasm_url}'}});\n"
            ));
        }
        asset(dir, "portfolio.js", js)
    }
}

fn copy_media(site: &Site, dir: &Path) -> Result<()> {
    for name in ["media", "fonts"] {
        for entry in WalkDir::new(site.site.join(name)) {
            let e = entry?;
            if !e.file_type().is_file() {
                continue;
            }
            let ext = e.path().extension().and_then(|v| v.to_str());
            if !matches!(
                ext,
                Some("woff2" | "txt" | "png" | "webp" | "mp4" | "svg" | "pdf" | "ico" | "jpg")
            ) {
                continue;
            }
            let to = dir.join(e.path().strip_prefix(&site.site)?);
            fs::create_dir_all(to.parent().unwrap())?;
            fs::copy(e.path(), to)?;
        }
    }
    write(
        dir.join(".well-known/discord"),
        fs::read(site.site.join("data/discord"))?,
    )
}
fn export(site: &Site, app: &Portfolio, bindings: &Bindings, portable: bool) -> Result<()> {
    let out = site.site.join(if portable { "preview" } else { "dist" });
    let year = Utc::now().year();
    replace_dir(&out, |dir| {
        copy_media(site, dir)?;
        write(
            dir.join("profile.svg"),
            Profile { app, site }.home(if portable {
                Target::Portable
            } else {
                Target::Hosted
            })?,
        )?;
        let icon = if portable {
            site.resource("media/brand/personal.svg")?
        } else {
            "/media/brand/personal.svg".to_owned()
        };
        let assets = Assets {
            css: asset(dir, "site.css", stylesheet(site, portable)?)?,
            client: bindings.write(dir, portable)?,
            activity: asset(dir, "activity-data.js", app.activity.payload()?)?,
            icon,
            portable,
        };
        for r in app.catalog.routes().chain([Route::Missing]) {
            let mut path = dir.join(app.catalog.path(r).trim_start_matches('/'));
            if r != Route::Missing {
                path.push("index.html")
            }
            write(path, assets.render(app, r, year))?;
        }
        write(dir.join("feed.xml"), web::feed(&app.catalog))?;
        write(dir.join("sitemap.xml"), web::sitemap(&app.catalog))?;
        write(
            dir.join("robots.txt"),
            format!("User-agent: *\nAllow: /\nSitemap: {DOMAIN}/sitemap.xml\n"),
        )?;
        Ok(())
    })?;
    println!(
        "Built {} pages in {}",
        app.catalog.routes().count(),
        out.display()
    );
    Ok(())
}
pub fn generate(site: &Site, portable: bool, both: bool) -> Result<()> {
    let app = site.app()?;
    let bindings = Bindings::compile(site)?;
    if both || !portable {
        export(site, &app, &bindings, false)?
    }
    if both || portable {
        export(site, &app, &bindings, true)?;
        profile::export(site, &app)?
    }
    Ok(())
}

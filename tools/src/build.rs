use super::files::{Site, replace_dir, write};
use crate::profile::{self, Profile, Target};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use nativeview_web_delivery::manifest::AssetManifest;
use nativeview_web_pack::{
    PackOptions,
    bindgen::{BindgenOptions, Bindings, bindgen_web},
    js_bundle::{JsBundleOptions, bundle_esm_entry},
    pack_web_bundle,
    wasm_opt::{WasmOptOptions, optimize_wasm},
};
use portfolio::{
    DOMAIN,
    screen::{Portfolio, Route},
    web::{self, Assets},
};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
use walkdir::WalkDir;

fn stylesheet(site: &Site, portable: bool) -> Result<String> {
    let mut css = web::minify_css(web::CHROME_CSS);
    let fonts: &[&str] = if portable {
        &["geist", "mono"]
    } else {
        &["geist"]
    };
    for font in fonts {
        let file = format!("fonts/{font}.woff2");
        css = css.replace(&format!("/{file}"), &site.resource(&file)?);
    }
    Ok(css)
}
fn asset(dir: &Path, name: &str, bytes: impl AsRef<[u8]>) -> Result<String> {
    let bytes = bytes.as_ref();
    let hash = format!("{:x}", Sha256::digest(bytes));
    write(dir.join(name), bytes)?;
    Ok(format!("/{name}?v={}", &hash[..12]))
}
/// The browser build's generated glue (`bindgen_web`), kept in a temporary directory.
struct BrowserBuild {
    glue_dir: tempfile::TempDir,
    bindings: Bindings,
}
impl BrowserBuild {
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
        // Emit relocation tables so `nativeview-web-pack`'s pure-Rust `wasm-split` can partition
        // indirect function table (`elem[0]`) slots cleanly across lazy split chunks.
        flags.push("-C".to_owned());
        flags.push("link-arg=--emit-relocs".to_owned());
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
        let glue_dir = tempfile::tempdir()?;
        let bindings = bindgen_web(&source, glue_dir.path(), &BindgenOptions::default())
            .map_err(anyhow::Error::msg)?;
        Ok(Self { glue_dir, bindings })
    }

    fn write_hosted(&self, dir: &Path) -> Result<(String, Option<String>, AssetManifest)> {
        let opts = PackOptions::release(dir.to_path_buf());
        let packed = pack_web_bundle(&self.bindings.bundle_input(), &opts)
            .map_err(|e| anyhow::anyhow!("nativeview-web-pack failed: {e}"))?;
        let client = format!("/{}", packed.manifest.entry.path);
        let wasm = packed
            .manifest
            .wasm
            .as_ref()
            .map(|w| format!("/{}", w.path));
        Ok((client, wasm, packed.manifest))
    }

    fn write_portable(&self, dir: &Path) -> Result<String> {
        let Bindings {
            entry_js,
            wasm: bg_wasm,
        } = &self.bindings;
        let opt_wasm = self.glue_dir.path().join("portfolio_portable.opt.wasm");
        let wasm_bytes = match optimize_wasm(bg_wasm, &opt_wasm, &WasmOptOptions::default()) {
            Ok(_) if opt_wasm.is_file() => fs::read(&opt_wasm)?,
            _ => fs::read(bg_wasm)?,
        };
        let bundled = bundle_esm_entry(
            entry_js,
            &JsBundleOptions {
                minify: false,
                wasm_rewrite: None,
                wasm_split_chunks: Default::default(),
            },
        )
        .map_err(|e| anyhow::anyhow!("portable JS bundle failed: {e}"))?;
        let mut js = bundled.code;
        js.push_str("\ninitSync({module:Uint8Array.from(atob('");
        STANDARD.encode_string(&wasm_bytes, &mut js);
        js.push_str("'),c=>c.charCodeAt(0))});\nnv_start();\n");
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
    )?;
    write(
        dir.join(".well-known/apple-app-site-association"),
        web::apple_app_site_association(),
    )
}
fn export(site: &Site, app: &Portfolio, browser: &BrowserBuild, portable: bool) -> Result<()> {
    let out = site.site.join(if portable { "preview" } else { "dist" });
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
        let (client, wasm, manifest) = if portable {
            (browser.write_portable(dir)?, None, None)
        } else {
            let (client, wasm, manifest) = browser.write_hosted(dir)?;
            (client, wasm, Some(manifest))
        };
        let assets = Assets {
            css: stylesheet(site, portable)?,
            client,
            wasm,
            manifest,
            icon,
            portable,
        };
        for r in app.catalog.routes().chain([Route::Missing]) {
            let mut path = dir.join(app.catalog.path(r).trim_start_matches('/'));
            if r != Route::Missing {
                path.push("index.html")
            }
            write(path, assets.render(app, r))?;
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
    let browser = BrowserBuild::compile(site)?;
    if both || !portable {
        export(site, &app, &browser, false)?
    }
    if both || portable {
        export(site, &app, &browser, true)?;
        profile::export(site, &app)?
    }
    Ok(())
}

use super::files::{Site, replace_dir, write};
use crate::profile::{self, Profile, Target};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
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
struct Bindings {
    glue: String,
    portable_wasm: Vec<u8>,
    primary_wasm: Vec<u8>,
    chunks: Vec<(String, Vec<u8>)>,
    snippets: Vec<(String, Vec<u8>)>,
}
fn wasm_opt(input: &Path, output: &Path) {
    let status = Command::new(std::env::var_os("WASM_OPT").unwrap_or_else(|| "wasm-opt".into()))
        .args([
            "-Oz",
            "--strip-debug",
            "--enable-bulk-memory",
            "--enable-nontrapping-float-to-int",
            "--enable-sign-ext",
            "--enable-mutable-globals",
        ])
        .arg(input)
        .arg("-o")
        .arg(output)
        .status();
    if status.is_ok_and(|s| s.success()) && output.is_file() {
        let _ = fs::rename(output, input);
    } else {
        let _ = fs::remove_file(output);
    }
}
type SplitRouteChunks = (Vec<u8>, Vec<(String, Vec<u8>)>);

fn split_route_chunks(bg_wasm: &Path, dir: &Path) -> Option<SplitRouteChunks> {
    let objdump = Command::new("wasm-objdump")
        .args(["-j", "name", "-x"])
        .arg(bg_wasm)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let stdout = String::from_utf8_lossy(&objdump.stdout);
    let mut reader = Vec::new();
    let mut stats = Vec::new();
    let mut projects = Vec::new();
    for line in stdout.lines() {
        if !line.contains("func[") {
            continue;
        }
        let Some((_, rest)) = line.split_once('<') else {
            continue;
        };
        let Some((name, _)) = rest.rsplit_once('>') else {
            continue;
        };
        // Never split `core`/`alloc`/`std` or framework generic monomorphizations:
        // LLVM ICF folds identical instantiations (e.g. `Match<String, _>`, `Vec<T>`,
        // `drop_in_place<T>`) across unrelated chunks and `primary`.
        let bare = name.trim_start_matches('<');
        let own_crate = bare.starts_with("portfolio[")
            || bare.starts_with("nativeview_markdown[")
            || bare.starts_with("nativeview_mdx[")
            || bare.starts_with("limn[");
        if !own_crate {
            continue;
        }
        if [
            "nativeview_markdown[",
            "nativeview_mdx[",
            "limn[",
            "::native::reader::",
            "::native::experiments::",
            "::native::Ui>::article",
            "::native::Ui>::blocks",
            "::native::Ui>::story",
            "::native::Ui>::post",
        ]
        .iter()
        .any(|k| name.contains(k))
        {
            reader.push(name.to_owned());
        } else if [
            "::native::stats::",
            "::native::Ui>::dashboard",
            "::native::Ui>::trend",
            "::native::Ui>::project_stats",
            "::native::Ui>::history",
            "::native::Ui>::calendar",
            "::native::Ui>::bars",
            "::native::Ui>::scrub",
            "::native::Ui>::shares",
        ]
        .iter()
        .any(|k| name.contains(k))
        {
            stats.push(name.to_owned());
        } else if [
            "::native::projects::",
            "::native::Ui>::archive",
            "::native::Ui>::project_row",
            "::screen::search::Search>::matches",
            "::screen::search::Search>::terms",
            "::screen::search::Search>::compare",
        ]
        .iter()
        .any(|k| name.contains(k))
        {
            projects.push(name.to_owned());
        }
    }
    let mut sections = Vec::new();
    for (label, list) in [
        ("reader", &reader),
        ("stats", &stats),
        ("projects", &projects),
    ] {
        if !list.is_empty() {
            sections.push(format!("{label}\n{}", list.join("\n")));
        }
    }
    if sections.is_empty() {
        return None;
    }
    let manifest = dir.join("split-manifest.txt");
    fs::write(&manifest, format!("{}\n", sections.join("\n\n"))).ok()?;
    let primary = dir.join("primary.wasm");
    let prefix = dir.join("chunk-");
    let status =
        Command::new(std::env::var_os("WASM_SPLIT").unwrap_or_else(|| "wasm-split".into()))
            .args(["--multi-split", "--manifest"])
            .arg(&manifest)
            .arg("-o")
            .arg(&primary)
            .arg("--out-prefix")
            .arg(&prefix)
            .args([
                "--enable-bulk-memory",
                "--enable-nontrapping-float-to-int",
                "--enable-sign-ext",
                "--enable-mutable-globals",
            ])
            .arg(bg_wasm)
            .status()
            .ok()?;
    if !status.success() || !primary.is_file() {
        return None;
    }
    wasm_opt(&primary, &dir.join("primary.opt.wasm"));
    let primary_bytes = fs::read(&primary).ok()?;
    let mut chunks = Vec::new();
    for name in ["projects", "stats", "reader"] {
        let p = dir.join(format!("chunk-{name}.wasm"));
        if p.is_file() {
            wasm_opt(&p, &dir.join(format!("chunk-{name}.opt.wasm")));
            chunks.push((name.to_owned(), fs::read(&p).ok()?));
        }
    }
    Some((primary_bytes, chunks))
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
            .remove_name_section(false)
            .web(true)?
            .generate(out.path())?;
        let glue = fs::read_to_string(out.path().join("portfolio.js"))?;
        let wasm_path = out.path().join("portfolio_bg.wasm");
        // Split route chunks BEFORE stripping the `name` section, then optimize both split and portable outputs.
        let split = split_route_chunks(&wasm_path, out.path());
        wasm_opt(&wasm_path, &out.path().join("portfolio_bg.opt.wasm"));
        let portable_wasm = fs::read(&wasm_path)?;
        let (primary_wasm, chunks) = split.unwrap_or_else(|| (portable_wasm.clone(), Vec::new()));
        let mut snippets = Vec::new();
        let snippets_dir = out.path().join("snippets");
        if snippets_dir.exists() {
            for entry in WalkDir::new(&snippets_dir) {
                let e = entry?;
                if e.file_type().is_file() {
                    let rel = e
                        .path()
                        .strip_prefix(out.path())?
                        .to_string_lossy()
                        .replace('\\', "/");
                    snippets.push((rel, fs::read(e.path())?));
                }
            }
        }
        Ok(Self {
            glue,
            portable_wasm,
            primary_wasm,
            chunks,
            snippets,
        })
    }
    fn write(&self, dir: &Path, portable: bool) -> Result<(String, Option<String>)> {
        for (rel, bytes) in &self.snippets {
            write(dir.join(rel), bytes)?;
        }
        let mut js = self.glue.clone();
        let wasm_url = if portable || self.chunks.is_empty() {
            if portable {
                js.push_str("\nglobalThis.__nvLoadChunk=()=>Promise.resolve();\ninitSync({module:Uint8Array.from(atob('");
                STANDARD.encode_string(&self.portable_wasm, &mut js);
                js.push_str("'),c=>c.charCodeAt(0))});\nnv_start();\n");
                None
            } else {
                let wasm_url = asset(dir, "portfolio.wasm", &self.primary_wasm)?;
                js.push_str(&format!(
                    "\nglobalThis.__nvLoadChunk=()=>Promise.resolve();\n__wbg_init({{module_or_path:'{wasm_url}'}}).then(()=>nv_start());\n"
                ));
                Some(wasm_url)
            }
        } else {
            let mut chunk_entries = Vec::new();
            let mut ph_lines = String::from(
                "const __nvPh=new Proxy({},{get:(_,n)=>()=>{throw new Error('unloaded wasm chunk: '+String(n));}});",
            );
            for (name, bytes) in &self.chunks {
                let url = asset(dir, &format!("chunk-{name}.wasm"), bytes)?;
                chunk_entries.push(format!("{name}:'{url}'"));
                ph_lines.push_str(&format!("imports['placeholder.{name}']=__nvPh;"));
            }
            let hook = "const imports = __wbg_get_imports();";
            ensure!(
                js.contains(hook),
                "wasm-bindgen glue missing expected __wbg_get_imports() call"
            );
            js = js.replace(hook, &format!("{hook}\n    {ph_lines}"));
            let wasm_url = asset(dir, "portfolio.wasm", &self.primary_wasm)?;
            js.push_str(&format!(
                "\nconst __nvChunks={{{}}};\n\
const __nvLoaded=Object.create(null);\n\
globalThis.__nvLoadChunk=(n)=>{{if(!n||!__nvChunks[n])return Promise.resolve();\
return(__nvLoaded[n]??=WebAssembly.instantiateStreaming(fetch(__nvChunks[n]),{{primary:wasm}})\
.catch(()=>fetch(__nvChunks[n]).then(r=>r.arrayBuffer()).then(b=>WebAssembly.instantiate(b,{{primary:wasm}}))));}};\n\
const __nvRouteChunk=(p)=>(p==='/projects'||p==='/projects/')?'projects':p.startsWith('/about/stats')?'stats':(p==='/'||p==='/writing'||p==='/writing/'?'':'reader');\n\
(async()=>{{const c=__nvRouteChunk(location.pathname);await __wbg_init({{module_or_path:'{wasm_url}'}});if(c)await globalThis.__nvLoadChunk(c);nv_start();}})();\n",
                chunk_entries.join(",")
            ));
            Some(wasm_url)
        };
        Ok((asset(dir, "portfolio.js", js)?, wasm_url))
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
fn export(site: &Site, app: &Portfolio, bindings: &Bindings, portable: bool) -> Result<()> {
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
        let (client, wasm) = bindings.write(dir, portable)?;
        let assets = Assets {
            css: stylesheet(site, portable)?,
            client,
            wasm,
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

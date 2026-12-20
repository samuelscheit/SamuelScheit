//! Only the reviewed article index controls what gets embedded in the native library.
use std::{
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

fn main() {
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut articles = String::new();
    for collection in ["stories", "posts"] {
        let index = format!("data/{collection}.json");
        println!("cargo:rerun-if-changed={index}");
        let records: Vec<serde_json::Value> =
            serde_json::from_slice(&fs::read(index).unwrap()).unwrap();
        for row in records {
            let slug = row["slug"].as_str().unwrap();
            assert!(
                slug.bytes()
                    .all(|b| b.is_ascii_lowercase() || b == b'-' || b.is_ascii_digit())
            );
            let source = format!("content/{collection}/{slug}.md");
            println!("cargo:rerun-if-changed={source}");
            writeln!(
                articles,
                "{slug:?} => include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{source}\")),"
            )
            .unwrap();
        }
    }
    fs::write(
        dir.join("articles.rs"),
        format!("match slug {{ {articles} _=>panic!(\"unknown article {{slug}}\") }}"),
    )
    .unwrap();

    let mut brands = String::new();
    let mut images = String::new();
    for folder in [
        "brand",
        "art",
        "photo",
        "social",
        "election",
        "skia",
        "factoring",
    ] {
        println!("cargo:rerun-if-changed=media/{folder}");
        let mut files: Vec<_> = fs::read_dir(format!("media/{folder}"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        files.sort();
        for file in files {
            let Some("webp" | "svg" | "png" | "jpg" | "ico") =
                file.extension().and_then(|v| v.to_str())
            else {
                continue;
            };
            let path = file.to_str().unwrap();
            if folder == "brand" {
                let key = Path::new(&file).file_stem().unwrap().to_str().unwrap();
                writeln!(brands, "{key:?} => \"/{path}\",").unwrap();
            }
            if path.ends_with(".svg") {
                writeln!(
                    images,
                    r#"#[cfg(feature = "embedded-media")] "/{path}" => Asset::Vector(nativeview_svg_macros::svg_picture!("{path}")),"#
                )
                .unwrap();
                writeln!(
                    images,
                    r#"#[cfg(not(feature = "embedded-media"))] "/{path}" => Asset::Remote("/{path}"),"#
                )
                .unwrap();
            } else {
                writeln!(
                    images,
                    r#"#[cfg(feature = "embedded-media")] "/{path}" => Asset::Raster(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/{path}"))),"#
                )
                .unwrap();
                writeln!(
                    images,
                    r#"#[cfg(not(feature = "embedded-media"))] "/{path}" => Asset::Remote("/{path}"),"#
                )
                .unwrap();
            }
        }
    }
    fs::write(
        dir.join("brands.rs"),
        format!("match id {{ {brands} _=>panic!(\"unknown brand {{id}}\") }}"),
    )
    .unwrap();
    fs::write(
        dir.join("images.rs"),
        format!("match path {{ {images} _=>return None }}"),
    )
    .unwrap();
}

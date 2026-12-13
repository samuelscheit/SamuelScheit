//! One set of routes, content, interactive state and metrics for every NativeView host.
pub mod activity;
#[cfg(feature = "rich")]
pub mod article;
#[cfg(all(feature = "browser", target_arch = "wasm32"))]
mod browser;
pub mod catalog;
pub mod demos;
#[cfg(feature = "native")]
pub mod native;
#[cfg(all(feature = "native", not(test)))]
nativeview_engine::export_nv_app!(native::App);
pub mod screen;
#[cfg(feature = "web")]
pub mod web;

pub const DOMAIN: &str = "https://samuelscheit.com";
pub const MAIL: &str = "contact@samuelscheit.com";
pub const SUBTITLE: &str = "Software engineer and founder based in Munich.";
pub const AUTHOR: &str = "Samuel Scheit";
pub const HANDLE: &str = "samuelscheit";
pub const SOCIAL: [(&str, &str, &str); 3] = [
    ("github", "GitHub", "https://github.com/samuelscheit"),
    (
        "linkedin",
        "LinkedIn",
        "https://www.linkedin.com/in/samuel-scheit-343436247/",
    ),
    ("x", "X", "https://x.com/SamuelScheit"),
];
pub fn brand(id: &str) -> &'static str {
    include!(concat!(env!("OUT_DIR"), "/brands.rs"))
}
pub fn source(slug: &str) -> &'static str {
    include!(concat!(env!("OUT_DIR"), "/articles.rs"))
}
pub mod visual;

#[cfg(any(feature = "web", feature = "browser"))]
mod links;

use regex::Regex;
use std::sync::LazyLock;
pub fn localized_links(html: &str, prefix: &str) -> String {
    static LOCAL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\b(href|src|poster)="/([^"]*)""#).unwrap());
    LOCAL
        .replace_all(html, |caps: &regex::Captures<'_>| {
            let attr = &caps[1];
            let raw = &caps[2];
            if raw.starts_with('/') {
                return caps[0].to_owned();
            }
            let (file, suffix) = raw.split_at(raw.find(['?', '#']).unwrap_or(raw.len()));
            let index = if file.is_empty() || file.ends_with('/') {
                "index.html"
            } else {
                ""
            };
            format!("{attr}=\"{prefix}{file}{index}{suffix}\"")
        })
        .into_owned()
}

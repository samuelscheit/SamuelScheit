//! GitHub treats embedded SVGs as images. The README uses one link per fragment,
//! while the standalone homepage exposes every destination as a native SVG link.
mod charts;
mod cover;
mod page;
mod svg;
use crate::files::{Site, atomic, replace_dir, write};
use anyhow::Result;
use charts::{ACTIVITY_TITLE, GRAPHS, Graph};
use cover::{WIDTH, tile_css};
use page::SUMMARY_H;
pub use page::Target;
use portfolio::{
    AUTHOR, DOMAIN, MAIL, SOCIAL,
    activity::*,
    screen::{CONTACT, Portfolio, SIGN_OFF, STATS},
};
use std::collections::BTreeMap;
pub use svg::Profile;
use svg::{Image, Theme, esc};

fn themed(base: &str, id: &str, label: &str) -> String {
    let src = format!("{base}{id}");
    let dark = "(prefers-color-scheme: dark)";
    format!(
        r#"<picture><source media="(max-width: 600px) and {dark}" srcset="{src}-mobile-dark.svg"><source media="(max-width: 600px)" srcset="{src}-mobile.svg"><source media="{dark}" srcset="{src}-dark.svg"><img src="{src}.svg" alt="{}" width="100%"></picture>"#,
        esc(label)
    )
}
fn anchor(href: &str, html: &str) -> String {
    format!(r#"<a href="{}">{html}</a>"#, esc(href))
}
impl Profile<'_> {
    fn intro_alt(&self) -> String {
        format!("{AUTHOR} · {}", portfolio::SUBTITLE)
    }
    fn activity_alt(&self) -> String {
        self.app
            .activity
            .figures()
            .iter()
            .map(|(k, n)| format!("{n} {}", k.to_lowercase()))
            .collect::<Vec<_>>()
            .join(", ")
            + ". Open the full activity report."
    }
    fn readme(&self) -> String {
        let t = Target::Github;
        let home = t.path("/");
        let about = t.path("/about/");
        let contact = format!("mailto:{MAIL}");
        let links = [
            ("Website", home.as_str()),
            ("About", about.as_str()),
            ("LinkedIn", SOCIAL[1].2),
            ("X", SOCIAL[2].2),
            ("Email", &contact),
        ];
        let links = links
            .into_iter()
            .map(|(title, url)| anchor(url, title))
            .collect::<Vec<_>>()
            .join(" &nbsp; · &nbsp; ");
        let mut content = vec![
            format!(
                "<p>{}</p>",
                anchor(&home, &themed("./profile/", "intro", &self.intro_alt()))
            ),
            format!("<p>{links}</p>"),
            "<h3>Selected projects</h3>".into(),
        ];
        let mut rows = vec![];
        for large in [true, false] {
            let images = self
                .tiles()
                .filter(|v| v.large == large)
                .map(|v| {
                    let summary = esc(&format!("{} · {}", v.p.name, v.p.story().summary));
                    let img = format!(
                        r#"<img src="./profile/{}.svg" alt="{summary}" width="{}%">"#,
                        v.id(),
                        if large { 49 } else { 32 }
                    );
                    anchor(&t.path(&v.p.route), &img)
                })
                .collect::<Vec<_>>()
                .join(" ");
            rows.push(format!(r#"<p align="center">{images}</p>"#))
        }
        let posts = self
            .writing(t)
            .iter()
            .map(|p| {
                format!(
                    "<li>{} &nbsp; {}</li>",
                    esc(&p.date),
                    anchor(&p.href, &esc(p.title))
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let report = "./profile/README.md";
        content.extend([
            rows.join("\n"),
            "<h3>Activity</h3>".into(),
            format!(
                "<p>{}</p>",
                anchor(
                    report,
                    &themed("./profile/", "summary", &self.activity_alt())
                )
            ),
            format!("<p>{}</p>", anchor(report, "All stats →")),
            "<h3>Writing</h3>".into(),
            format!("<ul>\n{posts}\n</ul>"),
            format!("<h3>{SIGN_OFF}</h3>"),
            format!("<p>{CONTACT} {}</p>", anchor(&contact, MAIL)),
        ]);
        content.join("\n\n") + "\n"
    }
    fn activity_readme(&self, graphs: &[Graph]) -> String {
        let a = &self.app.activity;
        let w = a.all();
        let figures = graphs
            .iter()
            .map(|g| {
                format!(
                    "<p>{}</p>",
                    anchor(&g.url, &themed("./", g.metric, &g.caption()))
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let partial = if graphs[0].series.points.last().unwrap().open {
            "The dashed segment covers the incomplete month. "
        } else {
            ""
        };
        let volume = tokens(&w.usage);
        let rows = PARTS
            .iter()
            .zip(w.usage)
            .map(|(key, n)| {
                format!(
                    r#"<tr><td>{key}</td><td align="right">{}</td></tr>"#,
                    digits(n)
                )
            })
            .collect::<String>();
        format!(
            r#"<p><a href="../README.md">← Samuel Scheit</a></p>

<h1>Activity</h1>

<p>Snapshot through {} · <a href="{DOMAIN}{STATS}">Interactive view on samuelscheit.com →</a></p>

{figures}

<p>Each chart accumulates the monthly counts reported by GitHub. Private contributions include multiple kinds of activity. {partial}Open either graph for an interactive view on Commit History.</p>

<h2>AI usage</h2>

<p>Since {}, local usage records show {} tokens across {} model calls. Cache reads account for {} of the total.</p>

<table><thead><tr><th>Usage</th><th align="right">Tokens</th></tr></thead><tbody>{rows}</tbody></table>

<h2>Tracked time</h2>

<p>{} recorded across {} days from {} to {}. These are estimates based on <a href="https://wakatime.com/@SamuelScheit">WakaTime</a> activity, including browsing and AI coding.</p>
"#,
            date(w.to),
            date(a.first_ai),
            digits(volume),
            digits(w.usage[4]),
            percent(w.usage[3], volume),
            hours(w.seconds, true),
            digits(w.time_days.into()),
            date(a.first_time),
            date(a.last_time)
        )
    }
    pub fn files(&self) -> Result<BTreeMap<String, String>> {
        let graphs = GRAPHS
            .map(|m| Graph::new(&self.app.activity.github, m))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        let mut files = BTreeMap::from([
            ("README.md".into(), self.readme()),
            ("profile/profile.svg".into(), self.home(Target::Github)?),
            ("profile/README.md".into(), self.activity_readme(&graphs)),
            ("profile/activity.svg".into(), self.report(&graphs)?),
        ]);
        for (theme, shade) in [(Theme::Light, ""), (Theme::Dark, "-dark")] {
            for small in [false, true] {
                let suffix = if small { "-mobile" } else { "" };
                let mut add = |id: &str, img: Image| -> Result<()> {
                    files.insert(
                        format!("profile/{id}{suffix}{shade}.svg"),
                        img.encode(self.site, theme)?,
                    );
                    Ok(())
                };
                add(
                    "intro",
                    Image::new(
                        if small { (512., 142.) } else { (WIDTH, 178.) },
                        AUTHOR,
                        self.intro_alt(),
                        self.intro(small, None)?,
                    ),
                )?;
                add(
                    "summary",
                    Image::new(
                        if small {
                            (480., 181.)
                        } else {
                            (WIDTH, SUMMARY_H)
                        },
                        ACTIVITY_TITLE,
                        self.activity_alt(),
                        self.facts(small),
                    ),
                )?;
                for g in &graphs {
                    add(
                        g.metric,
                        Image::new(
                            Graph::size(small),
                            g.title,
                            g.caption(),
                            g.body(theme, small),
                        ),
                    )?
                }
            }
        }
        for tile in self.tiles() {
            let image = Image::new(
                (tile.width, tile.height),
                &tile.p.name,
                &tile.p.story().summary,
                self.cover(&tile, "")?,
            )
            .css(tile_css(tile.large));
            files.insert(
                format!("profile/{}.svg", tile.id()),
                image.encode(self.site, Theme::Auto)?,
            );
        }
        Ok(files)
    }
}
pub fn export(site: &Site, app: &Portfolio) -> Result<()> {
    let mut files = Profile { app, site }.files()?;
    let readme = files.remove("README.md").expect("profile README");
    let assets_dir = site.repo.join("profile");
    replace_dir(&assets_dir, |dir| {
        for (name, content) in &files {
            let rel = name
                .strip_prefix("profile/")
                .expect("profile asset under profile/");
            write(dir.join(rel), content)?
        }
        Ok(())
    })?;
    atomic(&site.repo.join("README.md"), readme)?;
    println!(
        "Built {} GitHub profile files in {} and {}",
        files.len() + 1,
        site.repo.join("README.md").display(),
        assets_dir.display()
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_graph_on_home_and_live_links_on_github() {
        let site = Site::new();
        let app = site.app().unwrap();
        let images = Profile {
            app: &app,
            site: &site,
        };
        let files = images.files().unwrap();
        assert_eq!(files.len(), 25);
        assert!(files["README.md"].contains("profile/README.md"));
        assert!(files["README.md"].contains("https://samuelscheit.com/about/"));
        assert!(files["README.md"].contains("https://samuelscheit.com/projects/tenorm/"));
        assert!(files["README.md"].contains("https://samuelscheit.com/projects/pi-harness/"));
        assert!(!files["README.md"].contains("/#about"));
        assert!(!files["README.md"].contains("private.svg"));
        assert!(!files["profile/intro.svg"].contains(r#"id="frame""#));
        assert!(!files["profile/intro-mobile.svg"].contains(r#"id="frame""#));
        assert!(files["profile/README.md"].contains("../README.md"));
        assert!(files["profile/README.md"].contains("https://samuelscheit.com/about/stats/"));
        assert!(files["profile/activity.svg"].contains("stroke-dasharray"));
        assert!(files["profile/activity.svg"].contains("./profile.svg"));
        assert!(files["profile/profile.svg"].contains(r#"href="activity.svg""#));
        for target in [Target::Github, Target::Hosted, Target::Portable] {
            let home = images.home(target).unwrap();
            assert_eq!(home.matches("<a href=").count(), 28);
            assert!(!home.contains("stroke-dasharray"));
            assert!(home.contains("Tracked time"));
            assert!(!home.contains("foreignObject") && !home.contains("<script"));
        }
    }
}

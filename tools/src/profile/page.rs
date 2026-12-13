use super::{
    cover::{COVER_CSS, WIDTH},
    svg::*,
};
use anyhow::Result;
use portfolio::{
    AUTHOR, DOMAIN, MAIL, SOCIAL, brand,
    screen::{CONTACT, SIGN_OFF, STATS},
};

pub const SUMMARY_H: f64 = 117.;
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Target {
    Github,
    Hosted,
    Portable,
}
impl Target {
    pub fn path(self, path: &str) -> String {
        match self {
            Self::Portable => format!("{}index.html", path.trim_start_matches('/')),
            Self::Hosted => path.to_owned(),
            Self::Github => match path {
                "/" => format!("{DOMAIN}/"),
                "/about/" => format!("{DOMAIN}/#about"),
                "/projects/" => format!("{DOMAIN}/#projects"),
                "/writing/" => format!("{DOMAIN}/#blog"),
                STATS => "profile/activity.svg".to_owned(),
                _ => format!("{DOMAIN}{}", path.trim_end_matches('/')),
            },
        }
    }
    fn project(self, p: &portfolio::catalog::Project) -> String {
        if self == Self::Github {
            p.story().links[0].1.clone()
        } else {
            self.path(&p.route)
        }
    }
}
pub struct Link<'a> {
    pub title: &'a str,
    pub date: String,
    pub href: String,
}
impl Profile<'_> {
    pub fn writing(&self, target: Target) -> Vec<Link<'_>> {
        let catalog = &self.app.catalog;
        if target == Target::Github {
            // The profile can be used before the newly edited articles are published.
            let mut list = catalog
                .posts
                .iter()
                .filter(|p| {
                    matches!(
                        p.slug.as_str(),
                        "bundestagswahl" | "react-native-skia-list" | "react-native-rust"
                    )
                })
                .map(|p| Link {
                    title: &p.title,
                    date: p.short_date.clone(),
                    href: target.path(&p.path),
                })
                .collect::<Vec<_>>();
            let paper = catalog.story("birthday-problem");
            list.push(Link {
                title: &paper.name,
                date: "Jul 2023".to_owned(),
                href: target.project(paper),
            });
            list
        } else {
            catalog
                .articles()
                .into_iter()
                .take(4)
                .map(|p| Link {
                    title: p.title,
                    date: p.date,
                    href: target.path(p.href),
                })
                .collect()
        }
    }
    fn top(&self, t: Target) -> Result<String> {
        let mut out = link(
            &t.path("/"),
            "Home",
            52.,
            57.,
            self.picture("/media/brand/personal.svg", 0, 10, 39, "")?,
            5,
        );
        for (label, x, url) in [
            ("Projects", 79, "/projects/"),
            ("Writing", 187, "/writing/"),
            ("Activity", 283, STATS),
            ("About", 379, "/about/"),
        ] {
            out += &group(
                x,
                7,
                link(
                    &t.path(url),
                    label,
                    93.,
                    43.,
                    text(4, 28, label, 17, 510, "ink linked", -0.024),
                    5,
                ),
            );
        }
        let call = r#"<rect class="ink" x="0" y="0" width="168" height="47" rx="24"/>"#.to_string()
            + &text(22, 30, "Get in touch", 17, 540, "paper", -0.024)
            + &glyph("external", 131, 14, 19, "paper");
        out += &group(
            792,
            5,
            link(
                &format!("mailto:{MAIL}"),
                "Email Samuel",
                168.,
                47.,
                call,
                23,
            ),
        );
        Ok(out)
    }
    pub fn intro(&self, compact: bool, linked: Option<Target>) -> Result<String> {
        let (y, size, dot) = if compact { (71, 48, 12) } else { (89, 72, 17) };
        let title = format!(
            r#"<text class="ink linked" x="0" y="{y}" font-size="{size}" font-weight="600" letter-spacing="-.061em">{}<tspan class="blue" dx="3" font-size="{dot}" letter-spacing="0">●</tspan></text>"#,
            esc(AUTHOR)
        );
        if compact {
            return Ok(title
                + &text(2, 106, portfolio::SUBTITLE, 16, 450, "mid", -0.024)
                + &text(2, 145, "samuelscheit.com", 17, 560, "blue", -0.024)
                + &glyph("external", 149, 130, 19, "blue")
                + &self.portrait(370, 30, 108)?);
        }
        let heading = title + &text(3, 134, portfolio::SUBTITLE, 22, 450, "mid", -0.024);
        let mut out = link(
            &linked.map(|t| t.path("/")).unwrap_or_default(),
            "Samuel Scheit’s website",
            660.,
            151.,
            heading,
            5,
        );
        out += &text(3, 183, "Currently building", 17.5, 450, "muted", -0.024);
        for (p, (x, w, suffix)) in
            self.app
                .catalog
                .featured()
                .zip([(160, 109., ","), (270, 109., ""), (423, 125., ".")])
        {
            let content = self.picture(brand(p.icon.as_deref().unwrap()), 3, 6, 21, "")?
                + &text(
                    31,
                    23,
                    &format!("{}{suffix}", p.name),
                    17.5,
                    560,
                    "ink linked",
                    -0.024,
                );
            out += &group(
                x,
                160,
                link(
                    &linked.map(|t| t.project(p)).unwrap_or_default(),
                    &p.name,
                    w,
                    34.,
                    content,
                    5,
                ),
            );
        }
        out += &text(385, 183, "and", 17.5, 450, "muted", -0.024);
        out += &group(
            704,
            0,
            link(
                &linked.map(|t| t.path("/about/")).unwrap_or_default(),
                "About Samuel Scheit",
                206.,
                214.,
                self.portrait(25, 23, 172)?,
                5,
            ),
        );
        Ok(out)
    }
    pub fn facts(&self, compact: bool) -> String {
        let width = if compact { 480. } else { WIDTH };
        let mut content = rule(1, width);
        for (i, (key, val)) in self.app.activity.figures().iter().enumerate() {
            content += &if compact {
                group(
                    8 + i % 2 * 238,
                    8 + i / 2 * 83,
                    text(0, 27, key, 18, 465, "muted", -0.024)
                        + &text(0, 62, val, 29, 575, "ink", -0.045),
                )
            } else {
                group(
                    5 + i * 240,
                    12,
                    text(0, 29, key, 17, 490, "muted", -0.024)
                        + &text(0, 71, val, 33, 565, "ink linked", -0.05),
                )
            }
        }
        content + &rule(if compact { 180. } else { SUMMARY_H - 1. }, width)
    }
    pub fn home(&self, t: Target) -> Result<String> {
        let site = t != Target::Github;
        let mut y = 28.;
        let mut body = String::new();
        let mut place = |content: String, height: f64| {
            body += &group(40, y, content);
            y += height;
        };
        place(self.top(t)?, 89.);
        place(self.intro(false, Some(t))?, 257.);
        place(
            section("Selected projects", "All projects", &t.path("/projects/")),
            58.,
        );
        let mut grid = String::new();
        let mut height = 0.;
        for tile in self.tiles() {
            grid += &group(tile.x, tile.y, self.cover(&tile, &t.project(tile.p), site)?);
            height = tile.y + tile.height;
        }
        place(grid, height + 50.);
        place(section("Activity", "All stats", &t.path(STATS)), 56.);
        place(
            link(
                &t.path(STATS),
                "Open activity stats and GitHub history",
                WIDTH,
                SUMMARY_H,
                self.facts(false),
                5,
            ),
            SUMMARY_H + 48.,
        );
        place(
            section(
                if site { "Recent writing" } else { "Writing" },
                if site { "All writing" } else { "Blog" },
                &t.path("/writing/"),
            ),
            56.,
        );
        let posts = self.writing(t);
        let mut rows = String::new();
        for (i, p) in posts.iter().enumerate() {
            let row = rule(1, WIDTH)
                + &text(0, 43, p.title, 21, 545, "ink linked", -0.031)
                + &text(906, 42, &p.date, 16, 460, "muted/end", -0.01)
                + &glyph("arrow", 937, 25, 22, "mid linked");
            rows += &group(0, i * 68, link(&p.href, p.title, WIDTH, 68., row, 5));
        }
        rows += &rule(posts.len() * 68 + 1, WIDTH);
        place(rows, (posts.len() * 68 + 40) as f64);
        place(footer(), 186.);
        Image::new((WIDTH+80.,y),AUTHOR,"Software engineer and founder. Selected projects, activity, writing and contact links.",body).page().css(COVER_CSS).encode(self.site,Theme::Auto)
    }
}
fn section(name: &str, action: &str, url: &str) -> String {
    let jump = text(140, 29, action, 17, 540, "mid linked/end", -0.02)
        + &glyph("arrow", 146, 13, 19, "mid linked");
    text(0, 32, name, 29, 610, "ink", -0.05)
        + &group(WIDTH - 166., 0, link(url, action, 166., 43., jump, 5))
}
fn footer() -> String {
    let mut body = text(0, 47, SIGN_OFF, 36, 600, "ink", -0.053)
        + &text(1, 82, CONTACT, 19, 450, "mid", -0.024);
    let mail = text(1, 28, MAIL, 20, 550, "blue linked", -0.024)
        + &glyph("external", 261, 11, 21, "blue linked");
    body += &group(
        0,
        99,
        link(
            &format!("mailto:{MAIL}"),
            "Email Samuel",
            306.,
            43.,
            mail,
            5,
        ),
    );
    for ((id, title, url), (x, w)) in SOCIAL.iter().zip([(607, 108.), (732, 121.), (874, 85.)]) {
        let icon = glyph(id, 3, 11, 21, "mid linked")
            + &text(31, 28, title, 17, 510, "mid linked", -0.024);
        body += &group(x, 99, link(url, title, w, 43., icon, 5))
    }
    body
}

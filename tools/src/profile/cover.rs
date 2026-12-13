use super::svg::*;
use portfolio::catalog::Project;
pub const WIDTH: f64 = 960.;
pub const COVER_CSS: &str = ".cover-small{display:none}.illustration{transition:transform .2s ease-out}a:hover .illustration,a:focus .illustration{transform:translateY(-5px)}@media(prefers-reduced-motion:reduce){.illustration{transition:none}a:hover .illustration,a:focus .illustration{transform:none}}";
pub fn tile_css(large: bool) -> String {
    let (bp, d) = if large {
        (260, "-25px,22px")
    } else {
        (180, "-53px,-2px")
    };
    format!(
        "{COVER_CSS}@media(max-width:{bp}px){{.cover-copy{{display:none}}.cover-small{{display:inline}}.round-arrow{{display:none}}.illustration{{transform:translate({d})}}}}"
    )
}
pub struct Tile<'a> {
    pub p: &'a Project,
    pub large: bool,
    pub width: f64,
    pub height: f64,
    pub x: f64,
    pub y: f64,
}
impl<'a> Tile<'a> {
    pub fn new(i: usize, p: &'a Project) -> Self {
        let large = i < 2;
        let width = if large {
            (WIDTH - 15.) / 2.
        } else {
            (WIDTH - 30.) / 3.
        };
        let x = (width + 15.) * (if large { i } else { i - 2 }) as f64;
        Self {
            p,
            large,
            width,
            height: if large { 252. } else { 236. },
            x,
            y: if large { 0. } else { 267. },
        }
    }
    pub fn id(&self) -> &str {
        &self.p.story().slug
    }
}
fn lines(text: &str, max: [usize; 2]) -> Vec<String> {
    let mut list = vec![String::new()];
    for word in text.split_whitespace() {
        let limit = max[usize::from(list.len() > 1)];
        let last = list.last_mut().unwrap();
        if last.is_empty() {
            last.push_str(word)
        } else if last.chars().count() + 1 + word.chars().count() > limit {
            list.push(word.to_string())
        } else {
            last.push(' ');
            last.push_str(word)
        }
    }
    list
}
enum Pattern {
    Rings,
    Grid,
    Dots,
    Stripes,
}
fn texture(shape: Pattern, id: &str, ink: &str, w: f64, h: f64) -> String {
    if matches!(shape, Pattern::Rings) {
        return (1..=10).map(|i|format!(r##"<circle cx="238" cy="169" r="{}" stroke="#f59b27" fill="none" stroke-opacity=".35"/>"##,i*22)).collect();
    }
    let (size, angle, fill) = match shape {
        Pattern::Dots => (
            15,
            0,
            format!(r#"<circle cx="2" cy="2" r="1.1" fill="{ink}" opacity=".28"/>"#),
        ),
        _ => {
            let (size, angle, d) = if matches!(shape, Pattern::Grid) {
                (30, -28, "M0 0H30V30")
            } else {
                (9, -45, "M0 0V9")
            };
            (
                size,
                angle,
                format!(r#"<path d="{d}" fill="none" stroke="{ink}" stroke-opacity=".13"/>"#),
            )
        }
    };
    format!(
        r#"<pattern id="texture-{id}" patternUnits="userSpaceOnUse" width="{size}" height="{size}" patternTransform="rotate({angle})">{fill}</pattern><rect width="{w}" height="{h}" fill="url(#texture-{id})"/>"#
    )
}
impl Profile<'_> {
    pub fn tiles(&self) -> impl Iterator<Item = Tile<'_>> {
        self.app
            .catalog
            .featured()
            .enumerate()
            .map(|(i, p)| Tile::new(i, p))
    }
    pub fn cover(&self, t: &Tile<'_>, url: &str, site: bool) -> anyhow::Result<String> {
        let (id, large, name, w, h) = (t.id(), t.large, &t.p.name, t.width, t.height);
        let colors = portfolio::visual::cover_colors(id).map(|v| format!("#{v:06x}"));
        let [a, b, ink] = colors.each_ref().map(String::as_str);
        let ([x, y, side], limits, pattern) = match id {
            "tenorm" => ([210, 36, 307], [20, 18], Pattern::Stripes),
            "myrodex" => ([219, -26, 293], [17, 17], Pattern::Dots),
            "nativeview" => ([123, 66, 210], [20, 20], Pattern::Grid),
            "respond" => ([125, 69, 205], [22, 22], Pattern::Rings),
            "spacebar" => ([118, 78, 230], [25, 21], Pattern::Dots),
            _ => anyhow::bail!("missing cover design for {id}"),
        };
        let (pad, arrow) = if large { (24, 34) } else { (21, 30) };
        let bg = texture(pattern, id, ink, w, h);
        let art = self.picture(
            &format!("/media/art/{id}.webp"),
            x,
            y,
            side,
            &format!(r#"class="illustration" filter="url(#shadow-{id})""#),
        )?;
        let mut copy = text(
            pad,
            if large { 51 } else { 45 },
            name,
            if large { 31 } else { 26 },
            610,
            ink,
            -0.052,
        );
        for (i, line) in lines(&t.p.story().summary, limits).iter().enumerate() {
            copy += &text(
                pad,
                (if large { 81 } else { 72 }) + 21 * i,
                line,
                if large { 17. } else { 15.5 },
                460,
                ink,
                -0.019,
            );
        }
        copy += &text(
            pad,
            h - 25.,
            if site { "Read story" } else { "View project" },
            15,
            560,
            ink,
            -0.02,
        );
        copy += &glyph("arrow", pad + if site { 82 } else { 96 }, h - 39., 17, ink);
        let small = text(
            if large { 26 } else { 20 },
            if large { 62 } else { 49 },
            name,
            if large { 42 } else { 34 },
            620,
            ink,
            -0.05,
        );
        let half = arrow / 2;
        let ext = glyph("external", 6, 6, arrow - 12, ink);
        let (left, top) = (w - f64::from(arrow + pad) + 2., pad - 2);
        let content = format!(
            r##"<defs>
<linearGradient id="bg-{id}" x1="0" y1="0" x2="1" y2=".6"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>
<clipPath id="clip-{id}"><rect width="{w}" height="{h}" rx="21"/></clipPath>
<linearGradient id="fade-{id}" x1=".2" y1=".1" x2=".95" y2=".6"><stop stop-color="black"/><stop offset="1" stop-color="white"/></linearGradient>
<mask id="mask-{id}"><rect width="{w}" height="{h}" fill="url(#fade-{id})"/></mask>
<filter id="shadow-{id}" x="-.3" y="-.3" width="1.6" height="1.6"><feDropShadow dx="0" dy="13" stdDeviation="10" flood-color="#201744" flood-opacity=".22"/></filter>
</defs>
<g clip-path="url(#clip-{id})"><rect width="{w}" height="{h}" fill="url(#bg-{id})"/><g mask="url(#mask-{id})">{bg}</g>{art}
<g class="cover-copy">{copy}</g><g class="cover-small">{small}</g>
<g class="round-arrow" transform="translate({left} {top})"><circle r="{half}" cx="{half}" cy="{half}" fill="{ink}" opacity=".09"/>{ext}</g></g>
<rect x=".6" y=".6" width="{}" height="{}" rx="21" stroke="{ink}" stroke-opacity=".08" fill="none"/>"##,
            w - 1.2,
            h - 1.2
        );
        Ok(link(url, name, w, h, content, 21))
    }
}

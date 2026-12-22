use super::*;
use crate::{
    activity::{PARTS, digits, hours, short, tokens},
    article::{self, Article, Block, Heading, strip_tags},
    source,
};
use nativeview::{
    markdown::{MarkdownCallbacks, MarkdownView},
    modules::media_fit::ImageFit,
    tables::{
        layout_ext::{GridSingleTrack, GridTrack, GridTrackUnit},
        media::MediaQuery,
        paint::GradientStop,
        tables::{BoxShadow, DebugId, Display, PointerEvents, TextAlign, WhiteSpace},
    },
    view::{Show, table_fn},
};
use nativeview_clipboard::{ClipboardBackend, DirectClipboardClient};
use regex::Regex;
use std::sync::LazyLock;

const MONO: &str =
    "\"Geist Mono\", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";

fn dom_id(id: impl Into<String>) -> impl nativeview::view::Modifier + 'static {
    let id = id.into();
    table_fn(move |tx, node_id| {
        tx.edit::<DebugId>(node_id).id(&id);
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Plain,
    Keyword,
    Entity,
    String,
    Comment,
    Constant,
}

impl TokenKind {
    fn color(self) -> Color {
        match self {
            Self::Plain => rgb(0xe5e6f4),
            Self::Keyword => rgb(0xffa5c4),
            Self::Entity => rgb(0xb4bbff),
            Self::String => rgb(0xffdc89),
            Self::Comment => rgb(0xafb1be),
            Self::Constant => rgb(0x95c7ff),
        }
    }
}

fn is_keyword(word: &str, lang: &str) -> bool {
    match lang {
        "bash" | "sh" | "zsh" => matches!(
            word,
            "if" | "then"
                | "else"
                | "elif"
                | "fi"
                | "for"
                | "in"
                | "do"
                | "done"
                | "while"
                | "case"
                | "esac"
                | "function"
                | "export"
                | "local"
                | "return"
                | "set"
                | "unset"
        ),
        _ => matches!(
            word,
            "fn" | "let"
                | "mut"
                | "pub"
                | "use"
                | "mod"
                | "struct"
                | "enum"
                | "impl"
                | "trait"
                | "for"
                | "in"
                | "if"
                | "else"
                | "match"
                | "while"
                | "loop"
                | "return"
                | "async"
                | "await"
                | "const"
                | "static"
                | "type"
                | "where"
                | "as"
                | "ref"
                | "move"
                | "unsafe"
                | "extern"
                | "crate"
                | "dyn"
                | "import"
                | "export"
                | "from"
                | "function"
                | "class"
                | "interface"
                | "extends"
                | "implements"
                | "new"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "var"
                | "void"
                | "typeof"
                | "keyof"
                | "switch"
                | "case"
                | "break"
                | "continue"
                | "default"
                | "yield"
                | "of"
                | "int"
                | "float"
                | "double"
                | "char"
                | "bool"
                | "boolean"
                | "number"
                | "string"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "f32"
                | "f64"
                | "str"
                | "auto"
                | "typedef"
                | "sizeof"
                | "inline"
        ),
    }
}

fn is_constant(word: &str) -> bool {
    matches!(
        word,
        "true"
            | "false"
            | "null"
            | "undefined"
            | "nil"
            | "NULL"
            | "YES"
            | "NO"
            | "None"
            | "Some"
            | "Ok"
            | "Err"
            | "self"
            | "Self"
            | "this"
            | "super"
    )
}

fn tokenize_code(language: &str, source: &str) -> Vec<Vec<(TokenKind, String)>> {
    let lang = language.to_ascii_lowercase();
    let hash_comments = matches!(
        lang.as_str(),
        "bash" | "sh" | "zsh" | "python" | "py" | "toml" | "yaml" | "yml"
    );
    let rust_like = matches!(lang.as_str(), "rust" | "rs");
    let bytes = source.as_bytes();
    let mut lines: Vec<Vec<(TokenKind, String)>> = vec![Vec::new()];
    let mut i = 0;

    let push_tok = |lines: &mut Vec<Vec<(TokenKind, String)>>, kind: TokenKind, text: &str| {
        for (idx, part) in text.split('\n').enumerate() {
            if idx > 0 {
                lines.push(Vec::new());
            }
            if part.is_empty() {
                continue;
            }
            let line = lines.last_mut().unwrap();
            if let Some((last_kind, last_text)) = line.last_mut()
                && *last_kind == kind
            {
                last_text.push_str(part);
            } else {
                line.push((kind, part.to_owned()));
            }
        }
    };

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            lines.push(Vec::new());
            i += 1;
            continue;
        }
        // Line comments: // or # (for shell/python/etc.)
        if (b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/')
            || (hash_comments && b == b'#')
        {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            push_tok(&mut lines, TokenKind::Comment, &source[start..i]);
            continue;
        }
        // Block comments: /* ... */
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            push_tok(&mut lines, TokenKind::Comment, &source[start..i]);
            continue;
        }
        // Strings: "...", `...`, and '...' (avoiding Rust lifetimes like 'a)
        if b == b'"' || b == b'`' || (b == b'\'' && !rust_like) {
            let quote = b;
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                if bytes[i] == b'\n' && quote != b'`' {
                    break;
                }
                i += 1;
            }
            push_tok(&mut lines, TokenKind::String, &source[start..i]);
            continue;
        }
        // Rust char literal vs lifetime
        if b == b'\'' && rust_like {
            if i + 2 < bytes.len()
                && bytes[i + 1] == b'\\'
                && i + 3 < bytes.len()
                && bytes[i + 3] == b'\''
            {
                push_tok(&mut lines, TokenKind::String, &source[i..i + 4]);
                i += 4;
                continue;
            }
            if i + 2 < bytes.len() && bytes[i + 2] == b'\'' && bytes[i + 1] != b'\n' {
                push_tok(&mut lines, TokenKind::String, &source[i..i + 3]);
                i += 3;
                continue;
            }
            // Lifetime like 'a or 'static
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            push_tok(&mut lines, TokenKind::Keyword, &source[start..i]);
            continue;
        }
        // ObjC / decorator @keyword
        if b == b'@'
            && i + 1 < bytes.len()
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'"')
        {
            if bytes[i + 1] == b'"' {
                let start = i;
                i += 2;
                while i < bytes.len() {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == b'"' {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                push_tok(&mut lines, TokenKind::String, &source[start..i]);
                continue;
            }
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            push_tok(&mut lines, TokenKind::Keyword, &source[start..i]);
            continue;
        }
        // Numbers
        if b.is_ascii_digit() {
            let start = i;
            if b == b'0' && i + 1 < bytes.len() && matches!(bytes[i + 1], b'x' | b'X' | b'b' | b'B')
            {
                i += 2;
                while i < bytes.len() && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                    i += 1;
                }
            } else {
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
                {
                    i += 1;
                }
            }
            push_tok(&mut lines, TokenKind::Constant, &source[start..i]);
            continue;
        }
        // Identifiers
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &source[start..i];
            let next_byte = bytes.get(i).copied();
            let kind = if is_keyword(word, &lang) {
                TokenKind::Keyword
            } else if is_constant(word)
                || (word.len() > 1
                    && word
                        .bytes()
                        .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == b'_'))
            {
                TokenKind::Constant
            } else if next_byte == Some(b'(')
                || next_byte == Some(b'!')
                || word.as_bytes()[0].is_ascii_uppercase()
            {
                TokenKind::Entity
            } else {
                TokenKind::Plain
            };
            push_tok(&mut lines, kind, word);
            continue;
        }
        // Non-ASCII or punctuation: advance one UTF-8 char
        let ch = source[i..].chars().next().unwrap();
        let next = i + ch.len_utf8();
        push_tok(&mut lines, TokenKind::Plain, &source[i..next]);
        i = next;
    }
    lines
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn web_copy_and_reset(text: &str, copied: LocalSignal<bool>) {
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    let Some(win) = web_sys::window() else {
        return;
    };
    if let Ok(nav) = js_sys::Reflect::get(&win, &JsValue::from_str("navigator"))
        && let Ok(clip) = js_sys::Reflect::get(&nav, &JsValue::from_str("clipboard"))
        && let Ok(write_fn) = js_sys::Reflect::get(&clip, &JsValue::from_str("writeText"))
        && let Some(func) = write_fn.dyn_ref::<js_sys::Function>()
    {
        let _ = func.call1(&clip, &JsValue::from_str(text));
    }
    copied.set(true);
    let cb = Closure::once(move || {
        copied.set(false);
    });
    let _ = win
        .set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 1700);
    cb.forget();
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn mount_scroll_spy(ids: Vec<String>, active: SharedSignal<usize>) {
    use std::{cell::Cell, rc::Rc};
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    let Some(win) = web_sys::window() else {
        return;
    };
    let win_update = win.clone();
    let update = Rc::new(move || {
        let Some(doc) = win_update.document() else {
            return;
        };
        if ids.is_empty() {
            return;
        }
        let top = (win_update
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.)
            * 0.27)
            .max(98.);
        let mut current = 0usize;
        for (i, id) in ids.iter().enumerate() {
            if let Some(el) = doc.get_element_by_id(id)
                && let Ok(rect_fn) =
                    js_sys::Reflect::get(&el, &JsValue::from_str("getBoundingClientRect"))
                && let Some(func) = rect_fn.dyn_ref::<js_sys::Function>()
                && let Ok(rect) = func.call0(&el)
                && let Ok(rect_top) = js_sys::Reflect::get(&rect, &JsValue::from_str("top"))
                && let Some(y) = rect_top.as_f64()
                && y <= top
            {
                current = i;
            }
        }
        // Highlight the final section when scrolled to the bottom of the scroll container.
        if let Ok(Some(scroller)) =
            doc.query_selector(r#"[data-nv-test-id="page-scroll"], [data-testid="page-scroll"]"#)
            && scroller.scroll_height() > scroller.client_height()
            && scroller.scroll_top() + scroller.client_height() >= scroller.scroll_height() - 4
        {
            current = ids.len() - 1;
        }
        if active.get() != current {
            active.set(current);
        }
    });

    update();
    // Re-evaluate once after layout/hash-scroll settles on initial mount.
    {
        let update_init = update.clone();
        let init_cb = Closure::once(move || {
            update_init();
        });
        let _ = win.request_animation_frame(init_cb.as_ref().unchecked_ref());
        init_cb.forget();
    }
    let queued = Rc::new(Cell::new(false));
    let win_raf = win.clone();
    let make_handler = || {
        let queued = queued.clone();
        let update = update.clone();
        let win_raf = win_raf.clone();
        Closure::wrap(Box::new(move |_: web_sys::Event| {
            if queued.replace(true) {
                return;
            }
            let queued = queued.clone();
            let update = update.clone();
            let frame_cb = Closure::once(move || {
                queued.set(false);
                update();
            });
            let _ = win_raf.request_animation_frame(frame_cb.as_ref().unchecked_ref());
            frame_cb.forget();
        }) as Box<dyn FnMut(web_sys::Event)>)
    };

    let scroll_cb = make_handler();
    let resize_cb = make_handler();
    // Capture phase on window catches scroll events from inner scroll containers like [data-testid="page-scroll"].
    let _ = win.add_event_listener_with_callback_and_bool(
        "scroll",
        scroll_cb.as_ref().unchecked_ref(),
        true,
    );
    let _ = win.add_event_listener_with_callback("resize", resize_cb.as_ref().unchecked_ref());
    let win_cleanup = win;
    nativeview::reactive::on_cleanup(move || {
        let _ = win_cleanup.remove_event_listener_with_callback_and_bool(
            "scroll",
            scroll_cb.as_ref().unchecked_ref(),
            true,
        );
        let _ = win_cleanup
            .remove_event_listener_with_callback("resize", resize_cb.as_ref().unchecked_ref());
        drop(scroll_cb);
        drop(resize_cb);
    });
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn mount_escape_close(open: LocalSignal<bool>) {
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    let Some(win) = web_sys::window() else {
        return;
    };
    let cb = Closure::wrap(Box::new(move |e: web_sys::Event| {
        let key = js_sys::Reflect::get(&e, &JsValue::from_str("key"))
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default();
        if key == "Escape" {
            e.prevent_default();
            open.set(false);
        }
    }) as Box<dyn FnMut(web_sys::Event)>);
    let _ = win.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
    let win_cleanup = win;
    nativeview::reactive::on_cleanup(move || {
        let _ =
            win_cleanup.remove_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        drop(cb);
    });
}

fn grid_repeat(n: u16) -> Vec<GridTrack> {
    vec![GridTrack::Repeat(
        n,
        GridSingleTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
    )]
}

fn inset_ring(color: Color) -> BoxShadow {
    BoxShadow {
        offset_x: 0.,
        offset_y: 0.,
        blur_radius: 0.,
        spread_radius: 1.,
        color: color.into(),
        inset: true,
    }
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

impl Ui {
    pub fn prose(&self, source: &str) -> AnyView {
        let app = self.app.clone();
        let state = self.state;
        let callbacks = MarkdownCallbacks::new()
            .with_on_link(move |href| {
                let path = href.strip_prefix(crate::DOMAIN).unwrap_or(href);
                let route = app.catalog.route(path);
                if path.starts_with('/') && route != Route::Missing {
                    state.go(route)
                } else {
                    let target = if path.starts_with('/') {
                        format!("{}{path}", crate::DOMAIN)
                    } else {
                        href.to_owned()
                    };
                    nativeview::ui::open_external_url(&target);
                }
            })
            .with_on_copy_code(|code| {
                if let Some(client) =
                    nativeview::app::use_direct_host().client::<DirectClipboardClient>()
                {
                    let _ = client.write_text(code);
                }
            });
        any(MarkdownView::new(source.to_owned()).callbacks(Some(callbacks)))
    }

    fn crumb(&self, label: &str, path: &str) -> Node {
        let c = self.ink;
        let label_view = Text(label.to_owned()).style(
            style(15., 500, c.muted)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let back_icon = icon_inherit_with(
            "back",
            16.,
            col(0.)
                .flex_shrink(0.)
                .text_color(c.muted)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        self.go(
            label,
            path,
            row(7.)
                .min_height_px(40.)
                .group()
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.),
            (back_icon, label_view),
        )
    }

    fn story_h1(&self, title_text: &str) -> TextView {
        Text(title_text.to_owned())
            .style(
                style(54., 585, self.ink.ink)
                    .line_height_ratio(1.06)
                    .letter_spacing(-54. * 0.058)
                    .at_with(MediaQuery::compact(), |m| {
                        m.font_size(38.).letter_spacing(-38. * 0.058)
                    }),
            )
            .aria(AriaProps::new().role(AriaRole::Heading).level(1u8))
    }

    fn deck(&self, copy: &str) -> TextView {
        Text(copy.to_owned()).style(
            style(19., 425, self.ink.mid)
                .line_height_ratio(1.53)
                .letter_spacing(-19. * 0.02)
                .at_with(MediaQuery::compact(), |m| {
                    m.font_size(17.).letter_spacing(-17. * 0.02)
                }),
        )
    }

    fn read_link(&self, label: &str, href: &str) -> Node {
        let c = self.ink;
        let text_view = Text(label.to_owned()).style(
            style(15., 565, c.ink)
                .line_height_ratio(1.4)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let ext_icon = icon_inherit_with(
            "external",
            16.,
            col(0.)
                .flex_shrink(0.)
                .text_color(c.ink)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let underline = node(
            col(0.)
                .width_pct(100.)
                .height_px(1.)
                .bg(c.line)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.bg(c.blue)),
        );
        let inner =
            node(col(5.)).children((node(row(5.)).children((text_view, ext_icon)), underline));
        self.go(label, href, col(0.).padding_y(4.).group(), inner)
    }

    fn cover_poster(&self, id: &str) -> Node {
        let (ink, bg_style, pat_style, art_style) = match id {
            "nativeview" => {
                let ink = rgb(0x10265a);
                let bg = TypedStyle::new().bg(rgb(0xeef3ff)).linear_gradient(
                    112.,
                    [
                        GradientStop::new(0.04, rgb(0xeef3ff)),
                        GradientStop::new(0.42, rgb(0xe0e9ff)),
                        GradientStop::new(1.0, rgb(0xb5cbff)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(PointerEvents::None)
                    .pattern_grid(35., 1., rgba(0x4569e6, 29))
                    .mask_fade(105., 0.11, 0.85);
                let art = col(0.).width_pct(88.).height_pct(88.).drop_shadow(
                    4.,
                    23.,
                    17.,
                    rgba(0x233998, 74),
                );
                (ink, bg, pat, art)
            }
            "tenorm" => {
                let ink = rgb(0x572414);
                let bg = TypedStyle::new().bg(rgb(0xffebdc)).linear_gradient(
                    114.,
                    [
                        GradientStop::new(0., rgb(0xffebdc)),
                        GradientStop::new(1., rgb(0xffceb0)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(PointerEvents::None)
                    .pattern_stripes(45., 9., 1., rgba(0xec7640, 24))
                    .mask_fade(145., 0.40, 1.0);
                let art = col(0.)
                    .width_pct(94.)
                    .height_pct(90.)
                    .margin_top(16.)
                    .drop_shadow(-12., 22., 18., rgba(0xaf4012, 41));
                (ink, bg, pat, art)
            }
            "myrodex" => {
                let ink = rgb(0xffffff);
                let bg = TypedStyle::new().bg(rgb(0x23113f)).linear_gradient(
                    135.,
                    [
                        GradientStop::new(0.10, rgb(0x23113f)),
                        GradientStop::new(0.58, rgb(0x421283)),
                        GradientStop::new(1.0, rgb(0x812bfc)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(PointerEvents::None)
                    .pattern_dots(14., 0.9, rgba(0xffffff, 85))
                    .mask_fade(145., 0.20, 1.0);
                let art = col(0.)
                    .width_pct(92.)
                    .height_pct(92.)
                    .rotate(1.)
                    .drop_shadow(-8., 16., 15., rgba(0x1e043f, 153));
                (ink, bg, pat, art)
            }
            "respond" => {
                let ink = rgb(0x31220c);
                let bg = TypedStyle::new().bg(rgb(0xfff1bc)).linear_gradient(
                    140.,
                    [
                        GradientStop::new(0., rgb(0xfff1bc)),
                        GradientStop::new(1., rgb(0xffcc48)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(PointerEvents::None)
                    .pattern_rings(0.75, 0.70, 20., 1., rgba(0xeb8a1b, 64))
                    .mask_fade(165., 0.28, 0.83);
                let art = col(0.).width_pct(90.).height_pct(88.).drop_shadow(
                    2.,
                    16.,
                    13.,
                    rgba(0x905307, 74),
                );
                (ink, bg, pat, art)
            }
            _ => {
                let ink = rgb(0x2a214e);
                let bg = TypedStyle::new().bg(rgb(0xebe9ff)).linear_gradient(
                    135.,
                    [
                        GradientStop::new(0., rgb(0xebe9ff)),
                        GradientStop::new(1., rgb(0xc4bfff)),
                    ],
                );
                let pat = col(0.)
                    .position_absolute()
                    .inset_top_px(0.)
                    .inset_right_px(0.)
                    .inset_bottom_px(0.)
                    .inset_left_px(0.)
                    .pointer_events(PointerEvents::None)
                    .pattern_dots(18., 1.2, rgba(0x6249fa, 54))
                    .mask_fade(155., 0.20, 1.0);
                let art = col(0.)
                    .width_pct(92.)
                    .height_pct(90.)
                    .rotate(-1.)
                    .drop_shadow(1., 18., 14., rgba(0x493abb, 68));
                (ink, bg, pat, art)
            }
        };

        let mut frame = col(0.);
        frame.merge(&bg_style);
        let frame = frame
            .position_relative()
            .width_pct(100.)
            .aspect_ratio(1.12)
            .border_radius(24.)
            .overflow_clip()
            .align_items(FlexAlign::Center)
            .justify_content(FlexJustify::Center)
            .box_shadows([inset_ring(ColorRgba::rgba(ink.r, ink.g, ink.b, 18))])
            .at_with(MediaQuery::max_width(750), |m| {
                m.aspect_ratio(1.75).border_radius(19.)
            });
        let art_img = image(
            &format!("/media/art/{id}.webp"),
            "",
            art_style.pointer_events(PointerEvents::None),
            ImageFit::Contain,
        );
        node(frame).children((node(pat_style), art_img))
    }

    fn story_poster(&self, project: &Project) -> Option<Node> {
        if let Some(cover) = project.cover_art()
            && matches!(
                cover,
                "nativeview" | "tenorm" | "myrodex" | "respond" | "spacebar"
            )
        {
            return Some(self.cover_poster(cover));
        }
        let path = project.poster()?;
        let frame = col(0.)
            .width_pct(100.)
            .aspect_ratio(2.0)
            .border_radius(24.)
            .overflow_clip()
            .border(1., self.ink.line)
            .at_with(MediaQuery::max_width(750), |m| m.border_radius(19.));
        Some(node(frame).child(image(
            &path,
            &project.name,
            col(0.).width_pct(100.).height_pct(100.),
            ImageFit::Cover,
        )))
    }

    fn facts_bar(&self, items: [(&str, String); 4]) -> Node {
        let c = self.ink;
        let cells = items
            .into_iter()
            .map(|(k, v)| {
                node(col(4.)).children((
                    text(k, 13., 500, c.muted),
                    Text(v).style(style(16., 545, c.ink).line_height_ratio(1.35)),
                ))
            })
            .collect::<Vec<_>>();
        let grid = node(
            TypedStyle::new()
                .display_grid()
                .grid_cols(grid_repeat(4))
                .gap(22.)
                .width_pct(100.)
                .padding_y(24.)
                .at_with(MediaQuery::max_width(750), |m| {
                    m.grid_cols(grid_repeat(2)).gap(14.).padding_y(20.)
                }),
        )
        .children(cells);
        node(col(0.).width_pct(100.)).children((line(c.line), grid, line(c.line)))
    }

    pub fn story(&self, project: &Project, next: &Project) -> Node {
        let c = self.ink;
        let s = project.story();
        let article = article::parse(source(&s.slug));
        let badge = match project.icon.as_deref() {
            Some(id) => any(square(crate::brand(id), 27., 7.)),
            None => any(icon("book", 20., c.ink)),
        };
        let project_row = node(row(9.).margin_bottom(16.)).children((
            badge,
            Text(project.name.clone()).style(style(18., 595, c.ink).letter_spacing(-18. * 0.03)),
        ));
        let links = s
            .links
            .iter()
            .map(|(name, href)| {
                let label =
                    if let Some(n) = project.stars.filter(|&n| n > 0 && name == "Source code") {
                        format!("{name} · {} stars", digits(n))
                    } else {
                        name.clone()
                    };
                self.read_link(&label, href)
            })
            .collect::<Vec<_>>();
        let links_row =
            (!links.is_empty()).then(|| node(wrap(22.).margin_top(16.)).children(links));
        let left_col = node(col(0.)).children((
            project_row,
            self.story_h1(&s.title),
            node(col(0.).margin_top(18.)).child(self.deck(&s.intro)),
            links_row,
        ));
        let poster = self.story_poster(project);
        let story_top = if let Some(art) = poster {
            node(
                TypedStyle::new()
                    .display_grid()
                    .grid_cols(vec![GridTrack::Fr(1.35), GridTrack::Fr(1.0)])
                    .gap(48.)
                    .align_items(FlexAlign::Center)
                    .width_pct(100.)
                    .padding_top(22.)
                    .padding_bottom(38.)
                    .at_with(MediaQuery::max_width(750), |m| {
                        m.grid_cols(grid_repeat(1))
                            .gap(25.)
                            .padding_top(16.)
                            .padding_bottom(22.)
                    }),
            )
            .children((left_col, art))
        } else {
            node(
                col(0.)
                    .width_pct(100.)
                    .max_width_px(825.)
                    .padding_top(22.)
                    .padding_bottom(38.),
            )
            .child(left_col)
        };
        let facts = self.facts_bar([
            ("Role", s.role.clone()),
            ("Field", s.category.clone()),
            ("Period", s.year.clone()),
            ("Reading time", format!("{} min", article.minutes)),
        ]);
        let next_card = self.next(
            &format!("Next project · {}", next.name),
            &next.story().title,
            &next.route,
        );
        node(col(0.).width_pct(100.))
            .test_id("top")
            .with(dom_id("top"))
            .children((
                self.crumb("Projects", "/projects/"),
                story_top,
                facts,
                self.recorded(&s.slug),
                self.reader_body(article, "en", None, next_card),
            ))
    }

    pub fn post(&self, p: &Post, next: &Post) -> Node {
        let c = self.ink;
        let article = article::parse(source(&p.slug));
        let de = p.lang.as_deref() == Some("de");
        let lang = if de { "de" } else { "en" };
        let avatar = image(
            "/media/photo/samuel-small.webp",
            crate::AUTHOR,
            col(0.)
                .width_px(34.)
                .height_px(34.)
                .border_radius(17.)
                .overflow_clip(),
            ImageFit::Cover,
        );
        let author_text = Text(crate::AUTHOR.to_owned()).style(
            style(14., 550, c.ink)
                .transition_colors()
                .duration_ms(150)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let author_link = self.go(crate::AUTHOR, "/about/", row(0.).group(), author_text);
        let byline = node(wrap(10.).margin_top(22.)).children((
            avatar,
            author_link,
            text(format!("·  {}", p.date), 14., 450, c.muted),
            text(
                format!(
                    "·  {} {}",
                    article.minutes,
                    if de { "Min." } else { "min read" }
                ),
                14.,
                450,
                c.muted,
            ),
        ));
        let top_links = self.post_links(&p.links, 26.);
        let bottom_links = self.post_links(&p.links, 40.);
        let header = node(
            col(0.)
                .width_pct(100.)
                .max_width_px(935.)
                .padding_top(16.)
                .padding_bottom(32.),
        )
        .children((
            self.story_h1(&p.title),
            node(col(0.).margin_top(18.)).child(self.deck(&p.description)),
            byline,
            top_links,
        ));
        let next_card = self.next(
            if de { "Weiterlesen" } else { "Next article" },
            &next.title,
            &next.path,
        );
        node(col(0.).width_pct(100.))
            .test_id("top")
            .with(dom_id("top"))
            .children((
                self.crumb("Writing", "/writing/"),
                header,
                line(c.line),
                self.recorded(&p.slug),
                self.reader_body(article, lang, bottom_links, next_card),
            ))
    }

    fn post_links(&self, links: &[(String, String)], margin_top: f32) -> Option<Node> {
        if links.is_empty() {
            return None;
        }
        let c = self.ink;
        let cards = links
            .iter()
            .map(|(label, href)| {
                let title = Text(label.clone()).style(
                    style(15.5, 560, c.ink)
                        .line_height_ratio(1.3)
                        .transition_colors()
                        .duration_ms(150)
                        .on_group_hover_with(move |h| h.text_color(c.blue)),
                );
                let arrow = node(
                    row(0.)
                        .flex_shrink(0.)
                        .text_color(c.muted)
                        .transition_all()
                        .duration_ms(180)
                        .ease_cubic_bezier(0.2, 0., 0., 1.)
                        .on_group_hover_with(move |h| h.text_color(c.blue).translate(3., 0.)),
                )
                .child(icon_inherit("arrow", 16.));
                let card_style = row(14.)
                    .justify_content(FlexJustify::SpaceBetween)
                    .align_items(FlexAlign::Center)
                    .width_pct(100.)
                    .padding_xy(20., 15.)
                    .border_radius(14.)
                    .bg(c.surface)
                    .border(1., c.line)
                    .group()
                    .transition_colors()
                    .duration_ms(150)
                    .on_hover_with(move |h| h.border(1., c.blue));
                self.go(label, href, card_style, (title, arrow))
            })
            .collect::<Vec<_>>();
        let cols = vec![
            GridTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
            GridTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Fr(1.)),
        ];
        let grid_style = TypedStyle::new()
            .display_grid()
            .grid_cols(cols)
            .gap(14.)
            .width_pct(100.)
            .margin_top(margin_top)
            .at_with(MediaQuery::compact(), |m| {
                m.grid_cols(vec![GridTrack::MinMax(
                    GridTrackUnit::Px(0.),
                    GridTrackUnit::Fr(1.),
                )])
            });
        Some(node(grid_style).children(cards))
    }

    fn recorded(&self, slug: &str) -> Option<Node> {
        let v = self.app.activity.all().projects.get(slug)?;
        let total = tokens(v);
        if total == 0 && v[6] == 0 {
            return None;
        }
        let c = self.ink;
        let ui = self.clone();
        let metrics = *v;
        let expanded = LocalSignal::new(false);
        let snippets = node(wrap(18.).align_items(FlexAlign::Center)).children((
            (total > 0).then(|| {
                node(row(5.)).children((
                    text(short(total), 14., 580, c.ink),
                    text("AI tokens", 14., 440, c.muted),
                ))
            }),
            (metrics[6] > 0).then(|| {
                node(row(5.)).children((
                    text(hours(metrics[6], true), 14., 580, c.ink),
                    text("tracked", 14., 440, c.muted),
                ))
            }),
        ));
        let chevron = Node::new()
            .style(move || {
                let base = row(0.)
                    .transition_transform()
                    .duration_ms(180)
                    .ease_cubic_bezier(0.2, 0., 0., 1.);
                if expanded.get() {
                    base.rotate(180.)
                } else {
                    base.rotate(0.)
                }
            })
            .child(icon("down", 16., c.muted));
        let summary_left = node(row(9.)).children((
            icon("activity", 16., c.blue),
            text("Recorded activity", 15., 540, c.ink),
        ));
        let summary_right =
            node(row(12.).align_items(FlexAlign::Center)).children((snippets, chevron));
        let toggle = tap(
            "Recorded activity",
            spread()
                .width_pct(100.)
                .padding_y(18.)
                .flex_wrap(FlexWrap::Wrap),
            (summary_left, summary_right),
            move || expanded.set(!expanded.peek()),
        );
        let details = Show::new(
            move || expanded.get(),
            move || {
                let mut cells = Vec::new();
                if total > 0 {
                    for (k, n) in PARTS.into_iter().zip(metrics) {
                        cells.push(node(col(4.)).children((
                            text(k, 13., 480, ui.ink.muted),
                            text(digits(n), 18., 560, ui.ink.ink),
                        )));
                    }
                    cells.push(node(col(4.)).children((
                        text("Model calls", 13., 480, ui.ink.muted),
                        text(digits(metrics[4]), 18., 560, ui.ink.ink),
                    )));
                    cells.push(node(col(4.)).children((
                        text("Sessions", 13., 480, ui.ink.muted),
                        text(digits(metrics[5]), 18., 560, ui.ink.ink),
                    )));
                }
                if metrics[6] > 0 {
                    cells.push(node(col(4.)).children((
                        text("Tracked time", 13., 480, ui.ink.muted),
                        text(hours(metrics[6], true), 18., 560, ui.ink.ink),
                    )));
                }
                let grid = node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(grid_repeat(4))
                        .gap(18.)
                        .width_pct(100.)
                        .padding_y(12.)
                        .at_with(MediaQuery::max_width(800), |m| m.grid_cols(grid_repeat(2))),
                )
                .children(cells);
                node(col(10.).padding_bottom(22.).width_pct(100.)).children((
                    grid,
                    text(
                        "Totals cover the available records for this project.",
                        14.,
                        440,
                        ui.ink.mid,
                    ),
                    ui.link("Compare projects", STATS),
                ))
            },
        );
        Some(node(col(0.).width_pct(100.)).children((toggle, details, line(c.line))))
    }

    fn toc(&self, headings: &[Heading], de: bool) -> Node {
        let c = self.ink;
        let dated = headings.iter().any(|h| h.stamp.is_some());
        let active = LocalSignal::new(0usize);
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        {
            let active_shared = SharedSignal::new(0usize);
            let active_handle = use_shared_signal(&active_shared);
            nativeview::reactive::create_effect(move || {
                let next = active_handle.get();
                if active.peek() != next {
                    active.set(next);
                }
            });
            mount_scroll_spy(
                headings.iter().map(|h| h.id.clone()).collect(),
                active_shared,
            );
        }
        let heading_label = if de {
            "In diesem Beitrag"
        } else if dated {
            "Experiment log · 2026"
        } else {
            "On this page"
        };
        let dot_halo = BoxShadow {
            offset_x: 0.,
            offset_y: 0.,
            blur_radius: 0.,
            spread_radius: 6.,
            color: ColorRgba::rgba(c.blue.r, c.blue.g, c.blue.b, 36).into(),
            inset: false,
        };
        let links = headings
            .iter()
            .enumerate()
            .map(|(idx, h)| {
                let href = format!("#{}", h.id);
                let label = Text(h.label.clone()).style(move || {
                    let is_active = active.get() == idx;
                    style(
                        14.,
                        if is_active { 540 } else { 460 },
                        if is_active { c.blue } else { c.muted },
                    )
                    .line_height_ratio(1.4)
                    .transition_colors()
                    .duration_ms(150)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_group_hover_with(move |s| s.text_color(c.blue))
                });
                if dated {
                    let rail = node(
                        col(0.)
                            .position_absolute()
                            .inset_left_px(4.)
                            .inset_top_px(0.)
                            .inset_bottom_px(0.)
                            .width_px(1.5)
                            .bg(c.line),
                    );
                    let dot = Node::new().style(move || {
                        let is_active = active.get() == idx;
                        let mut s = col(0.)
                            .position_absolute()
                            .inset_left_px(0.5)
                            .inset_top_px(13.)
                            .width_px(9.)
                            .height_px(9.)
                            .border_radius(4.5)
                            .bg(if is_active { c.blue } else { c.line })
                            .border(2., c.paper)
                            .transition_all()
                            .duration_ms(150)
                            .ease_cubic_bezier(0.2, 0., 0., 1.)
                            .on_group_hover_with(move |h| h.bg(c.blue).box_shadows([dot_halo]));
                        if is_active {
                            s = s.box_shadows([dot_halo]);
                        }
                        s
                    });
                    let stamp = h.stamp.as_ref().map(|d| {
                        Text(d.clone()).style(move || {
                            let is_active = active.get() == idx;
                            style(12., 520, if is_active { c.blue } else { c.muted })
                                .font_family(MONO)
                                .line_height_ratio(1.4)
                                .transition_colors()
                                .duration_ms(150)
                                .ease_cubic_bezier(0.2, 0., 0., 1.)
                                .on_group_hover_with(move |s| s.text_color(c.blue))
                        })
                    });
                    let content =
                        node(col(3.).padding_left(22.).padding_y(7.)).children((stamp, label));
                    node(
                        col(0.)
                            .position_relative()
                            .group()
                            .cursor(CursorKind::Pointer),
                    )
                    .aria(AriaProps::new().role(AriaRole::Link).label(h.label.clone()))
                    .with(nativeview::ui::link_href_modifier(href))
                    .children((rail, dot, content))
                } else {
                    node(col(0.).padding_y(6.).group().cursor(CursorKind::Pointer))
                        .aria(AriaProps::new().role(AriaRole::Link).label(h.label.clone()))
                        .with(nativeview::ui::link_href_modifier(href))
                        .child(label)
                }
            })
            .collect::<Vec<_>>();
        let top_text = if de { "Nach oben" } else { "Back to top" };
        let up_icon = icon_inherit_with(
            "up",
            15.,
            col(0.)
                .flex_shrink(0.)
                .text_color(c.muted)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |s| s.text_color(c.blue)),
        );
        let to_top = node(
            row(5.)
                .margin_top(14.)
                .padding_y(6.)
                .group()
                .cursor(CursorKind::Pointer),
        )
        .aria(AriaProps::new().role(AriaRole::Link).label(top_text))
        .with(nativeview::ui::link_href_modifier("#top".to_owned()))
        .children((
            up_icon,
            Text(top_text).style(
                style(14., 480, c.muted)
                    .transition_colors()
                    .duration_ms(150)
                    .ease_cubic_bezier(0.2, 0., 0., 1.)
                    .on_group_hover_with(move |s| s.text_color(c.blue)),
            ),
        ));
        node(
            col(0.)
                .position_sticky()
                .inset_top_px(48.)
                .at_with(MediaQuery::max_width(980), |m| m.display(Display::None)),
        )
        .children((
            node(col(0.).margin_bottom(12.)).child(text(heading_label, 14., 640, c.ink)),
            node(col(0.)).children(links),
            to_top,
        ))
    }

    fn reader_body(
        &self,
        article: Article<'_>,
        lang: &str,
        bottom_links: Option<Node>,
        next_card: Node,
    ) -> Node {
        let has_toc = article.headings.len() >= 2;
        let toc = has_toc.then(|| self.toc(&article.headings, lang == "de"));
        let prose_col = node(col(0.).width_pct(100.).min_width_px(0.).max_width_px(707.))
            .children((self.blocks(article), bottom_links, next_card));
        if let Some(aside) = toc {
            node(
                TypedStyle::new()
                    .display_grid()
                    .grid_cols(vec![
                        GridTrack::Px(202.),
                        GridTrack::MinMax(GridTrackUnit::Px(0.), GridTrackUnit::Px(707.)),
                    ])
                    .column_gap(72.)
                    .align_items(FlexAlign::FlexStart)
                    .width_pct(100.)
                    .padding_top(56.)
                    .at_with(MediaQuery::max_width(980), |m| {
                        m.grid_cols(vec![GridTrack::MinMax(
                            GridTrackUnit::Px(0.),
                            GridTrackUnit::Fr(1.),
                        )])
                        .column_gap(0.)
                        .padding_top(36.)
                    })
                    .at_with(MediaQuery::compact(), |m| m.padding_top(32.)),
            )
            .children((aside, prose_col))
        } else {
            node(
                col(0.)
                    .width_pct(100.)
                    .padding_top(44.)
                    .at_with(MediaQuery::compact(), |m| m.padding_top(28.)),
            )
            .child(prose_col)
        }
    }

    fn next(&self, label: &str, title_text: &str, path: &str) -> Node {
        let c = self.ink;
        let title_view = Text(title_text.to_owned()).style(
            style(26., 575, c.ink)
                .line_height_ratio(1.23)
                .letter_spacing(-26. * 0.036)
                .at_with(MediaQuery::compact(), |m| {
                    m.font_size(22.).letter_spacing(-22. * 0.036)
                })
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        );
        let arrow = node(
            row(0.)
                .transition_transform()
                .duration_ms(180)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(|h| h.translate(3., 0.)),
        )
        .child(icon_inherit_with(
            "arrow",
            26.,
            col(0.)
                .flex_shrink(0.)
                .text_color(c.muted)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_group_hover_with(move |h| h.text_color(c.blue)),
        ));
        let grid = node(
            TypedStyle::new()
                .display_grid()
                .grid_cols(vec![GridTrack::Fr(1.), GridTrack::Auto])
                .gap(24.)
                .align_items(FlexAlign::Center)
                .width_pct(100.)
                .padding_top(30.),
        )
        .children((
            node(col(6.)).children((text(label, 14., 500, c.muted), title_view)),
            arrow,
        ));
        self.go(
            title_text,
            path,
            col(0.).width_pct(100.).margin_top(48.).group(),
            (line(c.line), grid),
        )
    }

    fn code_card(&self, language: &str, code_source: &str) -> Node {
        let copied = LocalSignal::new(false);
        let copy_payload = code_source.to_owned();
        let copy_icon = Show::new(
            move || copied.get(),
            move || icon("check", 15., rgb(0x95c7ff)),
        );
        let default_icon = Show::new(
            move || !copied.get(),
            move || icon("copy", 15., rgb(0xcacadd)),
        );
        let copy_btn = tap(
            "Copy code",
            row(0.)
                .width_px(34.)
                .height_px(34.)
                .border_radius(8.)
                .justify_content(FlexJustify::Center)
                .transition_colors()
                .duration_ms(150)
                .ease_cubic_bezier(0.2, 0., 0., 1.)
                .on_hover_with(|h| h.bg(rgba(0xffffff, 26))),
            (copy_icon, default_icon),
            move || {
                #[cfg(all(feature = "browser", target_arch = "wasm32"))]
                web_copy_and_reset(&copy_payload, copied);
                #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
                {
                    if let Some(client) =
                        nativeview::app::use_direct_host().client::<DirectClipboardClient>()
                    {
                        let _ = client.write_text(&copy_payload);
                    }
                    copied.set(true);
                }
            },
        );
        let toolbar = node(
            spread()
                .width_pct(100.)
                .height_px(40.)
                .padding_left(20.)
                .padding_right(6.),
        )
        .children((
            Text(language.to_owned()).style(
                style(12., 500, rgb(0xcacadd))
                    .font_family(MONO)
                    .letter_spacing(0.),
            ),
            copy_btn,
        ));
        let highlighted_lines = tokenize_code(language, code_source)
            .into_iter()
            .map(|tokens| {
                let spans = if tokens.is_empty() {
                    vec![
                        Text(" ").style(
                            TypedStyle::new()
                                .display(Display::Inline)
                                .font_size(14.)
                                .font_weight(440)
                                .text_color(TokenKind::Plain.color())
                                .font_family(MONO)
                                .line_height_ratio(1.65)
                                .white_space(WhiteSpace::Pre)
                                .letter_spacing(0.),
                        ),
                    ]
                } else {
                    tokens
                        .into_iter()
                        .map(|(kind, text)| {
                            Text(text).style(
                                TypedStyle::new()
                                    .display(Display::Inline)
                                    .font_size(14.)
                                    .font_weight(440)
                                    .text_color(kind.color())
                                    .font_family(MONO)
                                    .line_height_ratio(1.65)
                                    .white_space(WhiteSpace::Pre)
                                    .letter_spacing(0.),
                            )
                        })
                        .collect()
                };
                node(
                    TypedStyle::new()
                        .display(Display::Block)
                        .white_space(WhiteSpace::Pre),
                )
                .children(spans)
            })
            .collect::<Vec<_>>();
        let body = node(
            col(0.)
                .width_pct(100.)
                .padding_xy(22., 18.)
                .overflow_x(Overflow::Auto),
        )
        .children(highlighted_lines);
        node(
            col(0.)
                .width_pct(100.)
                .margin_y(10.)
                .bg(rgb(0x1a1b24))
                .border_radius(15.)
                .overflow_clip(),
        )
        .children((toolbar, line(rgba(0xffffff, 31)), body))
    }

    fn method_note_card(&self, summary: &str, body_prose: Vec<String>) -> Node {
        let c = self.ink;
        let ui = self.clone();
        let open = LocalSignal::new(false);
        let chevron = Node::new()
            .style(move || {
                let base = row(0.)
                    .transition_transform()
                    .duration_ms(180)
                    .ease_cubic_bezier(0.2, 0., 0., 1.);
                if open.get() {
                    base.rotate(180.)
                } else {
                    base.rotate(0.)
                }
            })
            .child(icon("down", 16., c.blue));
        let trigger = tap(
            summary,
            spread().width_pct(100.),
            (text(summary, 16., 590, c.ink), chevron),
            move || open.set(!open.peek()),
        );
        let body = Show::new(
            move || open.get(),
            move || {
                let views = body_prose.iter().map(|md| ui.prose(md)).collect::<Vec<_>>();
                node(col(10.).padding_top(12.).width_pct(100.)).children(views)
            },
        );
        node(
            col(0.)
                .width_pct(100.)
                .margin_y(14.)
                .padding_xy(21., 16.)
                .border_radius(14.)
                .bg(c.surface),
        )
        .children((trigger, body))
    }

    fn blocks(&self, article: Article<'_>) -> Node {
        let c = self.ink;
        let mut sections: Vec<AnyView> = Vec::new();
        let mut iter = article.blocks.into_iter().peekable();
        let mut first_heading = true;

        while let Some(b) = iter.next() {
            match b {
                Block::Video(clip) => sections.push(any(self.video(clip))),
                Block::Prose(markdown) => sections.push(self.prose(markdown)),
                Block::Markup(markup) => {
                    if markup.contains("method-note") {
                        static SUMMARY: LazyLock<Regex> = LazyLock::new(|| {
                            Regex::new(r"(?s)<summary[^>]*>(.*?)</summary>").unwrap()
                        });
                        let summary_label = SUMMARY
                            .captures(markup)
                            .map(|cap| decode_entities(&strip_tags(&cap[1])))
                            .unwrap_or_else(|| "Method note".to_owned());
                        let mut inner_prose: Vec<String> = Vec::new();
                        if markup.contains("</details>") {
                            let after = markup
                                .split_once("</summary>")
                                .map(|(_, rest)| rest)
                                .unwrap_or("")
                                .replace("</details>", "");
                            let trimmed = after.trim();
                            if !trimmed.is_empty() {
                                inner_prose.push(trimmed.to_owned());
                            }
                        } else {
                            for next_b in iter.by_ref() {
                                match next_b {
                                    Block::Markup(m) if m.contains("</details>") => break,
                                    Block::Prose(md) => inner_prose.push(md.to_owned()),
                                    Block::Markup(m) => {
                                        let t = decode_entities(&strip_tags(m));
                                        if !t.is_empty() {
                                            inner_prose.push(t);
                                        }
                                    }
                                    Block::Code { language, source } => {
                                        inner_prose.push(format!("~~~{language}\n{source}\n~~~"));
                                    }
                                    Block::Heading(h) => {
                                        inner_prose.push(format!("### {}", h.label))
                                    }
                                    Block::Video(_) | Block::Demo(_) => {}
                                }
                            }
                        }
                        sections.push(any(self.method_note_card(&summary_label, inner_prose)));
                    } else if markup.trim() == "</details>" {
                        continue;
                    } else {
                        sections.push(self.raw_block(markup));
                    }
                }
                Block::Heading(h) => {
                    let is_h2 = h.level == 2;
                    let top_pad = if is_h2 {
                        if first_heading && sections.is_empty() {
                            0.
                        } else {
                            40.
                        }
                    } else {
                        28.
                    };
                    first_heading = false;
                    let date = h.stamp.as_ref().map(|d| {
                        Text(d.clone()).style(
                            style(15., 520, c.blue)
                                .font_family(MONO)
                                .line_height_ratio(1.4),
                        )
                    });
                    let mut heading_style = style(if is_h2 { 30. } else { 22. }, 580, c.ink)
                        .line_height_ratio(1.21)
                        .letter_spacing(if is_h2 { -30. * 0.04 } else { -22. * 0.026 });
                    if is_h2 {
                        heading_style = heading_style.at_with(MediaQuery::compact(), |m| {
                            m.font_size(25.).letter_spacing(-25. * 0.04)
                        });
                    }
                    let heading_view = Text(h.label.clone())
                        .style(heading_style)
                        .aria(AriaProps::new().role(AriaRole::Heading).level(h.level));
                    sections.push(any(node(col(8.).padding_top(top_pad).width_pct(100.))
                        .test_id(h.id.clone())
                        .with(dom_id(h.id.clone()))
                        .children((date, heading_view))));
                }
                Block::Code { language, source } => {
                    sections.push(any(self.code_card(&language, &source)));
                }
                Block::Demo(name) => sections.push(self.demo(&name)),
            }
        }
        node(col(14.).width_pct(100.).min_width_px(0.)).children(sections)
    }

    fn illustration(&self, path: &str, alt: &str) -> Node {
        let c = self.ink;
        let is_dark = self.state.dark.get();
        let dark_path = (path.starts_with("/media/factoring/")
            && path.ends_with(".svg")
            && !path.ends_with("-dark.svg"))
        .then(|| format!("{}-dark.svg", path.trim_end_matches(".svg")));
        let bg = if path.contains("/art/") {
            c.surface
        } else if path.starts_with("/media/factoring/") {
            c.card
        } else {
            c.paper
        };
        let thumb_style = col(0.)
            .height_px(320.)
            .at_with(MediaQuery::compact(), |m| m.height_px(200.))
            .width_pct(100.)
            .border_radius(13.)
            .border(1., c.line)
            .overflow_clip()
            .bg(bg)
            .cursor(CursorKind::Pointer);
        let open = LocalSignal::new(false);
        let title_str = alt.to_owned();
        let trigger = if let Some(ref dark_url) = dark_path {
            let light_style = if is_dark {
                thumb_style.clone().display(Display::None)
            } else {
                thumb_style.clone()
            };
            let dark_style = if is_dark {
                thumb_style
            } else {
                thumb_style.display(Display::None)
            };
            tap(
                alt,
                col(0.).width_pct(100.),
                node(col(0.).width_pct(100.)).children((
                    image(path, &title_str, light_style, ImageFit::Contain),
                    image(dark_url, &title_str, dark_style, ImageFit::Contain),
                )),
                move || open.set(true),
            )
        } else {
            tap(
                alt,
                col(0.).width_pct(100.),
                image(path, &title_str, thumb_style, ImageFit::Contain),
                move || open.set(true),
            )
        };
        let overlay_light = path.to_owned();
        let overlay_dark = dark_path;
        let dark_signal = self.state.dark;
        let overlay_alt = alt.to_owned();
        let lightbox = Show::new(
            move || open.get(),
            move || {
                #[cfg(all(feature = "browser", target_arch = "wasm32"))]
                mount_escape_close(open);
                let overlay_url = if dark_signal.get() {
                    overlay_dark.as_deref().unwrap_or(&overlay_light)
                } else {
                    &overlay_light
                };
                let close_btn = tap(
                    "Close image",
                    row(6.)
                        .padding_xy(14., 8.)
                        .border_radius(20.)
                        .bg(rgb(0xffffff)),
                    (
                        icon("close", 16., rgb(0x15151a)),
                        text("Close", 14., 560, rgb(0x15151a)),
                    ),
                    move || open.set(false),
                );
                let full_img = image(
                    overlay_url,
                    &overlay_alt,
                    col(0.)
                        .width_pct(90.)
                        .height_pct(78.)
                        .border_radius(10.)
                        .overflow_clip()
                        .cursor(CursorKind::Pointer),
                    ImageFit::Contain,
                );
                node(
                    col(14.)
                        .position_fixed()
                        .inset_top_px(0.)
                        .inset_right_px(0.)
                        .inset_bottom_px(0.)
                        .inset_left_px(0.)
                        .z_index(100)
                        .bg(rgba(0x08090c, 204))
                        .backdrop_blur(8.)
                        .align_items(FlexAlign::Center)
                        .justify_content(FlexJustify::Center)
                        .padding(24.)
                        .cursor(CursorKind::Pointer),
                )
                .aria(
                    AriaProps::new()
                        .role(AriaRole::Dialog)
                        .label("Image detail"),
                )
                .on_press(move |_| open.set(false))
                .children((close_btn, full_img))
            },
        );
        node(col(0.).width_pct(100.)).children((trigger, lightbox))
    }

    fn figure_card(&self, item: &str) -> Option<Node> {
        static IMAGE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"<img [^>]*src="([^"]+)"[^>]*>"#).unwrap());
        static ALT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"alt="([^"]*)""#).unwrap());
        static CAPTION: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"(?s)<figcaption[^>]*>(.*?)</figcaption>").unwrap());
        static LINK: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"(?s)<a [^>]*href="([^"]+)"[^>]*>(.*?)</a>"#).unwrap());

        let mut parts: Vec<AnyView> = Vec::new();
        let mut alt = "Image";
        for capture in IMAGE.captures_iter(item) {
            let src = &capture[1];
            alt = ALT
                .captures(capture.get(0).unwrap().as_str())
                .and_then(|v| v.get(1))
                .map_or("Image", |v| v.as_str());
            if has_asset(src) {
                parts.push(any(self.illustration(src, alt)));
            } else {
                parts.push(any(self.link(alt, src)));
            }
        }
        let mut shown = std::collections::BTreeSet::new();
        let mut links: Vec<(&str, String)> = Vec::new();
        for a in LINK.captures_iter(item) {
            let href = a.get(1).unwrap().as_str();
            if !shown.insert(href) {
                continue;
            }
            let label = decode_entities(&strip_tags(&a[2]));
            links.push((href, label));
        }
        if let Some(cap) = CAPTION.captures(item) {
            let raw_cap = &cap[1];
            let caption_text = decode_entities(&strip_tags(raw_cap));
            let non_link_text = decode_entities(&strip_tags(&LINK.replace_all(raw_cap, "")));
            let matches_link = links
                .iter()
                .any(|(_, label)| label.trim() == caption_text.trim());
            if !caption_text.is_empty() && !non_link_text.trim().is_empty() && !matches_link {
                parts.push(any(Text(caption_text)
                    .style(style(14., 450, self.ink.muted).line_height_ratio(1.48))));
            }
        } else {
            let copy = decode_entities(&strip_tags(
                &LINK.replace_all(&item.replace("</span><span>", " · "), ""),
            ));
            if !copy.is_empty() {
                parts.push(any(
                    Text(copy).style(style(14., 450, self.ink.muted).line_height_ratio(1.48))
                ));
            }
        }
        for (href, label) in links {
            parts.push(any(
                self.link(if label.is_empty() { alt } else { &label }, href)
            ));
        }
        if parts.is_empty() {
            None
        } else {
            Some(node(col(10.).width_pct(100.)).children(parts))
        }
    }

    fn raw_block(&self, markup: &str) -> AnyView {
        let c = self.ink;
        if markup.contains("class=\"formula\"") {
            let expr = decode_entities(&strip_tags(markup));
            return any(node(
                col(0.)
                    .width_pct(100.)
                    .margin_y(12.)
                    .padding(22.)
                    .border_radius(11.)
                    .bg(c.surface)
                    .align_items(FlexAlign::Center),
            )
            .child(
                Text(expr).style(
                    responsive_style(20., 16., 500, c.ink)
                        .font_family(MONO)
                        .text_align(TextAlign::Center)
                        .line_height_ratio(1.4),
                ),
            ));
        }
        if markup.contains("class=\"archive-line\"") {
            static SPAN: LazyLock<Regex> =
                LazyLock::new(|| Regex::new(r"(?s)<span[^>]*>(.*?)</span>").unwrap());
            let spans: Vec<String> = SPAN
                .captures_iter(markup)
                .map(|cap| decode_entities(&strip_tags(&cap[1])))
                .collect();
            let left = spans.first().cloned().unwrap_or_default();
            let right = spans.get(1).cloned().unwrap_or_default();
            return any(node(col(0.).width_pct(100.).margin_y(16.)).children((
                line(c.ink),
                node(
                    spread()
                        .width_pct(100.)
                        .padding_y(15.)
                        .flex_wrap(FlexWrap::Wrap),
                )
                .children((text(left, 17., 595, c.ink), text(right, 14., 450, c.muted))),
                line(c.ink),
            )));
        }
        if markup.contains("class=\"original-source\"") {
            static PARA: LazyLock<Regex> =
                LazyLock::new(|| Regex::new(r"(?s)<p[^>]*>(.*?)</p>").unwrap());
            static LINK: LazyLock<Regex> = LazyLock::new(|| {
                Regex::new(r#"(?s)<a [^>]*href="([^"]+)"[^>]*>(.*?)</a>"#).unwrap()
            });
            let para = PARA
                .captures(markup)
                .map(|cap| decode_entities(&strip_tags(&cap[1])))
                .unwrap_or_default();
            let link_node = LINK.captures(markup).map(|cap| {
                let href = &cap[1];
                let label = decode_entities(&strip_tags(&cap[2].replace("<span>", " · ")));
                self.link(&label, href)
            });
            return any(node(
                col(12.)
                    .width_pct(100.)
                    .margin_top(24.)
                    .padding(22.)
                    .border_radius(14.)
                    .bg(c.surface),
            )
            .children((
                (!para.is_empty())
                    .then(|| Text(para).style(style(15., 440, c.mid).line_height_ratio(1.55))),
                link_node,
            )));
        }
        if markup.contains("class=\"source-grid\"") {
            let cards = markup
                .split("</figure>")
                .filter_map(|item| self.figure_card(item))
                .collect::<Vec<_>>();
            if !cards.is_empty() {
                return any(node(
                    TypedStyle::new()
                        .display_grid()
                        .grid_cols(grid_repeat(2))
                        .gap(22.)
                        .width_pct(100.)
                        .margin_y(14.)
                        .at_with(MediaQuery::max_width(750), |m| m.grid_cols(grid_repeat(1))),
                )
                .children(cards));
            }
        }
        let parts: Vec<Node> = markup
            .split("</figure>")
            .filter_map(|item| self.figure_card(item))
            .collect();
        if parts.is_empty() {
            AnyView::empty()
        } else {
            any(node(col(14.).width_pct(100.)).children(parts))
        }
    }
}

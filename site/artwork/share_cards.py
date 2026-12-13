#!/usr/bin/env python3
"""Generate the 1200x630 OpenGraph share cards in site/media/share/*.jpg via headless Chrome."""

import argparse
import base64
import html
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ARTWORK_DIR = Path(__file__).resolve().parent
SITE_DIR = ARTWORK_DIR.parent
MEDIA_DIR = SITE_DIR / "media"
OUT_DIR = MEDIA_DIR / "share"

DEFAULT_CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"

# Panel gradients, patterns, and artwork placement matching site/styles/covers.css & projects.css
CARD_STYLES: dict[str, dict[str, str]] = {
    "nativeview": {
        "panel": "linear-gradient(112deg, #eef3ff 4%, #e0e9ff 42%, #b5cbff 100%)",
        "pattern": (
            "background-image: linear-gradient(to right, #4569e61d 1px, transparent 1px),"
            " linear-gradient(to bottom, #4569e61d 1px, transparent 1px);"
            " background-size: 35px 35px;"
            " mask-image: linear-gradient(105deg, transparent 11%, #000 85%);"
            " transform: rotate(-24deg) skew(11deg) scale(1.32);"
        ),
        "img": (
            "width: 82%; left: 50%; top: 52%; transform: translate(-50%, -50%);"
            " filter: drop-shadow(4px 23px 17px #2339984a);"
        ),
    },
    "tenorm": {
        "panel": "linear-gradient(114deg, #ffebdc, #ffceb0)",
        "pattern": (
            "background: repeating-linear-gradient(45deg, transparent 0 8px, #ec764018 8px 9px);"
            " mask-image: linear-gradient(145deg, transparent 40%, #000 100%);"
        ),
        "img": (
            "width: 96%; left: 54%; top: 61%; transform: translate(-50%, -50%);"
            " filter: drop-shadow(-12px 22px 18px #af401229);"
        ),
    },
    "myrodex": {
        "panel": "linear-gradient(135deg, #23113f 10%, #421283 58%, #812bfc 109%)",
        "pattern": (
            "background-image: radial-gradient(#fff5 0.9px, transparent 1.1px);"
            " background-size: 14px 14px;"
            " mask-image: linear-gradient(145deg, transparent 20%, #000 100%);"
        ),
        "img": (
            "width: 92%; left: 50%; top: 38%; transform: translate(-50%, -50%) rotate(1deg);"
            " filter: drop-shadow(-8px 16px 15px #1e043f99);"
        ),
    },
    "respond": {
        "panel": "linear-gradient(140deg, #fff1bc, #ffcc48)",
        "pattern": (
            "background: repeating-radial-gradient(circle at 75% 70%, transparent 0 19px, #eb8a1b40 19px 20px);"
            " mask-image: linear-gradient(165deg, transparent 28%, #000 83%);"
        ),
        "img": (
            "width: 86%; left: 50%; top: 52%; transform: translate(-50%, -50%);"
            " filter: drop-shadow(2px 16px 13px #9053074a);"
        ),
    },
    "spacebar": {
        "panel": "linear-gradient(135deg, #ebe9ff, #c4bfff)",
        "pattern": (
            "background: radial-gradient(#6249fa36 1.2px, transparent 1.4px);"
            " background-size: 18px 18px;"
            " mask-image: linear-gradient(155deg, transparent 20%, #000);"
        ),
        "img": (
            "width: 90%; left: 50%; top: 53%; transform: translate(-50%, -50%) rotate(-1deg);"
            " filter: drop-shadow(1px 18px 14px #493abb44);"
        ),
    },
    "pi-harness": {
        "panel": "linear-gradient(130deg, #17182c, #372448)",
        "pattern": (
            "background: radial-gradient(#ffce9145 1px, transparent 1.1px) center/14px 14px;"
            " mask-image: linear-gradient(133deg, transparent 3%, #000 85%);"
        ),
        "img": (
            "width: 82%; left: 50%; top: 51%; transform: translate(-50%, -50%);"
            " filter: drop-shadow(0 18px 18px #0a081788);"
        ),
    },
    "birthday-problem": {
        "panel": "linear-gradient(135deg, #fff1db, #ffb4a1)",
        "pattern": "background: radial-gradient(#d1422238 1.3px, transparent 1.4px) center/18px 18px;",
        "img": (
            "width: 84%; left: 50%; top: 51%; transform: translate(-50%, -50%);"
            " filter: drop-shadow(0 16px 16px #9c2b122e);"
        ),
    },
}

ALL_CARDS = ["home", *CARD_STYLES.keys(), "schulsystem"]


def data_uri(path: Path, mime: str) -> str:
    encoded = base64.b64encode(path.read_bytes()).decode("ascii")
    return f"data:{mime};base64,{encoded}"


def find_chrome(override: str | None) -> str:
    if override:
        return override
    if os.path.exists(DEFAULT_CHROME):
        return DEFAULT_CHROME
    for candidate in ("google-chrome", "chromium", "chromium-browser"):
        found = shutil.which(candidate)
        if found:
            return found
    sys.exit(
        f"Chrome not found at {DEFAULT_CHROME} or on PATH. Pass --chrome /path/to/chrome."
    )


def base_css(font_uri: str) -> str:
    return f"""
@font-face {{
  font-family: "Geist";
  src: url("{font_uri}") format("woff2");
  font-weight: 100 900;
  font-display: block;
}}
* {{ box-sizing: border-box; margin: 0; padding: 0; }}
html, body {{
  width: 1200px;
  height: 630px;
  overflow: hidden;
  background: #ffffff;
  color: #141826;
  font-family: "Geist", -apple-system, BlinkMacSystemFont, sans-serif;
  -webkit-font-smoothing: antialiased;
}}
.card {{
  width: 1200px;
  height: 630px;
  padding: 56px 64px;
  display: flex;
  justify-content: space-between;
  align-items: stretch;
  gap: 48px;
  background: #ffffff;
}}
.left {{
  flex: 1 1 auto;
  min-width: 0;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  padding: 8px 0;
}}
.brand {{
  display: flex;
  align-items: center;
  gap: 14px;
  font-size: 26px;
  font-weight: 580;
  letter-spacing: -0.025em;
  color: #141826;
}}
.brand img {{
  width: 34px;
  height: 34px;
  display: block;
}}
.author {{
  display: flex;
  align-items: center;
  gap: 14px;
  font-size: 23px;
  font-weight: 470;
  letter-spacing: -0.015em;
  color: #4f5568;
}}
.author img {{
  width: 46px;
  height: 46px;
  border-radius: 999px;
  object-fit: cover;
  display: block;
}}
"""


def render_home_html(font_uri: str, mark_uri: str, portrait_uri: str) -> str:
    return f"""<!doctype html>
<html><head><meta charset="utf-8"><style>
{base_css(font_uri)}
.hero-title {{
  font-size: 86px;
  font-weight: 640;
  letter-spacing: -0.048em;
  line-height: 1.02;
  color: #141826;
}}
.hero-title .dot {{ color: #3158ff; }}
.hero-sub {{
  margin-top: 22px;
  font-size: 31px;
  font-weight: 430;
  letter-spacing: -0.022em;
  color: #3d4354;
}}
.projects {{
  display: flex;
  align-items: center;
  gap: 18px;
  font-size: 22px;
  font-weight: 460;
  letter-spacing: -0.015em;
  color: #4f5568;
}}
.projects .sep {{ color: #9ea4b5; }}
.portrait-stage {{
  position: relative;
  width: 410px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}}
.portrait-wrap {{
  position: relative;
  width: 320px;
  height: 320px;
}}
.plate {{
  position: absolute;
  inset: 0;
  border-radius: 34px;
  background: linear-gradient(135deg, #ffba42, #ff6a2b);
  transform: rotate(-10deg) translate(-10px, 12px);
}}
.frame {{
  position: relative;
  width: 100%;
  height: 100%;
  border-radius: 34px;
  border: 10px solid #ffffff;
  overflow: hidden;
  box-shadow: 0 24px 50px -18px rgba(17, 23, 46, 0.24);
  transform: rotate(3deg);
}}
.frame img {{
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}}
.burst {{
  position: absolute;
  top: 44px;
  right: -12px;
  width: 68px;
  height: 68px;
}}
</style></head>
<body>
<div class="card">
  <div class="left">
    <div class="brand"><img src="{mark_uri}" alt=""><span>samuelscheit.com</span></div>
    <div>
      <h1 class="hero-title">Samuel Scheit<span class="dot">.</span></h1>
      <p class="hero-sub">Software engineer and founder</p>
    </div>
    <div class="projects">
      <span>Tenorm</span><span class="sep">/</span>
      <span>Myrodex</span><span class="sep">/</span>
      <span>NativeView</span>
    </div>
  </div>
  <div class="portrait-stage">
    <svg class="burst" viewBox="0 0 64 64" fill="none">
      <g stroke="#3158ff" stroke-width="5.5" stroke-linecap="round">
        <path d="M10 26L14 6"/>
        <path d="M25 32L44 16"/>
        <path d="M34 48L56 44"/>
      </g>
    </svg>
    <div class="portrait-wrap">
      <div class="plate"></div>
      <div class="frame"><img src="{portrait_uri}" alt=""></div>
    </div>
  </div>
</div>
</body></html>"""


def render_story_html(
    font_uri: str,
    mark_uri: str,
    avatar_uri: str,
    label: str,
    title: str,
    slug: str,
    art_uri: str,
) -> str:
    spec = CARD_STYLES[slug]
    return f"""<!doctype html>
<html><head><meta charset="utf-8"><style>
{base_css(font_uri)}
.story-title {{
  font-size: 68px;
  font-weight: 630;
  letter-spacing: -0.045em;
  line-height: 1.07;
  color: #141826;
  max-width: 13.5ch;
  text-wrap: balance;
}}
.panel {{
  position: relative;
  width: 454px;
  border-radius: 30px;
  overflow: hidden;
  flex-shrink: 0;
  background: {spec["panel"]};
}}
.pattern {{
  position: absolute;
  inset: 0;
  {spec["pattern"]}
}}
.panel img {{
  position: absolute;
  height: auto;
  max-width: none;
  {spec["img"]}
}}
</style></head>
<body>
<div class="card">
  <div class="left">
    <div class="brand"><img src="{mark_uri}" alt=""><span>{html.escape(label)}</span></div>
    <h1 class="story-title">{html.escape(title)}</h1>
    <div class="author"><img src="{avatar_uri}" alt=""><span>Samuel Scheit</span></div>
  </div>
  <div class="panel">
    <div class="pattern"></div>
    <img src="{art_uri}" alt="">
  </div>
</div>
</body></html>"""


def render_schulsystem_html(
    font_uri: str, mark_uri: str, avatar_uri: str, page1_uri: str, page2_uri: str
) -> str:
    return f"""<!doctype html>
<html><head><meta charset="utf-8"><style>
{base_css(font_uri)}
.story-title {{
  font-size: 72px;
  font-weight: 630;
  letter-spacing: -0.045em;
  line-height: 1.06;
  color: #141826;
  max-width: 11.5ch;
}}
.panel {{
  position: relative;
  width: 454px;
  border-radius: 30px;
  overflow: hidden;
  flex-shrink: 0;
  background: linear-gradient(135deg, #f3cd7a, #f38a4b);
}}
.spread {{
  position: absolute;
  inset: 0;
}}
.page {{
  position: absolute;
  width: 310px;
  border-radius: 8px;
  box-shadow: 0 22px 44px -14px rgba(56, 26, 6, 0.35);
  background: #ffffff;
  display: block;
}}
.page-1 {{
  left: -6px;
  top: 74px;
  transform: rotate(-10deg);
}}
.page-2 {{
  right: -12px;
  top: 102px;
  transform: rotate(10deg);
}}
</style></head>
<body>
<div class="card">
  <div class="left">
    <div class="brand"><img src="{mark_uri}" alt=""><span>Abizeitung 2022</span></div>
    <h1 class="story-title">Eine Abrechnung mit dem Schulsystem</h1>
    <div class="author"><img src="{avatar_uri}" alt=""><span>Samuel Scheit</span></div>
  </div>
  <div class="panel">
    <div class="spread">
      <img class="page page-1" src="{page1_uri}" alt="">
      <img class="page page-2" src="{page2_uri}" alt="">
    </div>
  </div>
</div>
</body></html>"""


def png_to_jpg(png: Path, jpg: Path, quality: int) -> None:
    magick = shutil.which("magick")
    if magick:
        subprocess.run(
            [magick, str(png), "-quality", str(quality), str(jpg)],
            check=True,
        )
        return
    sips = shutil.which("sips")
    if sips:
        subprocess.run(
            [
                sips,
                "-s",
                "format",
                "jpeg",
                "-s",
                "formatOptions",
                str(quality),
                str(png),
                "--out",
                str(jpg),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
        )
        return
    sys.exit("Neither `magick` nor `sips` is available to encode JPEG files.")


def render_card(
    chrome: str,
    html_text: str,
    dest_jpg: Path,
    quality: int,
    tmp_dir: Path,
) -> None:
    html_path = tmp_dir / f"{dest_jpg.stem}.html"
    png_path = tmp_dir / f"{dest_jpg.stem}.png"
    html_path.write_text(html_text, encoding="utf-8")
    subprocess.run(
        [
            chrome,
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--window-size=1200,630",
            f"--screenshot={png_path}",
            html_path.as_uri(),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    png_to_jpg(png_path, dest_jpg, quality)
    print(f"Wrote {dest_jpg}")


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Generate 1200x630 OpenGraph share cards in site/media/share/."
    )
    parser.add_argument(
        "cards",
        nargs="*",
        help=f"Optional subset of cards (default: all). Choices: {', '.join(ALL_CARDS)}",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=OUT_DIR,
        help=f"Output directory for JPEG files (default: {OUT_DIR}).",
    )
    parser.add_argument(
        "--quality",
        type=int,
        default=90,
        help="JPEG encoding quality (default: 90).",
    )
    parser.add_argument(
        "--chrome",
        help=f"Path to Chrome/Chromium executable (default: {DEFAULT_CHROME}).",
    )
    args = parser.parse_args()

    selected = args.cards or list(ALL_CARDS)
    for name in selected:
        if name not in ALL_CARDS:
            sys.exit(f"Unknown card {name!r}. Valid cards: {', '.join(ALL_CARDS)}")

    chrome = find_chrome(args.chrome)
    stories = {
        entry["slug"]: entry
        for entry in json.loads((SITE_DIR / "data" / "stories.json").read_text("utf-8"))
    }
    font_uri = data_uri(SITE_DIR / "fonts" / "geist.woff2", "font/woff2")
    mark_uri = data_uri(MEDIA_DIR / "brand" / "personal.svg", "image/svg+xml")
    portrait_uri = data_uri(MEDIA_DIR / "photo" / "samuel-scheit.webp", "image/webp")
    avatar_uri = data_uri(MEDIA_DIR / "photo" / "samuel-small.webp", "image/webp")

    args.out_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="share-cards-") as tmp:
        tmp_dir = Path(tmp)
        for name in selected:
            if name == "home":
                doc = render_home_html(font_uri, mark_uri, portrait_uri)
            elif name == "schulsystem":
                pdftoppm = shutil.which("pdftoppm")
                if not pdftoppm:
                    sys.exit("pdftoppm is required for schulsystem.jpg (`brew install poppler`).")
                prefix = tmp_dir / "schulsystem-page"
                subprocess.run(
                    [
                        pdftoppm,
                        "-png",
                        "-r",
                        "150",
                        str(MEDIA_DIR / "schulsystem-2022.pdf"),
                        str(prefix),
                    ],
                    check=True,
                )
                p1 = data_uri(tmp_dir / "schulsystem-page-1.png", "image/png")
                p2 = data_uri(tmp_dir / "schulsystem-page-2.png", "image/png")
                doc = render_schulsystem_html(font_uri, mark_uri, avatar_uri, p1, p2)
            else:
                story = stories[name]
                art_uri = data_uri(MEDIA_DIR / "art" / f"{name}.webp", "image/webp")
                doc = render_story_html(
                    font_uri,
                    mark_uri,
                    avatar_uri,
                    story["name"],
                    story["title"],
                    name,
                    art_uri,
                )
            render_card(chrome, doc, args.out_dir / f"{name}.jpg", args.quality, tmp_dir)


if __name__ == "__main__":
    main()

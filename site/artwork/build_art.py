#!/usr/bin/env python3
"""Render the 3D project covers with Blender and export transparent WebPs to site/media/art/."""

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

ARTWORK_DIR = Path(__file__).resolve().parent
SITE_DIR = ARTWORK_DIR.parent
OUT_DIR = SITE_DIR / "media" / "art"
COVERS_SCRIPT = ARTWORK_DIR / "covers.py"

# (blender_arg, output_slug, canonical_size)
COVERS = [
    ("native", "nativeview", 1080),
    ("tenorm", "tenorm", 1080),
    ("myro", "myrodex", 1080),
    ("respond", "respond", 1080),
    ("space", "spacebar", 1080),
    ("pi", "pi-harness", 810),
    ("birthday", "birthday-problem", 810),
    ("badge", "myrodex-badge", 1160),
    ("badge-back", "myrodex-badge-back", 1160),
    # Interactive split parts (cropped tightly to alpha bounds by covers.py)
    ("space-top-bases", "space-top-bases", 1080),
    ("space-esc", "space-esc", 1080),
    ("space-dots", "space-dots", 1080),
    ("space-arrow", "space-arrow", 1080),
    ("space-bar-base", "space-bar-base", 1080),
    ("space-bar", "space-bar", 1080),
    ("space-cat", "space-cat", 1080),
    ("space-cat-blink", "space-cat-blink", 1080),
    ("space-cat-perk", "space-cat-perk", 1080),
    ("nv-bottom", "nv-bottom", 1080),
    ("nv-mid", "nv-mid", 1080),
    ("nv-top-deck", "nv-top-deck", 1080),
    ("nv-blk-0", "nv-blk-0", 1080),
    ("nv-blk-1", "nv-blk-1", 1080),
    ("nv-blk-2", "nv-blk-2", 1080),
    ("nv-blk-3", "nv-blk-3", 1080),
    ("nv-blk-4", "nv-blk-4", 1080),
    ("nv-blk-5", "nv-blk-5", 1080),
    ("respond-body-well", "respond-body-well", 1080),
    ("respond-teardrop", "respond-teardrop", 1080),
    ("respond-badge", "respond-badge", 1080),
    ("tenorm-base", "tenorm-base", 1080),
    ("tenorm-drum-1", "tenorm-drum-1", 1080),
    ("tenorm-drum-2", "tenorm-drum-2", 1080),
    ("tenorm-drum-3", "tenorm-drum-3", 1080),
    ("tenorm-capital", "tenorm-capital", 1080),
]

DEFAULT_BLENDER = "/Applications/Blender.app/Contents/MacOS/Blender"


def find_blender(override: str | None) -> str:
    if override:
        return override
    if os.path.exists(DEFAULT_BLENDER):
        return DEFAULT_BLENDER
    found = shutil.which("blender")
    if found:
        return found
    sys.exit(
        f"Blender not found at {DEFAULT_BLENDER} or on PATH. Pass --blender /path/to/blender."
    )


def find_cwebp() -> str:
    found = shutil.which("cwebp")
    if not found:
        sys.exit("cwebp not found on PATH (install with `brew install webp`).")
    return found


def resolve_selection(names: list[str]) -> list[tuple[str, str, int]]:
    if not names:
        return list(COVERS)
    by_key = {}
    for item in COVERS:
        by_key[item[0]] = item
        by_key[item[1]] = item
    selected = []
    seen = set()
    for name in names:
        if name not in by_key:
            valid = ", ".join(slug for _, slug, _ in COVERS)
            sys.exit(f"Unknown cover {name!r}. Valid covers: {valid}")
        item = by_key[name]
        if item[1] not in seen:
            seen.add(item[1])
            selected.append(item)
    return selected


def run(cmd: list[str], dry_run: bool) -> None:
    print("+", " ".join(cmd), flush=True)
    if not dry_run:
        subprocess.run(cmd, check=True)


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Render Blender 3D covers and export WebP files into site/media/art/."
    )
    parser.add_argument(
        "covers",
        nargs="*",
        help="Optional subset of covers (slug or Blender key, e.g. tenorm pi-harness).",
    )
    parser.add_argument(
        "--size",
        type=int,
        help="Override pixel dimensions for all selected covers (default: 1080 for main, 810 for pi/birthday).",
    )
    parser.add_argument(
        "--quality",
        type=int,
        default=91,
        help="WebP encoding quality (default: 91).",
    )
    parser.add_argument(
        "--blender",
        help=f"Path to Blender executable (default: {DEFAULT_BLENDER}).",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=OUT_DIR,
        help=f"Output directory for WebP files (default: {OUT_DIR}).",
    )
    parser.add_argument(
        "--from-png",
        action="store_true",
        help="Skip Blender and convert existing PNGs in site/artwork/ to WebP.",
    )
    parser.add_argument(
        "--keep-png",
        action="store_true",
        help="Keep intermediate PNG files in site/artwork/ after WebP conversion.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Print commands without executing them.",
    )
    args = parser.parse_args()

    selected = resolve_selection(args.covers)
    cwebp = find_cwebp() if not args.dry_run else (shutil.which("cwebp") or "cwebp")

    # Group Blender invocations by pixel size so each size runs in a single Blender process.
    by_size: dict[int, list[tuple[str, str]]] = {}
    for key, slug, default_size in selected:
        size = args.size or default_size
        by_size.setdefault(size, []).append((key, slug))

    if not args.from_png:
        blender = (
            find_blender(args.blender)
            if not args.dry_run
            else (args.blender or DEFAULT_BLENDER)
        )
        for size, items in by_size.items():
            cmd = [
                blender,
                "--background",
                "--factory-startup",
                "--python-exit-code",
                "1",
                "--python",
                str(COVERS_SCRIPT),
                "--",
                str(size),
                *[key for key, _ in items],
            ]
            run(cmd, args.dry_run)

    if not args.dry_run:
        args.out_dir.mkdir(parents=True, exist_ok=True)

    for size, items in by_size.items():
        for key, slug in items:
            png = ARTWORK_DIR / f"{key}-{size}.png"
            webp = args.out_dir / f"{slug}.webp"
            if not args.dry_run and not png.exists():
                sys.exit(f"Expected rendered PNG at {png}")
            run(
                [cwebp, "-q", str(args.quality), "-m", "6", str(png), "-o", str(webp)],
                args.dry_run,
            )
            if not args.keep_png and not args.from_png and not args.dry_run:
                png.unlink(missing_ok=True)


if __name__ == "__main__":
    main()

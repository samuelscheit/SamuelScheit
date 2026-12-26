# Project artwork and share cards

The portfolio serves finished, transparent WebP illustrations in `../media/art/` and 1200×630 OpenGraph share cards in `../media/share/`. The scripts in this directory regenerate them on demand.

## 3D project covers (`build_art.py` + `covers.py`)

`covers.py` builds the seven 3D illustrations (`nativeview`, `tenorm`, `myrodex`, `respond`, `spacebar`, `pi-harness`, `birthday-problem`) in Blender from procedural geometry, lighting, materials, and typography. `build_art.py` invokes Blender at the canonical sizes (`1080` for the five main covers, `810` for `pi-harness` and `birthday-problem`) and converts the PNGs to WebP (quality 91) in `../media/art/`.

Requires Blender 5.2 (macOS supplemental fonts: Georgia Bold, Arial Bold, Arial Black, Andale Mono) and `cwebp` (`brew install webp`):

```sh
# Regenerate every illustration into site/media/art/
python3 site/artwork/build_art.py

# Regenerate a subset or a fast preview
python3 site/artwork/build_art.py tenorm pi-harness
python3 site/artwork/build_art.py --size 360 --keep-png tenorm
```

The Myrodex card hangs a loose badge on a simulated strap ([lanyard](../src/native/lanyard)). `badge` and `badge-back` render its two sides from the same model as the cover, seen straight from the front.

You can also invoke Blender directly:

```sh
/Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup --python-exit-code 1 --python covers.py -- 1080 native tenorm myro respond space
/Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup --python-exit-code 1 --python covers.py -- 810 pi birthday
```

NativeView’s tile pattern follows the [original brand geometry](https://github.com/nativeview/nativeview/tree/main/docs/brand). The curves in `myrodex.json`, `respond.json`, and `spacebar.json` come from the project artwork and the [official Spacebar logomark](https://github.com/spacebarchat/spacebarchat/tree/master/branding). The badge represents the project and has no access function.

## OpenGraph share cards (`share_cards.py`)

`share_cards.py` renders all nine 1200×630 share cards (`home`, `nativeview`, `tenorm`, `myrodex`, `respond`, `spacebar`, `pi-harness`, `birthday-problem`, `schulsystem`) into `../media/share/*.jpg` using `../data/stories.json`, `../fonts/geist.woff2`, `../media/art/*.webp`, and `../media/schulsystem-2022.pdf`.

Requires Google Chrome/Chromium, ImageMagick (`magick`, or macOS `sips`), and `pdftoppm` (`brew install poppler`, for `schulsystem.jpg`):

```sh
# Regenerate all share cards into site/media/share/
python3 site/artwork/share_cards.py

# Regenerate a single card
python3 site/artwork/share_cards.py home tenorm
```

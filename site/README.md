# Samuel Scheit

The website and native apps use one Rust library. The [route table](src/screen/mod.rs) selects the same articles, projects, links, examples and activity data on every host. [NativeView](https://github.com/nativeview/nativeview) renders public HTML at build time and mounts native controls on desktop and mobile. The engine is pinned in [vendor/nativeview](../vendor/nativeview).

## Start here

Run commands from the repository root with rustup installed. The [toolchain file](../rust-toolchain.toml) selects Rust and the WebAssembly target. The publishing tool builds the browser module and generates matching wasm-bindgen bindings itself.

```sh
git submodule update --init --depth 1 vendor/nativeview
cargo run --locked -p scheit -- build --both
```

Open [the portable homepage](preview/index.html), [Activity](preview/about/stats/index.html) or the [linked SVG](preview/profile.svg) directly. Move the entire preview folder together. To build just the hosting directory, use `build`. Use `build --portable` for the portable site and GitHub profile.

| Output | Contents |
| --- | --- |
| [site/dist](dist) | Hosted HTML with root-relative links, content-versioned assets and a separate streaming WASM bundle |
| [site/preview](preview) | Local links, embedded fonts and the same WASM bytes loaded from a generated script so double-clicking works |
| [README.md](../README.md) & [profile](../profile) | The repository’s GitHub profile README, activity report, clickable homepage and self-contained SVGs for light, dark and narrow displays |
| [target/nv-apps/portfolio](../target/nv-apps/portfolio) | Platform packages created by the NativeView CLI |

The Pages workflow publishes only [site/dist](dist) on a push to main or manual dispatch. Building a preview leaves the live site alone and regenerates the repository’s profile README and [profile](../profile) assets. The calendar, private notes and local usage databases have separate scopes. Only the reviewed public aggregates are included in a web build.

## Native builds

Build the CLI from the same commit the app uses. NativeView runs the Rust, CMake and platform packaging steps. Apple builds require Xcode and Ninja. Android builds require a JDK, Android SDK and NDK with the Rust Android target. The default Android shell uses platform views.

```sh
(cd vendor/nativeview && cargo build --locked -p nativeview-cli --bin nv)
vendor/nativeview/target/debug/nv build site --sdk-root vendor/nativeview -t macos --release
vendor/nativeview/target/debug/nv build site --sdk-root vendor/nativeview -t ios-sim
vendor/nativeview/target/debug/nv build site --sdk-root vendor/nativeview -t ios --xcode-only
vendor/nativeview/target/debug/nv build site --sdk-root vendor/nativeview -t android --release
```

Use `rustup target add aarch64-apple-ios-sim aarch64-apple-ios` for Apple mobile targets and `rustup target add aarch64-linux-android` for the arm64 APK. Set `ANDROID_HOME` to your SDK directory and `JAVA_HOME` to your JDK before the Android build. Choose signing identities for distribution separately. An Xcode project alone does not install an app on an iPhone.

[lib.rs](src/lib.rs) exports the NVE app to native hosts when the default `native` feature is active (while web and browser WASM builds opt out of native dependencies). The [manifest](nativeview.toml) registers the `scheit` URL scheme. For example, `scheit://projects/tenorm/` and `scheit://about/stats/` open public routes. Markdown, brand assets, illustrations, the election data and the three demo videos travel with the app. A clip gets a temporary file only while its native player is in use. Every native build embeds the latest checked-in public snapshot.

## Private Inbox

Open **Inbox** in the native navigation. Choose **+ New**, select **Quick note**, **Project idea** or **Journal draft**, and write. The title is optional. **Save locally** stores the entry on this device. **Review text** saves it and displays the exact Markdown. Only saved drafts survive quitting.

Use **Approve this version** to unlock **Copy Markdown** and **Export .md**. An edit that changes the saved text, title or kind creates a fresh revision that needs review. The mobile app offers the system share sheet. Desktop exports go to `Samuel Scheit Exports` inside Downloads. Nothing is sent or published automatically. A file already exported remains independent of the draft.

The [inbox](src/native/inbox) uses NativeView’s local key-value store under the app data directory in `com.samuelscheit.portfolio/inbox.nv-wal`. It is local storage, with no cross-device sync or additional application-level encryption. The Inbox is compiled only for native builds. The publisher does not read it, the private notebook folder or research notes. To make a reviewed piece public, add the approved Markdown to the relevant collection and its index.

## Editing the public site

- [Projects](data/projects.json) holds the curated catalog. The first pair on the homepage is Tenorm and Myrodex. [Project stories](data/stories.json) supplies role, time period, category and references for [the write-ups](content/stories). [Posts](data/posts.json) indexes the [other articles](content/posts). A Markdown file alone does not create a public page.
- Edit the hero in [lib.rs](src/lib.rs) and the [About chapters](data/chapters.json) in plain Markdown. [Page composition](src/screen/mod.rs) also drives the writing lists and navigation. [The build script](build.rs) embeds only indexed articles and checks the brand and media paths.
- The [shared article parser](src/article/mod.rs) extracts headings and dated experiment entries. The [examples](src/demos/mod.rs) supply the same calculations and measured values to the web and native controls. Use `<!-- demo:birthday -->` or `<!-- video:comparison -->` inside a reviewed article. New example names need implementations on both hosts.
- [Project art](artwork/README.md) includes the original Blender source. Ready-made assets are bundled in [media](media). The site build needs no Blender or Python installation. The German school essay includes its 2022 context, an introduction and the original yearbook PDF. The [birthday paper](https://github.com/samuelscheit/birthday-problem/blob/main/geburtstagsparadoxon.pdf) is hosted on GitHub.
- On some days the site does something else: [occasion](src/native/occasion) has the calendar, the rocket for New Year’s Eve and the lead pouring for New Year’s Day. Add `?date=2027-01-01` to the address of the homepage to see it as on that day. The lead is drawn by [one shader](shaders/lead.wesl) on every host, and a figure is [a list of strokes](src/native/occasion/lead/figures.rs).
- [The CSS](styles) controls the document layout. [NVE web views](src/web) mount semantic nodes through the web backend, including app stylesheet classes. [Rust browser code](src/browser) handles progressive enhancements. The static document includes the articles, all contribution links and the initial charts even when scripting is disabled.
- The [RSS feed](preview/feed.xml) includes stories and posts. The [sitemap](preview/sitemap.xml) includes public routes. The generated 404 page and Discord verification file are packaged alongside them.

## GitHub and activity data

```sh
cargo run --locked --release -p scheit -- refresh --check
cargo run --locked --release -p scheit -- refresh --github-only
cargo run --locked --release -p scheit -- refresh --no-build
cargo run --locked --release -p scheit -- refresh
cargo run --locked --release -p scheit -- collect
cargo run --locked --release -p scheit -- activity --stdout
cargo run --locked --release -p scheit -- activity --wakatime "/path/to/wakatime-export.json"
cargo run --locked --release -p scheit -- live --open
```

**Collect** performs fast local-only intake (indexing changed AI logs, supplementing the WakaTime cache, and syncing Spotify `recently-played` into `~/.local/share/samuelscheit/activity/spotify.sqlite`) without modifying the repository or running a site build. **Refresh** uses the authenticated GitHub CLI. The check mode validates responses without writing files. The GitHub-only mode updates public facts and rebuilds the preview. `--no-build` updates data files and the GitHub profile without rebuilding the local portable site (used by `tools/scripts/activity-publish.sh` for weekly automated pushes to `main`). A full refresh also updates local activity when the source files are available. [The importer](../tools/src/github.rs) checks visibility and repository renames before replacing anything. Selected stars, primary language, archive status, authored pull-request counts and default-branch commit counts are refreshable. Editorial descriptions and project dates remain under manual control.

The homepage, About and GitHub profile show four activity figures and a link. The GitHub graphs live in [Activity](preview/about/stats/index.html#github-history) and the separate profile report. The initial measure counts private contributions of all types. Commits and all calendar activity are separate series. The current incomplete month is dashed and excluded from the peak. GitHub’s own calendar dates are used.

**Activity** reads local records and writes the reviewed schema to [activity.json](data/activity.json), then rebuilds the portable site. The stdout option prints the snapshot without replacing the public files. [The collector](../tools/src/activity) indexes active and archived Codex logs including Zstandard archives, Claude Code messages, and Pi and Antigravity turns. It counts advancing calls, separates new input and cache reads and writes, and excludes inherited fork prefixes and duplicated streaming events. Only projects with published write-ups and [explicit aliases](../tools/data/projects.json) receive breakdowns. Unmatched usage contributes to the overall figures.

WakaTime accepts `--wakatime`, the `WAKATIME_EXPORT` environment variable or an unambiguous export in Downloads. The importer streams the dump day by day. Time between adjacent heartbeats is credited to the preceding heartbeat within the configured timeout and the same Berlin day. The last event gets no extra time. An optional `WAKATIME_OAUTH_TOKEN` (or `~/.local/share/samuelscheit/activity/wakatime-token`) can supplement the export with complete daily summaries. Persistent WakaTime daily totals (with raw project/language/category names for dynamic re-attribution) live in `~/.local/share/samuelscheit/activity/wakatime.json` alongside `spotify.sqlite`; rebuildable AI log index caches live in `~/.cache/samuelscheit/activity-v2/`.

[Personal totals](data/personal-totals.json) are separate, dated aggregates. Exercise includes no paths, maps or individual sessions. Listening stays hidden until a verified year and minutes are added.

**Live** updates a generated site’s `activity-data.js` in the foreground. Ctrl+C stops it. The [macOS launcher](Live%20Stats.command) targets the Downloads copy when available. `--output` selects another generated folder, and `--once` runs a single refresh. Stopping the collector leaves the last timestamp visible. Hosted updates use the published snapshot. No background job, visitor tracking or web server is installed.

## GitHub profile

```sh
cargo run --locked -p scheit -- profile
```

The [exporter](../tools/src/profile) writes the repository’s [profile README](../README.md) and [profile](../profile) directory, including the standalone [profile.svg](../profile/profile.svg) and [activity.svg](../profile/activity.svg) with real SVG anchors. For the [profile README](../README.md), each clickable region has its own outer link so GitHub's image rendering keeps it usable. Its links point to the live site and its summary links to [the separate report](../profile/README.md). The hosted and portable homepage SVGs use the corresponding site routes.

## Checks

```sh
cargo fmt --check -p portfolio -p scheit
cargo test --locked -p portfolio
cargo test --locked -p portfolio --features web,native
cargo test --locked -p scheit
cargo clippy --locked -p portfolio --all-targets --no-deps -- -D warnings
cargo clippy --locked -p portfolio --no-default-features --features native-clip --all-targets --no-deps -- -D warnings
cargo clippy --locked -p portfolio --features web,native --all-targets --no-deps -- -D warnings
cargo clippy --locked -p scheit --all-targets --no-deps -- -D warnings
cargo clippy --locked -p portfolio --no-default-features --features browser --target wasm32-unknown-unknown --no-deps -- -D warnings
```

The tests cover native events, navigation, safe areas, input, sliders, public route generation, aggregate validation, the GitHub query ranges, deduplication, malformed data, incomplete imports, SVG links and approval by draft revision.

Geist and Geist Mono are bundled with the [Geist](fonts/geist-license.txt) and [Mono](fonts/mono-license.txt) licenses. The native app draws the text of the diagrams with them; `geist-symbols.woff2` and a small part of [Noto Sans](fonts/greek-license.txt) supply the arrows, Greek letters and raised characters that the two web files leave out. Supporting vectors include [Lucide](data/lucide-license.txt) and [Simple Icons](data/simple-icons-license.md). The slate portrait and project imagery come from Samuel’s supplied media, original illustrations and public project assets.

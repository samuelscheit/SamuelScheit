# Samuel Scheit · HTML portfolio

This is the public design branch for samuelscheit.com. It builds 19 pages, a 404 document, an RSS feed and a sitemap. The generated site runs as HTML, CSS and plain JavaScript with local fonts, project art and article media. The existing Next.js publishing workflow is unchanged while the copy is under review.

## Build and review

Use Node.js 24 or later. Run these commands from the site directory.

```sh
npm ci
npm test
npm run preview
```

Open [the portable homepage](preview/index.html) with a browser. This build uses relative links and embedded web fonts so it works from disk. Share the entire preview folder together. The normal hosting build is generated with `npm run build` in [dist](dist/). It uses root-relative paths and assumes an HTML index in each route directory.

## Editing the site

- [Public catalog](data/projects.json) holds the curated projects, client work and contributions. The project date is a human choice. It can predate the repository. The [GitHub links](data/github.mjs) point directly to Samuel’s authored pull requests and default-branch commits. A project with only commits gets a commit link.
- [Project pages and ordering](data/work.mjs) connects featured entries to their stories. The first pair is Tenorm and Myrodex. Each story has its own URL, author role, project period, estimated reading time and source or product links.
- [Project stories](content/stories) and [other writing](content/posts) are Markdown. The [writing index](data/posts.mjs), navigation, feed and sitemap use explicit lists. Adding a local draft file leaves published pages unchanged. The generator never reads the private notebook.
- [Interactive examples](templates/experiments.mjs) provide the initial HTML. Their [behavior](client/experiments.js) runs locally. The subtitle example illustrates two missed updates. The [pi-harness figures](templates/trials.mjs) use published trial results and a [separate dispatch replay](research/pi-harness.md). The [Tenorm case notes](research/tenorm-sources.md) distinguish the judgment and the model’s known gaps. Research notes stay out of both builds.
- The election comparison reads the original constituency records and party totals. The old article illustrations and Skia videos come from the parent repository. The public build copies only image and video assets from those folders, plus the Discord verification file.
- [Project illustrations](artwork/README.md) include their Blender source. The build uses ready-made WebP files and needs no graphics software. The sharing images live in [media/share](media/share).

## Refreshing facts

`npm run refresh` asks the locally authenticated GitHub CLI for repository visibility, archive state, primary language and selected star counts. For contributions, it also requests the counts of authored pull requests and default-branch commits. It rebuilds the preview after a successful refresh. It checks every requested repository before replacing the catalog. A rename or loss of public access requires reviewing the source link. The same refresh reads the GitHub contribution calendar and updates local activity when the configured sources are available. The calendar contains dates and contribution counts. Repository names, issues and commit messages never enter the calendar.

## Website SVG and GitHub profile

The site build renders a [linked SVG homepage](preview/profile.svg) next to the HTML homepage. The portable image links to local pages and the hosted version uses site paths. Each uses the same portrait, featured projects, activity summary, writing and contact information as the HTML version.

Run `npm run profile` to build the [GitHub profile package](github-profile/README.md) from the current snapshot. The portable build also regenerates it. The generator writes to `site/github-profile/` and leaves the repository’s root README alone.

- The package contains a ready-to-use README and a sibling `profile/` directory. They belong together at the root of the GitHub profile repository. All links point to existing public work or to pages within the package.
- [GitHub supports themed pictures](https://github.blog/developer-skills/github/how-to-make-your-images-in-markdown-on-github-adjust-for-dark-mode-and-light-mode/). Each project is its own linked SVG image. Writing and contact links are native README links. The stats row opens a separate [activity report](github-profile/profile/README.md) with light, dark and mobile graphs.
- The [standalone profile](github-profile/profile.svg) has native SVG links and opens its companion `profile/activity.svg` for details. Keep those two files together. When an SVG is used as an image, [its internal links are inactive](https://www.w3.org/TR/SVG/latest/conform.html#secure-animated-mode). A single image can have one outer link. The supplied README preserves individual destinations.
- Generated images contain no JavaScript or remote images. The artwork, portrait and licensed Geist font are embedded. The profile is a snapshot. Refreshing locally never changes the live GitHub profile.

## Activity

Both [Home](preview/index.html) and [About](preview/about/index.html) link to the [Activity page](preview/about/stats/index.html). Only that page displays the GitHub graphs. Articles with matching data have a collapsible breakdown. The normal build and tests need only Node and the saved public aggregates. The optional collector on Samuel’s Mac uses Python 3.14 or newer for compressed Codex histories.

Run these from the site directory to update the snapshot or start the foreground view.

```sh
npm run activity
npm run live
```

[Live Stats.command](Live%20Stats.command) opens the Downloads review copy on macOS and updates it while the terminal stays open. It falls back to the local preview. Ctrl+C stops it. A stopped collector leaves the last timestamp and totals visible. There is no scheduled job or web server. The updater atomically replaces just `activity-data.js` in the selected output. The browser reads it while the tab is visible and stops showing Live when a sample expires. Published static builds show the time of the last collection. Publishing newer totals requires publishing the updated aggregate with the website.

- The [collector](activity/collect.py) uses the WakaTime JSON export in Downloads or the file selected by `WAKATIME_EXPORT`. It also accepts `--wakatime` with an explicit path. New dumps replace the local time snapshot. A personal OAuth token in `WAKATIME_OAUTH_TOKEN` optionally supplements the export via [WakaTime summaries](https://wakatime.com/developers#summaries). The editor API key is for plugins.
- Gaps of at most the export’s timeout are credited to the preceding heartbeat, within one calendar day, with no trailing allowance. This approximates WakaTime and includes browsing and AI coding. Its own AI counters are excluded. The dashboard distinguishes partial coverage from a measured zero.
- [Local usage readers](activity/records.py) account for advancing Codex calls, Claude assistant messages, and Pi and Antigravity turns from Pi’s metrics store. Cache reads and writes are separate from new input, and reasoning is part of output. [Aggregation](activity/aggregate.py) deduplicates copied prefixes within fork families, duplicate Claude messages and Pi copies. The cache under `~/.cache/samuelscheit/activity-1/` stores normalized usage counts, hashed identities and the local time summary. Deleting it forces a full import.
- [Project aliases and labels](activity/labels.json) are explicit. Unknown work stays in overall totals. Calendar days use Europe/Berlin for AI and time, and GitHub’s own dates for contributions. Project rows cover matched records, which can be shorter than the life of a project.
- [Personal totals](data/personal-totals.json) are dated, owner-supplied figures, separate from the API integrations. Training uses the aggregate of Samuel’s personal training log through December 12, 2026. Individual activities, locations and routes are excluded. The optional listening entry accepts only a Wrapped year and minute count. It stays absent until supplied.
- [Public validation](activity/public.mjs) rejects unknown projects, invalid labels and unexpected fields before the site is built. Only public summaries reach the portable copy. Test the collector with `npm run test:activity`.

## GitHub history

The [history chart](preview/about/stats/index.html#github-history) uses monthly GitHub GraphQL counts. The [importer](data/history.mjs) requests only `totalCommitContributions` and `restrictedContributionsCount` from account creation to the current date. Private contributions cover multiple kinds of activity. The all-activity view uses the calendar’s daily counts. Each series stands on its own. No repository names or commit messages enter the history file.

The curve defaults to cumulative private contributions, inspired by [Commit History](https://commit-history.com/samuelscheit?metric=private). The dashed final segment shows actual month-to-date activity. Only complete months qualify for the busiest month. Counts can change when GitHub revises attribution, so `npm run refresh` refreshes all months, including the oldest ones.

## Asset provenance

The portrait is the supplied 2026 slate portrait. Brand and product assets come from Samuel’s projects, their public sites and their published GitHub social cards. Myrodex screenshots are product examples from its October 2026 changelog. The Tenorm initial is a site-specific monogram. The illustrative pass, column, chip, calendar, keycaps and app icons were modeled for this portfolio. Project and organization names belong to their respective owners.

Geist and Geist Mono are bundled with their [font](fonts/geist-license.txt) [licenses](fonts/mono-license.txt). Supporting icons include [Lucide](data/lucide-license.txt) and [Simple Icons](data/simple-icons-license.md). The German school essay has a December 2026 introduction, an edited transcript from 2022 and the original yearbook pages 68 and 69. The [2023 birthday problem paper](https://github.com/samuelscheit/birthday-problem/blob/main/geburtstagsparadoxon.pdf) is published on GitHub. Both builds link there.

This build ships no personal Studio data. The editorial workspace, account integrations and native apps are outside this public preview.

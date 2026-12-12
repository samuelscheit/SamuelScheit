# Samuel Scheit · HTML portfolio

This is the public design branch for samuelscheit.com. It builds 18 pages, a 404 document, an RSS feed and a sitemap. The generated site runs as HTML, CSS and plain JavaScript with local fonts, project art and article media. The existing Next.js publishing workflow is unchanged while the copy is under review.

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

`npm run refresh` asks the locally authenticated GitHub CLI for repository visibility, archive state, primary language and selected star counts. For contributions, it also requests the counts of authored pull requests and default-branch commits. It rebuilds the preview after a successful refresh. It checks every requested repository before replacing the catalog. A rename or loss of public access requires reviewing the source link. The import does not add repositories, replace descriptions or change the author’s links.

## Asset provenance

The portrait is the supplied 2026 slate portrait. Brand and product assets come from Samuel’s projects, their public sites and their published GitHub social cards. Myrodex screenshots are product examples from its October 2026 changelog. The Tenorm initial is a site-specific monogram. The illustrative pass, column, chip, calendar, keycaps and app icons were modeled for this portfolio. Project and organization names belong to their respective owners.

Geist and Geist Mono are bundled with their [font](fonts/geist-license.txt) [licenses](fonts/mono-license.txt). Supporting icons include [Lucide](data/lucide-license.txt) and [Simple Icons](data/simple-icons-license.md). The German school essay has a December 2026 introduction, an edited transcript from 2022 and the original yearbook pages 68 and 69. The [2023 birthday problem paper](https://github.com/samuelscheit/birthday-problem/blob/main/geburtstagsparadoxon.pdf) is published on GitHub. Both builds link there.

This build ships no personal Studio data. The editorial workspace, account integrations and native apps are outside this public preview.

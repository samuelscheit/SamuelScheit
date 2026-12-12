# Samuel Scheit · HTML portfolio

This is the public design branch for samuelscheit.com. It builds 17 pages, a 404 document, an RSS feed and a sitemap. The generated site runs as HTML, CSS and plain JavaScript with local fonts, project art and article media. The existing Next.js publishing workflow is unchanged while the copy is under review.

## Build and review

Use Node.js 24 or later. Run these commands from the site directory.

```sh
npm ci
npm test
npm run preview
```

Open [the portable homepage](preview/index.html) with a browser. This build uses relative links and embedded web fonts so it works from disk. Share the entire preview folder together. The normal hosting build is generated with `npm run build` in [dist](dist/). It uses root-relative paths and assumes an HTML index in each route directory.

## Editing the site

- [Public catalog](data/projects.json) holds the curated projects, client work and contributions. The project date is a human choice. It can predate the repository. An external destination can be a filtered contribution history, as with Baileys.
- [Project pages and ordering](data/work.mjs) connects featured entries to their stories. The first pair is Tenorm and Myrodex. Each story has its own URL, author role, project period, estimated reading time and source or product links.
- [Project stories](content/stories) and [other writing](content/posts) are Markdown. The build uses an explicit publishing list. New notes and private drafts never become pages by being put in a folder.
- [Interactive examples](templates/experiments.mjs) provide the initial HTML. Their [behavior](client/experiments.js) runs locally. The examples distinguish the measured 2024 list benchmark from simplified illustrations and sample match data.
- The election comparison reads the original constituency records and party totals. The old article illustrations and Skia videos come from the parent repository. The public build copies only image and video assets from those folders, plus the Discord verification file.
- [Project illustrations](artwork/README.md) include their Blender source. The build uses ready-made WebP files and needs no graphics software. The sharing images live in [media/share](media/share).

## Refreshing facts

`npm run refresh` asks the locally authenticated GitHub CLI for repository visibility, archive state, primary language and selected star counts, then rebuilds the preview. It checks every requested repository before replacing the catalog. A rename or loss of public access requires reviewing the source link. The import does not add repositories, replace descriptions or change the author’s links.

## Asset provenance

The portrait is the supplied 2026 slate portrait. Brand and product assets come from Samuel’s projects, their public sites and their published GitHub social cards. Myrodex screenshots are product examples from its October 2026 changelog. The Tenorm initial is a site-specific monogram. The illustrative pass, column, chip, calendar, keycaps and app icons were modeled for this portfolio. Project and organization names belong to their respective owners.

Geist and Geist Mono are bundled with their [font](fonts/geist-license.txt) [licenses](fonts/mono-license.txt). Supporting icons include [Lucide](data/lucide-license.txt) and [Simple Icons](data/simple-icons-license.md). The yearbook PDF contains just Samuel’s own article on pages 68 and 69.

This build ships no personal Studio data. The editorial workspace, account integrations and native apps are outside this public preview.

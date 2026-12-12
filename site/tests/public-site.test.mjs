import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "parse5";
import { catalog, featured, stories } from "../data/work.mjs";

const project = dirname(fileURLToPath(new URL("../build.mjs", import.meta.url)));
const read = (path) => readFileSync(path, "utf8");
const contributionURL = "https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit";
function inspect(file) {
	const errors = [];
	const document = parse(read(file), { onParseError: (e) => errors.push(e) });
	assert.deepEqual(errors, [], file + " should be valid HTML");
	const links = [],
		ids = new Set(),
		tags = {};
	function traverse(node) {
		if (node.tagName) {
			tags[node.tagName] = (tags[node.tagName] ?? 0) + 1;
			const attrs = Object.fromEntries(node.attrs.map((a) => [a.name, a.value]));
			if (attrs.id) {
				assert(!ids.has(attrs.id), "Duplicate ID " + attrs.id + " in " + file);
				ids.add(attrs.id);
			}
			if (node.tagName === "img") assert(Object.hasOwn(attrs, "alt"), "Image without alt text in " + file);
			if (attrs.target === "_blank") assert(attrs.rel?.includes("noopener"), "Missing isolation on external link");
			for (const attr of ["href", "src", "poster"]) {
				if (!Object.hasOwn(attrs, attr)) continue;
				const raw = attrs[attr];
				assert(raw && !raw.includes("undefined") && !raw.includes("[object Object]"), "Invalid URL " + raw);
				if (!raw.startsWith("data:")) links.push(raw);
			}
		}
		for (const c of node.childNodes || []) traverse(c);
	}
	traverse(document);
	assert.equal(tags.h1, 1, file + " has one headline");
	assert.equal(tags.main, 1, file + " has a main landmark");
	return { ids, links };
}

test("Featured projects, archive identity and public boundaries", () => {
	assert.deepEqual(
		featured.slice(0, 2).map((p) => p.name),
		["Tenorm", "Myrodex"],
	);
	assert.equal(catalog.length, new Set(catalog.map((p) => p.name)).size);
	assert.equal(catalog.filter((p) => p.name === "Baileys").at(0).route, contributionURL);
	assert.equal(catalog.find((p) => p.name === "Myrodex").kind, "Projects");
	assert.equal(catalog.find((p) => p.name === "Respond").year, 2021);
	for (const p of catalog) {
		assert(p.glyph || p.icon, p.name + " needs an icon");
		assert(p.route.startsWith("/") || p.route.startsWith("https://"), p.name + " needs an accessible destination");
	}
	for (const p of stories) {
		const file = join(project, "content/stories/" + p.story.slug + ".md");
		assert(read(file).split(/\s+/).length > 300, p.name + " needs a substantial write-up");
	}
});

for (const mode of ["preview", "dist"]) {
	test(mode + " has no dead internal destinations, private drafts or missing assets", () => {
		const dir = join(project, mode);
		const local = mode === "preview";
		execFileSync(process.execPath, ["build.mjs", ...(local ? ["--portable"] : [])], { cwd: project });
		const paths = readdirSync(dir, { recursive: true }).map((s) => s.replaceAll("\\", "/"));
		const all = paths.filter((s) => s.endsWith(".html"));
		const pages = new Map(all.map((p) => [p, inspect(join(dir, p))]));
		assert.equal(all.length, stories.length + 9);
		for (const [page, { links }] of pages) {
			const html = read(join(dir, page));
			assert(
				!/(?:local-seed|id="public-shell"|private\.studio|\/Users\/user\/|draftText|ACTIVITY_SNAPSHOT|<!-- demo:)/.test(html),
				"Leaked private state or an unexpanded template in " + page,
			);
			const social = html.match(/<meta property="og:image" content="https:\/\/samuelscheit\.com([^"]+)"/)?.[1];
			assert(social && existsSync(join(dir, social)), page + " has a valid sharing image");
			for (const url of links) {
				if (/^(?:https?:|mailto:)/.test(url)) continue;
				assert(!local || !url.startsWith("/"), page + " should work directly from disk " + url);
				const ref = new URL(url, "https://local.test/" + page);
				const path = decodeURIComponent(ref.pathname).slice(1) + (ref.pathname.endsWith("/") ? "index.html" : "");
				assert(existsSync(join(dir, path)), page + " missing file " + url);
				if (ref.hash && pages.has(path))
					assert(pages.get(path).ids.has(decodeURIComponent(ref.hash.slice(1))), page + " missing anchor " + url);
			}
		}
		for (const path of ["projects/index.html", "about/index.html", "projects/respond/index.html"]) {
			const refs = pages.get(path).links.filter((url) => url.includes("WhiskeySockets/Baileys"));
			assert(refs.length && refs.every((url) => url === contributionURL), path + " must link to the author history");
		}
		assert.equal((read(join(dir, "projects/index.html")).match(/data-project="/g) || []).length, catalog.length);
		assert(
			!paths.some((file) => /\.env|\.mdx$|\.json$|(?:^|\/)github\/timeline|\.DS_Store|gedanken|\.git\//i.test(file)),
			"unexpected files in web output",
		);
		const election = "blog/2025/bundestagswahl/index.html";
		const federal = pages
			.get(election)
			.links.filter((url) => url.includes("www.bundeswahlleiterin.de/bundestagswahlen/2025/ergebnisse/bund-99/land-"));
		assert.equal(federal.length, 2207);
		assert.equal(federal.filter((s) => /land-8\/wahlkreis-25[89]\.html$/.test(s)).length, 18);
		assert.equal(pages.get("blog/2024/react-native-skia-list/index.html").links.filter((link) => link.endsWith(".mp4")).length, 3);
		assert.equal((read(join(dir, "feed.xml")).match(/<item>/g) || []).length, stories.length + 4);
		assert.match(read(join(dir, "sitemap.xml")), /projects\/tenorm\//);
		assert.match(read(join(dir, "site.css")), local ? /data:font\/woff2/ : /fonts\/geist.woff2/);
	});
}

test("Updating facts preserves attribution, editorial fields and contribution URLs", async () => {
	const { mergeFacts, repository } = await import("../data/refresh.mjs");
	const row = {
		url: contributionURL,
		name: "Baileys",
		kind: "Contributions",
		year: 2023,
		tech: "TypeScript",
		desc: "Author-approved summary",
	};
	assert.deepEqual(repository(row), { owner: "WhiskeySockets", name: "Baileys" });
	const data = {
		nameWithOwner: "WhiskeySockets/Baileys",
		visibility: "PUBLIC",
		isPrivate: false,
		isArchived: false,
		primaryLanguage: { name: "JavaScript" },
		description: "unreviewed",
		url: "https://example.org",
	};
	assert.deepEqual(mergeFacts([row], { r0: data })[0], { ...row, tech: "JavaScript", archived: false });
	assert.equal(mergeFacts([{ url: "https://github.com.evil.example/org/project", name: "private" }], {})[0].name, "private");
	for (const entry of [
		undefined,
		{ ...data, isPrivate: true },
		{ ...data, visibility: "INTERNAL" },
		{ ...data, nameWithOwner: "elsewhere/elsewhere" },
	]) {
		assert.throws(() => mergeFacts([row], { r0: entry }));
	}
});

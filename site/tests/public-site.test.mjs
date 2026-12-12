import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "parse5";
import { catalog, featured, stories } from "../data/work.mjs";
import { posts, schoolPost } from "../data/posts.mjs";
import { repository, histories } from "../data/github.mjs";

const project = dirname(fileURLToPath(new URL("../build.mjs", import.meta.url)));
const read = (path) => readFileSync(path, "utf8");
const paperURL = "https://github.com/samuelscheit/birthday-problem/blob/main/geburtstagsparadoxon.pdf";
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
		assert.equal(all.length, stories.length + posts.length + 6);
		assert.equal((read(join(dir, "sitemap.xml")).match(/<loc>/g) || []).length, all.length - 1);
		for (const { path, title } of posts) {
			const key = path.slice(1) + "index.html";
			assert(pages.has(key), "Missing post " + title);
			assert(read(join(dir, key)).includes("<h1>" + title + "</h1>"));
		}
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
		for (const path of ["about/index.html", "projects/respond/index.html"]) {
			const refs = pages.get(path).links.filter((url) => url.includes("WhiskeySockets/Baileys"));
			assert(refs.length && refs.every((url) => url === contributionURL), path + " must link to the author history");
		}
		assert.equal((read(join(dir, "projects/index.html")).match(/data-project="/g) || []).length, catalog.length);
		assert(
			!paths.some((file) => /\.env|\.mdx$|\.json$|(?:^|\/)github\/timeline|\.DS_Store|gedanken|\.git\//i.test(file)),
			"unexpected files in web output",
		);
		const list = read(join(dir, "projects/index.html"));
		const archive = list.slice(
			list.indexOf('class="contribution-list"'),
			list.indexOf("</ul>", list.indexOf('class="contribution-list"')),
		);
		const contributed = catalog.filter((p) => p.kind === "Contributions");
		assert.equal((archive.match(/data-project="/g) || []).length, contributed.length);
		for (const p of contributed) {
			const anchor = new URL(p.url);
			const urls = pages.get("projects/index.html").links.filter((url) => url.startsWith(anchor.href + "/") || url === anchor.href);
			assert.deepEqual(
				new Set(urls),
				new Set(p.contributions.map((h) => h.href)),
				"Every contribution destination shows Samuel’s history for " + p.name,
			);
			for (const url of urls) {
				const u = new URL(url);
				assert(
					u.pathname === anchor.pathname + "/commits"
						? u.searchParams.get("author") === "samuelscheit"
						: u.pathname === anchor.pathname + "/pulls" && u.searchParams.get("q") === "is:pr author:samuelscheit",
					url,
				);
			}
			assert(p.commits + p.prs > 0);
		}
		const about = read(join(dir, "about/index.html")),
			home = read(join(dir, "index.html"));
		for (const path of ["index.html", "about/index.html"]) {
			const front = read(join(dir, path));
			assert(front.includes("about-metrics"));
			assert(!front.includes("history-curve") && !front.includes("data-history") && !front.includes("data-github"));
			assert(
				pages
					.get(path)
					.links.some(
						(url) =>
							new URL(url, "https://local.test/" + path).pathname === (local ? "/about/stats/index.html" : "/about/stats/"),
					),
			);
		}
		const stats = read(join(dir, "about/stats/index.html"));
		assert(stats.includes('id="github-history"') && stats.includes('data-plot="history"'));
		assert.match(stats, /data-stat-action="history" value="private" aria-pressed="true"/);
		assert.match(stats, /data-stat-action="view" value="cumulative" aria-pressed="true"/);
		const standalone = read(join(dir, "profile.svg"));
		assert(!standalone.includes("area-private") && !standalone.includes("area-commits"));
		for (const [, target] of standalone.matchAll(/<a href="([^"]+)"/g)) {
			if (/^(https:|mailto:)/.test(target)) continue;
			assert(!local || !target.startsWith("/"), "Portable SVG must use relative links");
			const ref = new URL(target, "https://local.test/profile.svg");
			const file = ref.pathname.slice(1) + (ref.pathname.endsWith("/") ? "index.html" : "");
			assert(pages.has(file), "Missing SVG link " + file);
		}
		assert(about.includes('id="respond"') && about.includes('id="now"'));
		assert(!/Gedanken|from-bots-to-nativeview|what a function like that is allowed to promise/i.test(about + home));
		assert(!/spotify\.com\/playlist|\bI run\b|run titles|I went from writing/.test(about + home));
		for (const path of ["projects/myrodex/index.html", "about/index.html"]) {
			for (const url of ["https://www.linkedin.com/in/richterpascal/", "https://jacktigges.com/"])
				assert(pages.get(path).links.includes(url));
		}
		for (const path of ["projects/birthday-problem/index.html", "about/index.html"]) assert(pages.get(path).links.includes(paperURL));
		assert(!paths.some((path) => /geburtstagsparadoxon|birthday.*\.pdf|tenorm-sources/.test(path)));
		const writing = read(join(dir, "writing/index.html"));
		assert(writing.includes(schoolPost.title) && !writing.includes("schulsystem-2022.pdf"));
		assert(!paths.some((path) => /before-the-words|original-ideas|import-a-proof|from-bots-to-nativeview|interfaces\.jpg/.test(path)));
		const school = read(join(dir, schoolPost.path.slice(1) + "index.html"));
		assert(school.includes('<html lang="de"'));
		assert(school.indexOf('class="retrospective"') < school.indexOf('class="archive-line"'));
		assert(school.indexOf('id="fazit"') < school.indexOf("schulsystem-2022.pdf"));
		assert.equal((school.match(/<h2 id=/g) || []).length, 10);
		assert(school.includes("Schüler*innen") && !school.includes("<em>innen"));
		for (const path of ["projects/phishing-support/index.html", "projects/tenorm/index.html", "projects/pi-harness/index.html"]) {
			const canonical = "https://samuelscheit.com/" + path.replace("index.html", "");
			assert(read(join(dir, "feed.xml")).includes("<link>" + canonical + "</link>"));
		}
		const tenorm = read(join(dir, "projects/tenorm/index.html"));
		assert(tenorm.includes("V ZR 8/19") && tenorm.includes("known gaps") && tenorm.includes("V_ZR_148-21.pdf"));
		assert(!tenorm.includes('data-demo="rule"'));
		assert.equal((tenorm.match(/<dd><strong>(Yes|No)\.<\/strong>/g) || []).length, 3);
		const frames = read(join(dir, "projects/puppeteer-stream/index.html"));
		assert.equal((frames.match(/class="still /g) || []).length, 8);
		assert.equal((frames.match(/class="still missed/g) || []).length, 2);
		assert(frames.includes("1.500 s") && frames.includes("Frame 47") && !frames.includes("Frame number"));
		const journal = read(join(dir, "projects/pi-harness/index.html"));
		assert.equal((journal.match(/class="trial"/g) || []).length, 3);
		assert(journal.includes("What counted as a request?") && journal.includes("0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7"));
		const election = "blog/2025/bundestagswahl/index.html";
		const federal = pages
			.get(election)
			.links.filter((url) => url.includes("www.bundeswahlleiterin.de/bundestagswahlen/2025/ergebnisse/bund-99/land-"));
		assert.equal(federal.length, 2207);
		assert.equal(federal.filter((s) => /land-8\/wahlkreis-25[89]\.html$/.test(s)).length, 18);
		assert.equal(pages.get("blog/2024/react-native-skia-list/index.html").links.filter((link) => link.endsWith(".mp4")).length, 3);
		assert.equal((read(join(dir, "feed.xml")).match(/<item>/g) || []).length, stories.length + posts.length);
		assert.match(read(join(dir, "sitemap.xml")), /projects\/tenorm\//);
		assert.match(read(join(dir, "site.css")), local ? /data:font\/woff2/ : /fonts\/geist.woff2/);
	});
}

test("Updating facts preserves attribution, editorial fields and contribution URLs", async () => {
	const { mergeFacts } = await import("../data/refresh.mjs");
	const row = {
		url: "https://github.com/WhiskeySockets/Baileys",
		commits: 1,
		prs: 2,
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
		defaultBranchRef: { target: { history: { totalCount: 24 } } },
		description: "unreviewed",
		url: "https://example.org",
	};
	const verified = mergeFacts([row], { r0: data, p0: { issueCount: 4 } })[0];
	assert.deepEqual(verified, { ...row, tech: "JavaScript", archived: false, commits: 24, prs: 4 });
	assert.deepEqual(
		histories(verified).map((h) => h.href),
		[contributionURL, row.url + "/commits?author=samuelscheit"],
	);
	assert.deepEqual(
		histories({ ...verified, prs: 0 }).map((h) => h.href),
		[row.url + "/commits?author=samuelscheit"],
	);
	assert.deepEqual(
		histories({ ...verified, commits: 0 }).map((h) => h.href),
		[contributionURL],
	);
	assert.throws(() => mergeFacts([row], { r0: data }));
	for (const n of [undefined, -1, 0.3, "7", null, Infinity]) assert.throws(() => mergeFacts([row], { r0: data, p0: { issueCount: n } }));
	assert.throws(() => histories({ ...verified, prs: 0, commits: 0 }));
	assert.equal(mergeFacts([{ url: "https://github.com.evil.example/org/project", name: "private" }], {})[0].name, "private");
	for (const entry of [
		undefined,
		{ ...data, isPrivate: true },
		{ ...data, visibility: "INTERNAL" },
		{ ...data, nameWithOwner: "elsewhere/elsewhere" },
	]) {
		assert.throws(() => mergeFacts([row], { r0: entry, p0: { issueCount: 4 } }));
	}
});

test("Replay preserves every finding while dispatching only one conversation", async () => {
	const { demos } = await import("../templates/experiments.mjs");
	const results = [...demos.dispatch.matchAll(/class="dispatch-result"( hidden)?>([\s\S]*?)<p /g)];
	assert.deepEqual(
		results.map(([, hidden, html]) => ({
			hidden: Boolean(hidden),
			attempts: [...html.matchAll(/class="bubbles"[^>]*>([\s\S]*?)<\/div>/g)].map(([, row]) => (row.match(/i-bubble/g) || []).length),
		})),
		[
			{ hidden: true, attempts: [1, 1] },
			{ hidden: true, attempts: [4, 1] },
			{ hidden: false, attempts: [40, 1] },
		],
	);
});

import { profileImage } from "./profile/page.mjs";
import { exportProfile } from "./profile/export.mjs";
import { createHash } from "node:crypto";
import { buildSync } from "esbuild";
import { activityData, payload } from "./activity/public.mjs";
import { mkdirSync, cpSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { resolve, dirname, relative, join } from "node:path";
import { fileURLToPath } from "node:url";
import { document, domain } from "./templates/document.mjs";
import { home, writingPage, aboutPage, statsPage } from "./templates/pages.mjs";
import { projectsPage } from "./templates/projects.mjs";
import { esc } from "./templates/ui.mjs";
import { stories } from "./data/work.mjs";
import { projectStory, writingPages } from "./templates/editorial.mjs";
const site = dirname(fileURLToPath(import.meta.url));
const portable = process.argv.includes("--portable");
const root = join(site, portable ? "preview" : "dist");
const file = (src) => resolve(site, src);
const load = (src) => readFileSync(file(src), "utf8");
const assetVersions = new Map();
const out = (path, value) => {
	if (/\.(css|js)$/.test(path)) assetVersions.set(path, createHash("sha256").update(value).digest("hex").slice(0, 12));
	const target = join(root, path);
	mkdirSync(dirname(target), { recursive: true });
	writeFileSync(target, value);
};
const pages = [];
const stats = activityData();
const favicon = "data:image/svg+xml;base64," + readFileSync(file("media/brand/personal.svg")).toString("base64");

function rendered(props) {
	const html = document(props).replace(/(href|src)="\/([^"]+\.(?:css|js))"/g, (original, attr, src) =>
		assetVersions.has(src) ? `${attr}="/${src}?v=${assetVersions.get(src)}"` : original,
	);
	if (!portable) return html;
	const base = props.path === "/404.html" ? root : join(root, props.path);
	return html
		.replace(/<link rel="preload"[^>]+>/g, "")
		.replace('href="/media/brand/personal.svg" type="image/svg+xml"', `href="${favicon}" type="image/svg+xml"`)
		.replace(/\b(href|src|poster)="\/(?!\/)([^"]*)"/g, (_, attr, raw) => {
			const [, url, ending] = raw.match(/^([^?#]*)(.*)$/);
			const target = join(root, url, !url || url.endsWith("/") ? "index.html" : "");
			return `${attr}="${relative(base, target).replaceAll("\\", "/")}${ending}"`;
		});
}
function page(props) {
	const path = props.path;
	pages.push(path);
	out(join(path, "index.html"), rendered(props));
}
rmSync(root, { recursive: true, force: true });
for (const dir of ["media", "fonts"]) cpSync(file(dir), join(root, dir), { recursive: true });
out("profile.svg", profileImage(stats, { portable }));
if (portable) exportProfile(stats);
out("activity-data.js", payload(stats));
out(
	"activity-client.js",
	buildSync({
		entryPoints: [file("client/activity.mjs")],
		bundle: true,
		format: "iife",
		write: false,
		target: "es2022",
		tsconfigRaw: { compilerOptions: { alwaysStrict: true } },
		minify: true,
	}).outputFiles[0].text,
);
out(".well-known/discord", load("../public/.well-known/discord"));
const styles = ["base", "covers", "projects", "reading", "story", "experiments", "editorial", "trials", "activity", "charts", "history"]
	.map((s) => load("styles/" + s + ".css"))
	.join("\n");
for (const [from, to] of [
	["../pages/blog/2024/react-native-skia-list", "skia"],
	["../pages/blog/2025/bundestagswahl", "election"],
	["../public/blog/react-native-skia-list", "skia"],
]) {
	cpSync(file(from), join(root, "media", to), { recursive: true, filter: (f) => f === file(from) || /\.(?:png|svg|mp4)$/.test(f) });
}
out(
	"site.css",
	portable
		? styles.replace(
				/url\("\.\/(fonts\/[^"]+)"\)/g,
				(_, src) => 'url("data:font/woff2;base64,' + readFileSync(file(src)).toString("base64") + '")',
			)
		: styles,
);
out("site.js", ["site", "projects", "experiments"].map((s) => load("client/" + s + ".js")).join("\n"));
page({
	path: "/",
	title: "Samuel Scheit",
	description: "Independent software engineer and founder. Building NativeView, Myrodex and Tenorm.",
	content: home(stats),
});
page({
	path: "/projects/",
	title: "Projects",
	section: "Projects",
	description: "Browse software projects, client work and open-source contributions by Samuel Scheit.",
	content: projectsPage(),
});
page({
	path: "/writing/",
	title: "Writing",
	section: "Writing",
	description: "Essays, engineering notes and research by Samuel Scheit.",
	content: writingPage(),
});
page({
	path: "/about/",
	title: "About",
	section: "About",
	description: "Samuel Scheit on Minecraft servers, Spacebar, Respond, studying at TUM and building Tenorm, Myrodex and NativeView.",
	content: aboutPage(stats),
});
page({
	path: "/about/stats/",
	title: "Activity",
	section: "About",
	description: "My AI usage, time tracked with WakaTime and GitHub contribution history, with breakdowns by project.",
	content: statsPage(stats),
});
const cases = stories.map((row, i) => projectStory(row, i, stats));
const posts = writingPages(stats);
for (const entry of [...cases, ...posts]) page(entry);
const news = [...cases, ...posts];
out(
	"feed.xml",
	`<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel>
<title>Samuel Scheit</title><link>${domain}/</link><description>Projects and writing by Samuel Scheit</description>
${news.map((post) => `<item><title>${esc(post.title)}</title><link>${domain + post.path}</link><guid>${domain + post.path}</guid><description>${esc(post.description)}</description></item>`).join("\n")}
</channel></rss>`,
);
out(
	"sitemap.xml",
	`<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${pages.map((path) => "<url><loc>" + domain + path + "</loc></url>").join("")}</urlset>`,
);
out("robots.txt", "User-agent: *\nAllow: /\nSitemap: " + domain + "/sitemap.xml\n");
out(
	"404.html",
	rendered({
		path: "/404.html",
		title: "Page not found",
		section: "",
		description: "This page couldn’t be found.",
		content:
			'<section class="page-intro wrap"><h1>Page not found.</h1><p><a class="text-link" href="/">Back to Samuel Scheit →</a></p></section>',
	}),
);
console.log("Built " + pages.length + " pages in " + root);

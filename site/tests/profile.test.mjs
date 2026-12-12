import test from "node:test";
import assert from "node:assert/strict";
import { posix } from "node:path";
import { parseFragment } from "parse5";
import { profileFiles } from "../profile/export.mjs";
import { publicTargets, profileImage, writingLinks } from "../profile/page.mjs";
import { activityData } from "../activity/public.mjs";
import { featured } from "../data/work.mjs";
import { mail } from "../templates/ui.mjs";
import { activityFigures } from "../activity/format.mjs";

const data = activityData();
const pack = profileFiles(data);
const homepage = pack.get("README.md");
function elements(source) {
	const nodes = [];
	function walk(node) {
		if (node.tagName) nodes.push({ tag: node.tagName, attrs: Object.fromEntries(node.attrs.map((a) => [a.name, a.value])) });
		for (const child of node.childNodes || []) walk(child);
	}
	walk(parseFragment(source));
	return nodes;
}
function anchoredImages(source) {
	const anchors = [];
	function walk(node, href = null) {
		const attr = (name) => node.attrs?.find((a) => a.name === name)?.value;
		if (node.tagName === "a") href = attr("href");
		if (node.tagName === "img") anchors.push([attr("src"), href]);
		for (const child of node.childNodes || []) walk(child, href);
	}
	walk(parseFragment(source));
	return anchors;
}
test("Each README tile is an image with its own destination, including mobile and dark alternatives", () => {
	const images = new Map(anchoredImages(homepage));
	assert.equal(images.size, featured.length + 2);
	for (const p of featured) assert.equal(images.get("./profile/" + p.story.slug + ".svg"), publicTargets[p.story.slug]);
	assert.equal(images.get("./profile/summary.svg"), "./profile/README.md");
	assert.equal(images.get("./profile/intro.svg"), publicTargets.home);
	for (const [name, source] of pack)
		if (name.endsWith(".md")) {
			const tags = elements(source);
			assert(tags.some((t) => t.tag === "source" && t.attrs.media.includes("prefers-color-scheme: dark")));
			assert(tags.some((t) => t.tag === "source" && t.attrs.media.includes("max-width")));
			for (const { attrs, tag } of tags) {
				if (tag === "img") assert(attrs.alt);
				for (const link of [attrs.src, attrs.href, attrs.srcset]) {
					if (!link || link.startsWith("https://") || link.startsWith("mailto:")) continue;
					assert(pack.has(posix.join(posix.dirname(name), link)), name + " missing " + link);
				}
			}
		}
});
test("The public profile keeps unpublished articles out and the site SVG links to its local stories", () => {
	const standalone = pack.get("profile.svg");
	for (const version of [standalone, homepage]) {
		assert(version.includes("mailto:" + mail));
		for (const post of writingLinks()) assert(version.includes(post.href));
		assert(!/history-curve|restrictedContributions|area-private|area-commits|commit-history.com|schulsystem|pi-harness/.test(version));
	}
	for (const portable of [false, true]) {
		const svg = profileImage(data, { portable });
		const links = elements(svg).filter((t) => t.tag === "a");
		const local = (route) => (portable ? route.slice(1) + "index.html" : route);
		for (const p of featured) assert(links.some((t) => t.attrs.href === local(p.route)));
		assert(links.some((t) => t.attrs.href === local("/about/stats/")));
		assert(links.some((t) => t.attrs.href === local("/projects/pi-harness/")));
		assert(!svg.includes("area-private"));
		for (const [, value] of activityFigures(data)) assert(svg.includes(value));
	}
});
test("Only the secondary activity page contains contribution graphs", () => {
	const details = pack.get("profile/README.md");
	assert.match(details, /\.\/private\.svg/);
	assert.match(details, /\.\/commits\.svg/);
	assert.match(pack.get("profile/activity.svg"), /area-private/);
	assert.match(pack.get("profile/activity.svg"), /area-commits/);
	for (const name of ["private", "commits"])
		for (const suffix of ["", "-dark", "-mobile", "-mobile-dark"]) {
			const svg = pack.get("profile/" + name + suffix + ".svg");
			assert(svg.includes('id="area-' + name + '"') && !svg.includes("NaN"));
		}
});
test("All SVGs stand alone, have unique fragment IDs and never load code or remote images", () => {
	for (const [filename, content] of pack) {
		assert(
			!/\/Users\/|file:\/\/|localhost|\.jsonl|\.sqlite|\.env|session_id|api_key|source_token|private_repo/i.test(content),
			filename,
		);
		if (!filename.endsWith(".svg")) continue;
		assert(Buffer.byteLength(content) < 1000000, filename + " too large");
		assert(
			!/<(?:script|foreignObject|iframe|object|embed)\b|\son[a-z]+=|javascript:|@import|url\(["']?(?:https?:|\/\/)/i.test(content),
		);
		const nodes = elements(content);
		const ids = nodes.map((t) => t.attrs.id).filter(Boolean);
		assert.equal(new Set(ids).size, ids.length);
		assert(ids.includes("name") && ids.includes("description"));
		for (const [, target] of content.matchAll(/url\(#([^)]+)\)/g)) assert(ids.includes(target), filename + " missing #" + target);
		for (const { tag, attrs } of nodes) {
			if (tag === "image") assert(/^data:image\/(?:webp|svg\+xml);base64,/.test(attrs.href));
			if (tag === "a") {
				assert(attrs["aria-label"]);
				if (!/^(?:https:\/\/|mailto:)/.test(attrs.href)) assert(pack.has(posix.join(posix.dirname(filename), attrs.href)));
			}
		}
	}
});

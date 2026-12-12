import { projectStats } from "../activity/views.mjs";
import { readFileSync } from "node:fs";
import { Marked } from "marked";
import hljs from "highlight.js";
import { badge, esc, icon, outside } from "./ui.mjs";
import { stories, featured } from "../data/work.mjs";
import { posts } from "../data/posts.mjs";
import { artwork } from "./projects.mjs";
import { demos } from "./experiments.mjs";
import { results, totals } from "./election.mjs";

const read = (path) => readFileSync(new URL("../content/" + path + ".md", import.meta.url), "utf8").trim();
const plain = (html) => html.replace(/<[^>]*>/g, "").trim();
const slugify = (html) =>
	plain(html)
		.toLowerCase()
		.normalize("NFKD")
		.replace(/\p{M}/gu, "")
		.replace(/[^a-z0-9]+/g, "-")
		.replace(/^-|-$/g, "");
function compile(source) {
	const headings = [];
	const renderer = {
		heading({ depth, tokens }) {
			const text = this.parser.parseInline(tokens);
			const date = depth === 2 && text.match(/^(\d{1,2} [A-Z][a-z]{2}) · (.+)$/);
			const label = date ? date[2] : text;
			const id = slugify(label);
			const stamp = date ? `<span class="entry-date">${date[1]}</span>` : "";
			if (depth === 2) headings.push({ id, label: plain(label), stamp });
			return `<h${depth} id="${id}">${stamp}${label}</h${depth}>\n`;
		},
		code({ text, lang }) {
			const language = lang?.split(" ")[0] || "";
			const highlighted = hljs.getLanguage(language) ? hljs.highlight(text, { language }).value : esc(text);
			return `<pre><div class="code-toolbar"><span>${esc(language)}</span><button type="button" class="icon-button" data-copy="" aria-label="Copy code">${icon("copy", 16)}${icon("check", 16)}</button></div><code tabindex="0">${highlighted}</code></pre>`;
		},
	};
	const marked = new Marked({ renderer, gfm: true });
	const html = marked
		.parse(source)
		.replace(/<table>/g, '<div class="table-wrap" tabindex="0" role="region" aria-label="Performance comparison"><table>')
		.replace(/<\/table>/g, "</table></div>")
		.replace(/<!-- demo:([a-z]+) -->/g, (_, name) => {
			if (name === "election") return results();
			if (name === "totals") return totals();
			if (!(name in demos)) throw new Error("Undefined demo " + name);
			return demos[name];
		});
	const minutes = Math.max(1, Math.ceil(plain(source).split(/\s+/).length / 225));
	return { html, headings, minutes };
}
function contents(headings, lang) {
	if (headings.length < 2) return "";
	const log = headings.some((entry) => entry.stamp);
	return `<aside class="article-toc${log ? " dated-toc" : ""}"><nav aria-label="${lang === "de" ? "Inhaltsverzeichnis" : "Article contents"}"><strong>${lang === "de" ? "In diesem Beitrag" : log ? "Experiment log · 2026" : "On this page"}</strong>${headings.map((h) => `<a href="#${h.id}">${h.stamp}${h.label}</a>`).join("")}<a class="to-top" href="#top">${icon("up", 15)} ${lang === "de" ? "Nach oben" : "Back to top"}</a></nav></aside>`;
}
const timeline = (label, value) => `<div><dt>${esc(label)}</dt><dd>${esc(value)}</dd></div>`;
const exteriorLinks = (links) =>
	links.map(([label, href]) => `<a ${outside} href="${esc(href)}">${esc(label)} ${icon("external", 16)}</a>`).join("");
const nextRead = (href, label, title) =>
	`<a class="next-read" href="${href}"><span>${esc(label)}</span><strong>${esc(title)}</strong>${icon("arrow", 26)}</a>`;
function storyActivity(data, slug) {
	const widget = projectStats(data, slug);
	return widget ? `<div data-activity="${slug}" data-version="${data.collected}">${widget}</div>` : "";
}
export function projectStory(row, idx, data) {
	const { story, icon: logo, name, banner } = row;
	const { html, headings, minutes } = compile(read("stories/" + story.slug));
	const next = stories[(idx + 1) % stories.length];
	const cover =
		featured.includes(row) || row.cover
			? `<div class="article-poster cover-${story.slug}">${artwork(story.slug, true)}</div>`
			: banner
				? `<div class="article-poster image-poster"><img src="/media/social/${banner}.webp" alt="${esc(name)} banner" width="960" height="480" fetchpriority="high"></div>`
				: "";
	const links = story.links.map(([text, url]) => [
		text === "Source code" && row.stars ? text + " · " + row.stars.toLocaleString("en-US") + " stars" : text,
		url,
	]);
	const result = `<article class="wrap story story-${story.slug}">
 <a class="crumb" href="/projects/">${icon("back", 16)} Projects</a>
 <header class="story-top ${!cover ? "no-poster" : ""}">
   <div><div class="article-project">${logo ? badge(logo) : icon("book", 20)}${esc(name)}</div>
     <h1>${esc(story.title)}</h1>
     <p class="deck">${esc(story.intro)}</p>
     ${story.links.length ? `<div class="read-links">${exteriorLinks(links)}</div>` : ""}
   </div>
   ${cover}
 </header>
 <dl class="facts">${timeline("Role", story.role)}${timeline("Field", story.category)}${timeline("Period", story.year)}${timeline("Reading time", minutes + " min")}</dl>
 ${storyActivity(data, story.slug)}
 <div class="story-content">${contents(headings)}<div class="prose">${html}
 ${nextRead("/projects/" + next.story.slug + "/", "Next project · " + next.name, next.story.title)}</div></div>
 </article>`;
	const image = featured.includes(row) || row.cover ? "/media/share/" + story.slug + ".jpg" : "/media/social/" + banner + ".webp";
	return { path: row.route, title: story.title, section: "Projects", article: true, image, description: story.intro, content: result };
}

export function writingPages(data) {
	return posts.map((post, i) => {
		const { html, headings, minutes } = compile(read("posts/" + post.slug));
		const next = posts[(i + 1) % posts.length];
		const de = post.lang === "de";
		return {
			...post,
			section: "Writing",
			article: true,
			content: `<article class="wrap story essay">
    <a class="crumb" href="/writing/">${icon("back", 16)} Writing</a>
    <header class="post-header" lang="${post.lang || "en"}"><h1>${esc(post.title)}</h1><p class="deck">${esc(post.description)}</p>
    <div class="byline"><img src="/media/photo/samuel-small.webp" alt="" width="34" height="34"><a href="/about/">Samuel Scheit</a><span>${post.date}</span><span>${minutes} ${de ? "Min." : "min read"}</span></div></header>
    ${storyActivity(data, post.slug)}
    <div class="story-content" lang="${post.lang || "en"}">${contents(headings, post.lang)}<div class="prose">${html}
    ${nextRead(next.path, de ? "Weiterlesen" : "Next article", next.title)}</div></div></article>`,
		};
	});
}

import { intro, published, recent } from "../data/home.mjs";
import { statsPath } from "../activity/views.mjs";
import { domain } from "../templates/document.mjs";
import { mail, socials } from "../templates/ui.mjs";
import { author } from "../data/github.mjs";
import { activityFigures, digits } from "../activity/format.mjs";
import { curve, historySeries } from "../activity/history.mjs";
import { cards, coverStyle, gridHeight, projectGrid, width } from "./cards.mjs";
import { glyph, group, introduction, link, picture, rule, svg, text } from "./graphics.mjs";

export const chartURL = (metric = "private") => `https://commit-history.com/${author}${metric === "private" ? "?metric=private" : ""}`;
export const wakaURL = "https://wakatime.com/@SamuelScheit";
export const contact = "mailto:" + mail;
export const publicTargets = {
	home: domain + "/",
	projects: domain + "/#projects",
	writing: domain + "/#blog",
	about: domain + "/#about",
	activity: "profile/activity.svg",
	...Object.fromEntries(cards.map((card) => [card.story.slug, card.story.links[0][1]])),
};

// Paths in the site SVG resolve beside the HTML homepage. The GitHub version
// also works as a standalone attachment, with no dependency on a future deploy.
export function siteTargets(portable) {
	function local(route) {
		const [path, fragment] = route.split("#");
		const page = portable ? path.slice(1) + "index.html" : path;
		return page + (fragment ? "#" + fragment : "");
	}
	return {
		home: local("/"),
		projects: local("/projects/"),
		writing: local("/writing/"),
		about: local("/about/"),
		activity: local(statsPath),
		...Object.fromEntries(cards.map((card) => [card.story.slug, local(card.route)])),
	};
}
export function writingLinks(portable = null) {
	return (portable === null ? published : recent).map((post) => {
		const href =
			portable === null
				? post.path.startsWith("/")
					? domain + post.path.slice(0, -1)
					: post.path
				: portable
					? post.path.slice(1) + "index.html"
					: post.path;
		return { ...post, href };
	});
}

function top(urls) {
	const brand = picture("/media/brand/personal.svg", 0, 10, 39);
	const tabs = [
		["Projects", 79, "projects"],
		["Writing", 187, "writing"],
		["Activity", 283, "activity"],
		["About", 379, "about"],
	];
	return (
		link(urls.home, "Home", 52, 57, brand) +
		tabs.map(([label, x, id]) => group(x, 7, link(urls[id], label, 93, 43, text(4, 28, label, 17, 510, "ink linked")))).join("") +
		group(
			792,
			5,
			link(
				contact,
				"Email Samuel",
				168,
				47,
				`<rect class="ink" x="0" y="0" width="168" height="47" rx="24"/>` +
					text(22, 30, "Get in touch", 17, 540, "paper") +
					glyph("external", 131, 14, 19, "paper"),
				23,
			),
		)
	);
}
const section = (label, action, url) =>
	text(0, 32, label, 29, 610, "ink", -0.05) +
	group(
		width - 166,
		0,
		link(
			url,
			action,
			166,
			43,
			text(140, 29, action, 17, 540, "mid linked", -0.02, 'text-anchor="end"') + glyph("arrow", 146, 13, 19, "mid linked"),
		),
	);

export const historySize = { width, height: 326 };
export const mobileHistorySize = { width: 480, height: 274 };
export function chartImage(github, metric = "private", theme = "auto", compact = false) {
	const d = historySeries(github, metric);
	const { width: fullWidth, height: fullHeight } = compact ? mobileHistorySize : historySize;
	const pad = compact ? 18 : 26,
		x = compact ? 53 : 75,
		y = compact ? 89 : 100,
		w = fullWidth - x - pad,
		h = fullHeight - y - 44;
	const color = theme === "dark" ? "#91a5ff" : "#3859f5";
	const grid = theme === "dark" ? "#30363d" : "#dee2ea";
	const title = metric === "private" ? "Private contributions" : "GitHub commits";
	const labels = d.labels
		.filter((_, i) => !compact || i % 2 === 0)
		.map(({ label, x: dx }, i) =>
			text(x + dx * w, y + h + 26, label, 14, 465, "muted", -0.012, `text-anchor="${i === 0 ? "start" : "middle"}"`),
		)
		.join("");
	const ticks = d.scale
		.map((t) => text(x - (compact ? 9 : 15), y + t.y * h + 5, t.label, 14, 465, "muted", -0.012, 'text-anchor="end"'))
		.join("");
	return (
		`<rect class="tile-line" x=".7" y=".7" width="${fullWidth - 1.4}" height="${fullHeight - 1.4}" stroke-width="1.4" rx="19"/>` +
		glyph("github", pad, compact ? 17 : 22, compact ? 21 : 25, "ink") +
		text(pad + (compact ? 31 : 36), compact ? 35 : 43, title, compact ? 20 : 23, 580, "ink linked", -0.042) +
		text(pad, compact ? 60 : 71, `${d.start} – ${d.through}`, compact ? 14 : 16, 465, "muted") +
		text(fullWidth - pad, compact ? 36 : 46, digits(d.total), compact ? 26 : 32, 585, "ink", -0.048, 'text-anchor="end"') +
		text(
			fullWidth - pad,
			compact ? 60 : 71,
			`+${digits(d.latest.count)} in ${d.latest.month}${d.latest.open ? " so far" : ""}`,
			compact ? 14 : 15,
			465,
			"muted",
			-0.016,
			'text-anchor="end"',
		) +
		group(
			x,
			y,
			curve(d, w, h, "area-" + metric, color, grid) +
				`<circle cx="${d.latest.x * w}" cy="${d.latest.y * h}" r="5.4" fill="${color}" stroke-width="2.5" class="end-point"/>`,
		) +
		ticks +
		labels
	);
}

export const factsHeight = 117;
export function activityImage(data) {
	const parts = activityFigures(data);
	return (
		rule(1, width) +
		parts
			.map(([label, value], i) =>
				group(5 + (i * width) / 4, 12, text(0, 29, label, 17, 490, "muted") + text(0, 71, value, 33, 565, "ink linked", -0.05)),
			)
			.join("") +
		rule(factsHeight - 1, width)
	);
}
function writing(links) {
	return (
		links
			.map(({ title, shortDate, href }, i) =>
				group(
					0,
					i * 68,
					link(
						href,
						title,
						width,
						68,
						rule(1, width) +
							text(0, 43, title, 21, 545, "ink linked", -0.031) +
							text(906, 42, shortDate, 16, 460, "muted", -0.01, 'text-anchor="end"') +
							glyph("arrow", 937, 25, 22, "mid linked"),
					),
				),
			)
			.join("") + rule(links.length * 68 + 1, width)
	);
}
function foot() {
	return (
		text(0, 47, "What are you building?", 36, 600, "ink", -0.053) +
		text(1, 82, "I’d love to hear about a hard problem you’re working on.", 19, 450, "mid") +
		group(
			0,
			99,
			link(
				contact,
				"Email Samuel",
				306,
				43,
				text(1, 28, mail, 20, 550, "blue linked") + glyph("external", 261, 11, 21, "blue linked"),
			),
		) +
		[
			["github", 607, 108],
			["linkedin", 732, 121],
			["x", 874, 85],
		]
			.map(([key, x, w]) =>
				group(
					x,
					99,
					link(
						socials[key][1],
						socials[key][0],
						w,
						43,
						glyph(key, 3, 11, 21, "mid linked") + text(31, 28, socials[key][0], 17, 510, "mid linked"),
					),
				),
			)
			.join("")
	);
}

export function profileImage(data, { portable = null } = {}) {
	const site = portable !== null;
	const urls = site ? siteTargets(portable) : publicTargets;
	const links = writingLinks(portable);
	const sections = [];
	let y = 28;
	function place(body, height, spacing = 0) {
		sections.push(group(40, y, body));
		y += height + spacing;
	}
	place(top(urls), 55, 34);
	place(introduction({ linked: true, urls }), 221, 36);
	place(section("Selected projects", "All projects", urls.projects), 44, 14);
	place(projectGrid(urls, site), gridHeight, 50);
	place(section("Activity", "All stats", urls.activity), 44, 12);
	place(link(urls.activity, "Open activity stats and GitHub history", width, factsHeight, activityImage(data)), factsHeight, 48);
	place(section(site ? "Recent writing" : "Writing", site ? "All writing" : "Blog", urls.writing), 44, 12);
	place(writing(links), links.length * 68, 40);
	place(foot(), 144, 42);
	return svg({
		title: intro.name,
		description: "Software engineer and founder. Selected projects, activity, writing and contact links.",
		width: width + 80,
		height: y,
		body: sections.join(""),
		paper: true,
		css: coverStyle,
	});
}

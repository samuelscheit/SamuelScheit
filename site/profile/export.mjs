import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { esc, mail, socials } from "../templates/ui.mjs";
import { intro } from "../data/home.mjs";
import { activityData } from "../activity/public.mjs";
import { activityFigures, digits, hours, tokens, showDate, percent } from "../activity/format.mjs";
import { historySeries } from "../activity/history.mjs";
import { cards, projectCover, tileStyle, width } from "./cards.mjs";
import {
	activityImage,
	factsHeight,
	chartImage,
	chartURL,
	contact,
	historySize,
	mobileHistorySize,
	profileImage,
	publicTargets,
	wakaURL,
	writingLinks,
} from "./page.mjs";
import { link, group, introduction, rule, svg, text } from "./graphics.mjs";

const activityPage = "./profile/README.md";
const title = "Samuel Scheit · Activity";
const caption = "AI usage, tracked time and GitHub commits";
const altIntro = intro.name + " · " + intro.lead + " " + intro.start + " " + intro.prefix + " " + intro.hook + " " + intro.end;
const activityAlt = (data) =>
	activityFigures(data)
		.map(([label, n]) => n + " " + label.toLowerCase())
		.join(", ") + ". Open the full activity report.";

function themed(name, label, narrow = false, base = "./profile/") {
	const src = base + name;
	const dark = "(prefers-color-scheme: dark)";
	return `<picture>${narrow ? `<source media="(max-width: 600px) and ${dark}" srcset="${src}-mobile-dark.svg"><source media="(max-width: 600px)" srcset="${src}-mobile.svg">` : ""}<source media="${dark}" srcset="${src}-dark.svg"><img src="${src}.svg" alt="${esc(label)}" width="100%"></picture>`;
}
const anchor = (url, body) => `<a href="${esc(url)}">${body}</a>`;
function row(tiles) {
	return (
		'<p align="center">' +
		tiles
			.map((card) =>
				anchor(
					publicTargets[card.story.slug],
					`<img src="./profile/${card.story.slug}.svg" alt="${esc(card.name + " · " + card.story.summary)}" width="${card.large ? 49 : 32}%">`,
				),
			)
			.join(" ") +
		"</p>"
	);
}
function statsMobile(data) {
	return (
		rule(1, 480) +
		activityFigures(data)
			.map(([label, value], i) =>
				group(
					8 + (i % 2) * 238,
					8 + Math.floor(i / 2) * 83,
					text(0, 27, label, 18, 465, "muted") + text(0, 62, value, 29, 575, "ink", -0.045),
				),
			)
			.join("") +
		rule(180, 480)
	);
}
export function readme(data) {
	const writing = writingLinks()
		.map((p) => `<li>${esc(p.shortDate)} &nbsp; ${anchor(p.href, esc(p.title))}</li>`)
		.join("\n");
	return `<p>${anchor(publicTargets.home, themed("intro", altIntro, true))}</p>

<p>${anchor(publicTargets.home, "Website")} &nbsp; · &nbsp; ${anchor(publicTargets.about, "About")} &nbsp; · &nbsp; ${anchor(socials.linkedin[1], "LinkedIn")} &nbsp; · &nbsp; ${anchor(socials.x[1], "X")} &nbsp; · &nbsp; ${anchor(contact, "Email")}</p>

<h3>Selected projects</h3>

${row(cards.slice(0, 2))}
${row(cards.slice(2))}

<h3>Activity</h3>

<p>${anchor(activityPage, themed("summary", activityAlt(data), true))}</p>

<p>${anchor(activityPage, "All stats →")}</p>

<h3>Writing</h3>

<ul>
${writing}
</ul>

<h3>What are you building?</h3>

<p>I’d love to hear about a hard problem you’re working on. ${anchor(contact, mail)}</p>
`;
}
const graphs = ["private", "commits"];
function graphCaption(github, metric) {
	const s = historySeries(github, metric);
	return `${digits(s.total)} ${s.name} from ${s.start} through ${s.through}. ${s.latest.open ? "The last point includes the current month to date." : "All months are complete."}`;
}
function activityReadme(data) {
	const all = data.windows.all;
	const images = graphs
		.map((metric) => `<p>${anchor(chartURL(metric), themed(metric, graphCaption(data.github, metric), true, "./"))}</p>`)
		.join("\n\n");
	return `<p>${anchor("../README.md", "← Samuel Scheit")}</p>

<h1>Activity</h1>

<p>Snapshot through ${showDate(data.windows.all.to)}.</p>

${images}

<p>Each chart accumulates the monthly counts reported by GitHub. Private contributions include multiple kinds of activity. ${historySeries(data.github).latest.open ? "The dashed segment covers the incomplete month. " : ""}Open either graph for an interactive view on Commit History.</p>

<h2>AI usage</h2>

<p>Since ${showDate(data.firstAI)}, local usage records show ${digits(tokens(all.usage))} tokens across ${digits(all.usage[4])} model calls. Cache reads account for ${percent(all.usage[3], tokens(all.usage))} of the total.</p>

<table><thead><tr><th>Usage</th><th align="right">Tokens</th></tr></thead><tbody>${["New input", "Output", "Cache writes", "Cache reads"].map((item, i) => `<tr><td>${item}</td><td align="right">${digits(all.usage[i])}</td></tr>`).join("")}</tbody></table>

<h2>Tracked time</h2>

<p>${hours(all.seconds, true)} recorded across ${digits(all.timeDays)} days from ${showDate(data.firstTime)} to ${showDate(data.lastTime)}. These are estimates based on ${anchor(wakaURL, "WakaTime")} activity, including browsing and AI coding.</p>
`;
}
function activitySvg(data) {
	const body = [
		group(40, 24, link("../profile.svg", "Back to Samuel Scheit", 254, 44, text(1, 29, "← Samuel Scheit", 19, 530, "blue linked"))),
		text(40, 126, "Activity", 49, 600, "ink", -0.054),
		group(40, 151, activityImage(data)),
		...graphs.map((metric, i) =>
			group(
				40,
				304 + i * 355,
				link(chartURL(metric), graphCaption(data.github, metric), width, historySize.height, chartImage(data.github, metric), 19),
			),
		),
		text(40, 1042, "Private contributions include multiple types of activity. Current month totals are partial.", 18, 450, "mid"),
	];
	return svg({ title, description: caption, width: 1040, height: 1090, body: body.join(""), paper: true });
}

export function profileFiles(data) {
	const files = new Map([
		["README.md", readme(data)],
		["profile.svg", profileImage(data)],
		["profile/README.md", activityReadme(data)],
		["profile/activity.svg", activitySvg(data)],
	]);
	for (const theme of ["light", "dark"]) {
		const write = (id, config) => files.set("profile/" + id + (theme === "dark" ? "-dark" : "") + ".svg", svg({ ...config, theme }));
		for (const compact of [false, true]) {
			const suffix = compact ? "-mobile" : "";
			write("intro" + suffix, {
				title: intro.name,
				description: altIntro,
				width: compact ? 512 : width,
				height: compact ? 175 : 225,
				body: introduction({ compact }),
			});
			write("summary" + suffix, {
				title,
				description: activityAlt(data),
				width: compact ? 480 : width,
				height: compact ? 181 : factsHeight,
				body: compact ? statsMobile(data) : activityImage(data),
			});
			for (const metric of graphs)
				write(metric + suffix, {
					title: metric === "private" ? "Private contributions" : "GitHub commits",
					description: graphCaption(data.github, metric),
					...(compact ? mobileHistorySize : historySize),
					body: chartImage(data.github, metric, theme, compact),
				});
		}
	}
	for (const card of cards) {
		files.set(
			"profile/" + card.story.slug + ".svg",
			svg({
				title: card.name,
				description: card.story.summary,
				width: card.w,
				height: card.h,
				body: projectCover(card),
				css: tileStyle(card.large),
			}),
		);
	}
	return files;
}

export function exportProfile(data) {
	const base = fileURLToPath(new URL("../github-profile/", import.meta.url));
	const files = profileFiles(data);
	for (const [name, contents] of files) {
		const target = join(base, name);
		mkdirSync(dirname(target), { recursive: true });
		writeFileSync(target, contents);
	}
	console.log(`Rendered ${files.size} GitHub profile files in ${base}`);
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) exportProfile(activityData());

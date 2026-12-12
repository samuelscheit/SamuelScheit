import { esc, icon } from "../templates/icons.mjs";
import { activityFigures, digits, hours, percent, short, showDate, rangeLabel, ranges, tokens } from "./format.mjs";
import { historyChart, githubGraph, options, shares, trend, distanceSeries, digitsKm } from "./charts.mjs";

export const statsPath = "/about/stats/";
export const defaults = (data) => ({
	period: "all",
	metric: "tokens",
	order: "tokens",
	allProjects: false,
	year: data.github.through.slice(0, 4),
	history: "private",
	view: "cumulative",
});
const date = new Intl.DateTimeFormat("en-GB", {
	timeZone: "Europe/Berlin",
	day: "numeric",
	month: "short",
	year: "numeric",
	hour: "2-digit",
	minute: "2-digit",
	hourCycle: "h23",
});
export function stamp(data, now = Date.now()) {
	const age = now - Date.parse(data.collected);
	const live = data.live && age >= -5000 && age < 150000;
	return `<span class="sync-time${live ? " is-live" : ""}" data-sync>${live ? "Live · " : "Updated "}<time datetime="${data.collected}">${date.format(new Date(data.collected))}</time></span>`;
}

function figures(list, style) {
	return `<dl class="${style}">${list.map(([name, value]) => `<div><dt>${name}</dt><dd>${value}</dd></div>`).join("")}</dl>`;
}
function breakdown(usage) {
	return figures(
		["New input", "Output", "Cache writes", "Cache reads"].map((item, i) => [item, digits(usage[i])]),
		"token-parts",
	);
}
export function activitySummary(data, link = (x) => x) {
	return `<div class="chapter-year">Activity</div>
	  <div class="summary-row">
	  ${figures(activityFigures(data), "about-metrics")}
	  <a class="text-link" href="${link(statsPath)}">All stats ${icon("arrow", 17)}</a>
	  </div>`;
}
export function projectStats(data, slug, link = (x) => x) {
	const activity = data.windows.all.projects[slug];
	if (!activity) return "";
	const total = tokens(activity);
	if (!total && !activity[6]) return "";
	return `<details class="project-metrics">
	  <summary><span>${icon("activity", 17)} Recorded activity</span>
	   <span class="metric-snippets">${total ? `<span><b>${short(total)}</b> AI tokens</span>` : ""}${activity[6] ? `<span><b>${hours(activity[6], true)}</b> tracked</span>` : ""}</span>
	   ${icon("down", 17)}</summary>
	  <div class="metric-details">
		${total ? breakdown(activity) : ""}
		<p>${total ? `${digits(total)} tokens across ${digits(activity[4])} model calls in ${digits(activity[5])} sessions. Cache reads account for ${percent(activity[3], total)}. ` : ""}${activity[6] ? `Time is estimated from WakaTime. ` : ""}Totals cover the available records for this project.</p>
		<a href="${link(statsPath + "#project-" + slug)}">Compare projects ${icon("arrow", 15)}</a>
	  </div></details>`;
}

function overview(data, w) {
	const total = tokens(w.usage);
	const from = w.from > data.firstAI ? w.from : data.firstAI;
	const overview = figures(
		[
			["Tokens processed", digits(total)],
			["Model calls", digits(w.usage[4])],
			["Sessions started", digits(w.usage[5])],
			["Active days", digits(w.aiDays)],
		],
		"ai-overview",
	);
	return `<section class="usage-summary" aria-label="AI token usage">
	  <div class="section-top"><h2>AI usage</h2><span>${rangeLabel(from, w.to)}</span></div>
	  ${overview}
	  ${breakdown(w.usage)}
	  <p class="stat-note">${total ? `${percent(w.usage[3], total)} of the tokens were read from cache. Output includes reasoning tokens.` : "No model calls recorded in this period."}</p>
	</section>`;
}
export function projectTable(data, w, state, link = (x) => x) {
	const entries = Object.entries(w.projects)
		.filter(([, v]) => tokens(v) || v[6])
		.map(([id, v]) => ({ id, amount: tokens(v), time: v[6], usage: v }));
	const ordering = state.order === "time" ? "time" : "amount";
	entries.sort((a, b) => b[ordering] - a[ordering] || b.amount - a.amount || a.id.localeCompare(b.id));
	const top = Math.max(1, ...entries.map((d) => d[ordering]));
	const rows = entries
		.map(({ id, amount, time, usage }, i) => {
			const project = data.projects[id];
			return `<tr id="project-${id}"${!state.allProjects && i >= 5 ? ' class="additional"' : ""}>
		  <th scope="row"><a href="${link(project.route)}">${project.image ? `<img alt="" width="24" height="24" src="${link(project.image)}">` : icon("book", 20)}<span>${esc(project.name)}</span> ${icon("arrow", 16)}</a></th>
		  <td class="volume"><span style="--weight:${((state.order === "time" ? time : amount) * 100) / top}%"></span></td>
		  <td title="${digits(amount)}">${amount ? short(amount) : "—"}</td>
		  <td>${usage[4] ? digits(usage[4]) : "—"}</td><td>${time ? hours(time, true) : "—"}</td>
		</tr>`;
		})
		.join("");
	const more =
		entries.length > 5
			? `<button class="stat-more" data-stat-action="more" aria-expanded="${state.allProjects}" aria-controls="project-table">${state.allProjects ? "Show fewer projects" : "Show all " + entries.length + " projects"}${icon("down", 16)}</button>`
			: "";
	return `<div class="stat-card-top"><h2>By project</h2>${options(
		"order",
		"Order projects by",
		[
			["tokens", "Tokens"],
			["time", "Time"],
		],
		state.order,
	)}</div>
	${entries.length ? `<table class="activity-table" id="project-table"><thead><tr><th scope="col">Project</th><th scope="col" class="volume"><span class="sr">Relative ${state.order}</span></th><th scope="col">Tokens</th><th scope="col">Calls</th><th scope="col">Tracked</th></tr></thead><tbody>${rows}</tbody></table>${more}` : '<p class="stat-empty">No matching projects for this period.</p>'}
	<p class="stat-note">Only projects with a write-up and matching records appear here. Overall totals also include other work. A dash means no matching data.</p>`;
}
function timePanel(data, w) {
	const start = w.from > data.firstTime ? w.from : data.firstTime;
	return `<section class="stat-card time-card">
	   <div class="stat-card-top"><h2>${icon("clock", 20)} Tracked time</h2><span>WakaTime</span></div>
	   <div class="time-sum">${hours(w.seconds, true)}</div>
	   <p class="stat-note">${rangeLabel(start, data.lastTime)} · ${digits(w.timeDays)} active days</p>
	   ${shares(w.categories, (n) => hours(n))}
	   <p class="stat-note">Estimated from WakaTime activity, including AI coding and browsing.</p>
	 </section>`;
}
function languagePanel(w) {
	const { Unassigned, ...languages } = w.languages;
	return `<section class="stat-card"><div class="stat-card-top"><h2>${icon("code", 20)} Languages</h2><span>By tracked time</span></div>
	${shares(languages, (n) => hours(n))}
	<p class="stat-note">${Unassigned ? hours(Unassigned) + " without a language label are excluded." : "Share of time with a recorded language."}</p>
	</section>`;
}
function personalPanel({ training, listening }) {
	if (!training && !listening) return "";
	return `<aside class="outside-stats">
	${
		training
			? `<section class="stat-card training-tile">
	  <div class="stat-card-top"><h2>${icon("activity", 20)} Training</h2><span>${training.from.slice(0, 4)}</span></div>
	  <div class="time-sum">${digitsKm(training.kilometres)} km</div>
	  <p class="stat-note">${digits(training.activities)} activities</p>
	  ${distanceSeries(training)}
	  <p class="stat-note">Personal log · ${rangeLabel(training.from, training.through)}</p>
	</section>`
			: ""
	}
	${listening ? `<section class="stat-card listening-tile"><h2>Listening</h2><div class="time-sum">${digits(listening.minutes)} minutes</div><p class="stat-note">Spotify Wrapped ${listening.year}</p></section>` : ""}
	</aside>`;
}
function methodology(data) {
	return `<details class="stat-method" id="counting"><summary>${icon("info", 18)} How the numbers are counted ${icon("down", 18)}</summary>
	 <div>
	  <h3>AI usage</h3>
	  <p>These are estimates from local model records starting ${showDate(data.firstAI)}. A token is a piece of text processed by a model. Each call counts its new input, output, cache writes and cache reads once. Reused context can appear in many calls. Reasoning tokens are already part of output.</p>
	  <p>Sessions include delegated agents and count on the day of their first recorded call. The importer filters repeated status events, copied conversation histories and duplicate messages. It skips WakaTime’s token counters to avoid counting the same activity twice.</p>
	  <p>Latest records by source ${Object.entries(data.sources)
			.map(([k, d]) => `${{ codex: "Codex", claude: "Claude Code", pi: "Pi", agy: "Antigravity" }[k]} (${showDate(d)})`)
			.join(", ")}. Unrecorded sessions and other devices may be missing.</p>
	  <h3>Tracked time and projects</h3>
	  <p>WakaTime records start ${showDate(data.firstTime)}. The estimate joins consecutive activity signals within ${data.timeout} minutes on the same day. Gaps beyond that threshold are excluded. ${data.lastTime > data.dumpThrough ? "Newer days use WakaTime’s daily summaries." : ""} Times are grouped in Europe/Berlin and may differ from WakaTime’s dashboard.</p>
	  <p>Project totals use known workspace and repository names, including worktrees. Unmatched records contribute to the overall figures. The available records cover only part of some projects’ lifetimes.</p>
	  <h3>GitHub${data.personal.training ? " and training" : ""}</h3>
	  <p>The history graph uses GitHub’s monthly commit and private contribution counts. GitHub reports private activity as one number across contribution types. Private repository names and commit contents are never requested. The GitHub calendar includes contributions such as commits, issues, reviews and pull requests. It uses GitHub’s own dates through ${showDate(data.github.through)}. Streaks are measured within each year.</p>
	  ${data.personal.training ? "<p>Training shows a dated snapshot of recorded running distance. Each month is rounded separately.</p>" : ""}
	 </div></details>`;
}
export function metrics(data, state, link = (x) => x) {
	const w = data.windows[state.period];
	return `<div class="stat-dashboard">
	  ${overview(data, w)}
	  <div class="stat-columns">
	   <section class="stat-card model-card"><div class="stat-card-top"><h2>By model</h2><span>Token share</span></div>${shares(w.models, short)}</section>
	   <section class="stat-card trend-card" data-trend>${trend(w, state.metric)}</section>
	  </div>
	  <div class="stat-columns">${timePanel(data, w)}${languagePanel(w)}</div>
	  <section class="stat-card stat-projects" id="projects" data-project-table>${projectTable(data, w, state, link)}</section>
	 </div>`;
}
export function statistics(data, state, link = (x) => x) {
	return `<a href="${link("/about/")}" class="crumb">${icon("back", 16)} About</a>
	  <header class="stats-header page-intro"><div><h1>Activity<span class="dot">.</span></h1>${stamp(data)}</div>
	   ${options("period", "Time period", ranges, state.period)}
	  </header>
	  <div data-metrics>${metrics(data, state, link)}</div>
	  <section id="github-history" data-history class="stat-card history-card">${historyChart(data.github, state)}</section>
	  <div class="calendar-area">
	    <section class="stat-card git-card" data-github>${githubGraph(data.github, state.year)}</section>
	    ${personalPanel(data.personal)}
	  </div>${methodology(data)}`;
}

import { historySeries, readMonth, historyMetrics, curve } from "./history.mjs";
import { esc, icon } from "../templates/icons.mjs";
import { digits, hours, percent, short, showDate, topShares, getCalendar } from "./format.mjs";

export function options(name, label, choices, selected) {
	return `<div class="stat-options" role="group" aria-label="${esc(label)}">${choices
		.map(
			([key, title]) =>
				`<button type="button" data-stat-action="${name}" value="${key}" aria-pressed="${selected === key}">${esc(title)}</button>`,
		)
		.join("")}</div>`;
}

export function shares(values, format, limit = 6) {
	const { items, total } = topShares(values, limit);
	if (!total) return `<p class="stat-empty">No data recorded in this period.</p>`;
	const cells = items.map(([name, value], i) => ({ name, value, color: name === "Other" ? 6 : i }));
	return `<div class="segments" aria-hidden="true">${cells
		.map(({ value, color }) => `<i class="swatch sw-${color}" style="flex:${value}"></i>`)
		.join("")}</div>
		<dl class="stat-shares">${cells
			.map(
				({ name, value, color }) => `<div>
		  <dt><i class="swatch sw-${color}"></i>${esc(name)}</dt><dd title="${esc(format === short ? digits(value) + " tokens" : hours(value, true))}">${esc(format(value))}</dd><dd>${percent(value, total)}</dd>
		</div>`,
			)
			.join("")}</dl>`;
}

function plot(label, kind, len, selected, text, inner) {
	return `<div class="stat-plot" role="slider" aria-label="${label}" tabindex="0" aria-valuemin="1" aria-valuemax="${len}" aria-valuenow="${selected + 1}" aria-valuetext="${esc(text)}" data-plot="${kind}">${inner}</div>`;
}
function barSeries(amounts, label, describe, kind) {
	if (!amounts.length || !amounts.some(([, n]) => n)) return '<p class="stat-empty">No activity for this period.</p>';
	const max = Math.max(...amounts.map(([, n]) => n));
	const last = amounts.length - 1;
	const text = describe(...amounts[last]);
	const bars = amounts
		.map(
			([date, n], i) => `<span data-point="${i}" data-text="${esc(describe(date, n))}"${i === last ? " data-current" : ""}>
		<i style="height:${((n * 100) / max).toFixed(4)}%"${n ? "" : ' class="flat"'}></i></span>`,
		)
		.join("");
	const ticks = [...new Set([0, Math.round(last / 2), last])].map((i) => `<span>${showDate(amounts[i][0], "axis")}</span>`).join("");
	return `<div class="plot-reading" data-reading>${esc(text)}</div>
	  <div class="activity-chart ${kind}">
	   ${plot(label, "series", amounts.length, last, text, bars)}
	   <div class="chart-labels" aria-hidden="true">${ticks}</div>
	  </div>`;
}

export function trend(w, mode) {
	const tokens = mode === "tokens";
	const title = w.period === "daily" ? "Daily activity" : "Monthly activity";
	const controls = options(
		"metric",
		"Chart metric",
		[
			["tokens", "Tokens"],
			["time", "Time"],
		],
		mode,
	);
	const head = `<div class="stat-card-top"><h2>${title}</h2>${controls}</div>`;
	const label = tokens ? "AI tokens by date" : "Time tracked by date";
	const text = (key, count) => `${showDate(key)} · ${tokens ? digits(count) + " tokens" : hours(count, true)}`;
	return head + barSeries(Object.entries(w[mode]), label, text, tokens ? "track-tokens" : "track-hours");
}

export function distanceSeries(training) {
	const values = training.months.map((n, i) => [training.from.slice(0, 4) + "-" + String(i + 1).padStart(2, "0"), n]);
	return barSeries(values, "Monthly training distance", (d, n) => showDate(d) + " · " + digitsKm(n) + " km", "track-hours");
}
export const digitsKm = (n) => n.toLocaleString("en-US", { maximumFractionDigits: 1 });

export function githubGraph(calendar, currentYear) {
	const { days, weeks, active, longest, count } = getCalendar(currentYear, calendar.years[currentYear]);
	const max = Math.max(...days.map((d) => d.n), 1);
	const years = Object.keys(calendar.years)
		.reverse()
		.filter((year) => calendar.years[year].some((n) => n) || year === currentYear);
	const months = [],
		cells = [];
	let lastMonth = -4;
	for (const [i, d] of days.entries()) {
		if (d.date.endsWith("-01") && d.col > lastMonth + 2 && d.col + 1 <= weeks) {
			lastMonth = d.col;
			months.push(
				`<span style="grid-column:${d.col}">${new Date(d.date).toLocaleDateString("en-GB", { month: "short", timeZone: "UTC" })}</span>`,
			);
		}
		const band = d.n ? Math.max(1, Math.ceil((5 * Math.log1p(d.n)) / Math.log1p(max))) : 0;
		const text = `${showDate(d.date)} · ${digits(d.n)} contribution${d.n === 1 ? "" : "s"}`;
		cells.push(
			`<span style="grid-column:${d.col};grid-row:${d.row}" data-point="${i}" data-text="${text}" class="density-${band}"${i === days.length - 1 ? " data-current" : ""}></span>`,
		);
	}
	const last = days.at(-1),
		selected = `${showDate(last.date)} · ${digits(last.n)} contribution${last.n === 1 ? "" : "s"}`;
	return `<div class="stat-card-top"><h2>${icon("github", 20)} GitHub contributions</h2>
	  <label class="stat-year"><span class="sr">Contribution year</span>
	    <select data-stat-year>${years.map((y) => `<option value="${y}"${y === currentYear ? " selected" : ""}>${y}</option>`).join("")}</select>${icon("down", 15)}
	  </label></div>
	  <div class="stat-grid-scroll"><div class="stat-calendar" style="--weeks:${Math.max(weeks, 53)}">
	    <div class="stat-months" aria-hidden="true">${months.join("")}</div>
	    ${plot("Contributions by day", "calendar", days.length, days.length - 1, selected, cells.join(""))}
	  </div></div>
	  <div class="plot-reading" data-reading>${selected}</div>
	  <dl class="github-totals">${[
			["Contributions", digits(count)],
			["Active days", digits(active)],
			["Longest streak", digits(longest) + (longest === 1 ? " day" : " days")],
		]
			.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`)
			.join("")}</dl>`;
}

export function historyChart(github, state) {
	const series = historySeries(github, state.history, state.view);
	const { latest, peak, points, scale, labels } = series;
	const image = `<svg class="history-curve" viewBox="0 0 960 240" preserveAspectRatio="none" aria-hidden="true">${curve(series, 960, 240, "history-area", "var(--blue)", "var(--line)")}</svg>`;
	const marks = points
		.map(
			(p, i) =>
				`<span data-point="${i}" data-text="${readMonth(p)}" ${p === latest ? "data-current" : ""} style="--dx:${p.x * 100}%;--dy:${p.y * 100}%"></span>`,
		)
		.join("");
	const title = series.name[0].toUpperCase() + series.name.slice(1);
	const controls = options("history", "GitHub history metric", historyMetrics, state.history);
	const mode = options(
		"view",
		"History display",
		[
			["cumulative", "Cumulative"],
			["monthly", "Monthly"],
		],
		state.view,
	);
	return `<div class="stat-card-top"><h2>${icon("github", 20)} GitHub history</h2>${controls}</div>
	  <dl class="history-totals">
	  <div><dt>${title}</dt><dd>${digits(series.total)}</dd></div>
	  <div><dt>${latest.month}${latest.open ? " so far" : ""}</dt><dd>+${digits(latest.count)}</dd></div>
	  ${peak?.count ? `<div><dt>Busiest full month</dt><dd>${peak.month} <span>+${digits(peak.count)}</span></dd></div>` : ""}
	  </dl>
	  <div class="history-area" style="--intervals:${Math.max(1, points.length - 1)}">
	   <div class="history-y" aria-hidden="true">${scale.map((v) => `<span style="top:${v.y * 100}%">${v.label}</span>`).join("")}</div>
	   ${plot(title + " by month", "history", points.length, points.length - 1, readMonth(latest), image + marks)}
	   <div class="history-x" aria-hidden="true">${labels.map((t) => `<span style="left:${t.x * 100}%">${t.label}</span>`).join("")}</div>
	  </div>
	  <div class="history-foot"><div class="plot-reading" data-reading>${readMonth(latest)}</div>${mode}</div>
	  <p class="stat-note">${series.start} – ${series.through}. ${state.history === "private" ? "GitHub counts private contributions across all activity types." : state.history === "commits" ? "Only commits that GitHub credits to this profile." : "All contributions from the GitHub calendar, including issues, pull requests and reviews."}${latest.open ? " The dashed segment covers the current, incomplete month." : ""}</p>`;
}

import { readFileSync } from "node:fs";
import { validateMonths } from "../data/history.mjs";
import { isDay as day } from "../data/calendar.mjs";
import { catalog } from "../data/work.mjs";
import { brandPath } from "../templates/ui.mjs";

// A closed public schema protects both the portable file and the hosted version.
// Reject unknown labels even when a collector is run on a different computer.
const load = (name) => JSON.parse(readFileSync(new URL("../data/" + name + ".json", import.meta.url), "utf8"));
const projects = Object.fromEntries(
	catalog
		.filter((p) => p.story || p.route.startsWith("/blog/"))
		.map((p) => [
			p.story?.slug ?? p.route.split("/").at(-2),
			{ name: p.name, route: p.route, image: p.icon ? brandPath(p.icon) : null },
		]),
);
const labels = JSON.parse(readFileSync(new URL("./labels.json", import.meta.url), "utf8"));
const models = new Set([...labels.models.map(([, label]) => label), "Other"]);
const languages = new Set([...labels.languages, "Other", "Unassigned"]);
const categories = new Set([...Object.values(labels.categories), "Other"]);
const sources = new Set(["pi", "claude", "codex", "agy"]);

function requireThat(condition) {
	if (!condition) throw Error("Invalid or unrecognized public activity data. Previous build retained.");
}
function fields(obj, keys) {
	requireThat(
		obj &&
			Object.getPrototypeOf(obj) === Object.prototype &&
			Object.keys(obj).length === keys.length &&
			keys.every((k) => Object.hasOwn(obj, k)),
	);
}
const count = (n) => Number.isSafeInteger(n) && n >= 0;
const series = (obj, valid) =>
	obj && Object.getPrototypeOf(obj) === Object.prototype && Object.entries(obj).every(([k, n]) => valid(k) && count(n));
const sum = (values) => values.reduce((a, b) => a + b, 0);

export function validateSnapshot(raw) {
	fields(raw, ["version", "collected", "sources", "firstAI", "firstTime", "lastTime", "dumpThrough", "timeout", "windows"]);
	requireThat(
		raw.version === 1 && /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\+00:00$/.test(raw.collected) && Number.isFinite(Date.parse(raw.collected)),
	);
	requireThat(
		[raw.firstAI, raw.firstTime, raw.lastTime, raw.dumpThrough].every(day) &&
			raw.firstTime <= raw.dumpThrough &&
			raw.dumpThrough <= raw.lastTime,
	);
	requireThat(count(raw.timeout) && raw.timeout > 0 && raw.timeout <= 120);
	requireThat(
		Object.getPrototypeOf(raw.sources) === Object.prototype && Object.entries(raw.sources).every(([k, d]) => sources.has(k) && day(d)),
	);
	fields(raw.windows, ["all", "7", "30", "90"]);
	for (const [id, w] of Object.entries(raw.windows)) {
		fields(w, [
			"from",
			"to",
			"period",
			"usage",
			"aiDays",
			"timeDays",
			"seconds",
			"models",
			"categories",
			"languages",
			"projects",
			"tokens",
			"time",
		]);
		requireThat(
			day(w.from) && day(w.to) && w.from <= w.to && w.to === raw.windows.all.to && w.period === (id === "all" ? "monthly" : "daily"),
		);
		requireThat(id === "all" || (Date.parse(w.to) - Date.parse(w.from)) / 86400000 === Number(id) - 1);
		requireThat(
			[w.aiDays, w.timeDays, w.seconds].every(count) && Array.isArray(w.usage) && w.usage.length === 6 && w.usage.every(count),
		);
		const periodKey = (k) => (w.period === "monthly" ? day(k + "-01") : day(k));
		requireThat(series(w.tokens, periodKey) && series(w.time, periodKey));
		requireThat(
			series(w.models, (k) => models.has(k)) &&
				series(w.categories, (k) => categories.has(k)) &&
				series(w.languages, (k) => languages.has(k)),
		);
		const total = sum(w.usage.slice(0, 4));
		requireThat(
			total === sum(Object.values(w.models)) && total === sum(Object.values(w.tokens)) && w.seconds === sum(Object.values(w.time)),
		);
		requireThat(Object.getPrototypeOf(w.projects) === Object.prototype);
		for (const [slug, metrics] of Object.entries(w.projects)) {
			requireThat(Object.hasOwn(projects, slug) && Array.isArray(metrics) && metrics.length === 7 && metrics.every(count));
		}
		for (let i = 0; i < 6; i++) requireThat(sum(Object.values(w.projects).map((p) => p[i])) <= w.usage[i]);
	}
	return raw;
}

export function personalFigures(input) {
	requireThat(
		input &&
			Object.getPrototypeOf(input) === Object.prototype &&
			Object.keys(input).every((k) => ["training", "listening"].includes(k)),
	);
	if (input.training) {
		const t = input.training;
		fields(t, ["from", "through", "activities", "kilometres", "months"]);
		requireThat(
			Array.isArray(t.months) &&
				t.months.length === Number(t.through.slice(5, 7)) &&
				t.months.every((n) => Number.isFinite(n) && n >= 0) &&
				Math.abs(sum(t.months) - t.kilometres) <= 0.05 * (t.months.length + 1),
		);
		requireThat(
			day(t.from) &&
				day(t.through) &&
				t.through >= t.from &&
				count(t.activities) &&
				t.activities > 0 &&
				Number.isFinite(t.kilometres) &&
				t.kilometres >= 0,
		);
	}
	if (input.listening) {
		const s = input.listening;
		fields(s, ["year", "minutes"]);
		requireThat(count(s.year) && s.year >= 2000 && s.year <= new Date().getUTCFullYear() && count(s.minutes) && s.minutes <= 527040);
	}
	return input;
}

export function yearsOfContributions(calendar) {
	fields(calendar, ["through", "days"]);
	requireThat(day(calendar.through) && series(calendar.days, day));
	const years = {};
	for (const [date, value] of Object.entries(calendar.days).sort()) {
		const year = date.slice(0, 4);
		const values = (years[year] ??= []);
		requireThat(values.length === (Date.parse(date) - Date.parse(year + "-01-01")) / 86400000 && date <= calendar.through);
		values.push(value);
	}
	requireThat(Object.hasOwn(calendar.days, calendar.through));
	return { through: calendar.through, years };
}
export function githubData(raw) {
	const { since, months, ...calendar } = raw;
	validateMonths(since, calendar.through, months);
	const github = yearsOfContributions(calendar);
	return { ...github, since, months };
}
export function activityData(snapshot = load("activity"), live = false) {
	return {
		...validateSnapshot(snapshot),
		live,
		projects,
		github: githubData(load("calendar")),
		personal: personalFigures(load("personal-totals")),
	};
}
export function payload(data) {
	return `window.dispatchEvent(new CustomEvent("scheit-activity",{detail:${JSON.stringify(data).replaceAll("<", "\\u003c")}}));\n`;
}

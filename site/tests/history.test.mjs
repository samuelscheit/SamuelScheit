import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { historySeries, readMonth, curve } from "../activity/history.mjs";
import { monthWindows, readMonths, validateMonths } from "../data/history.mjs";
import { activityData, githubData } from "../activity/public.mjs";
import { historyChart } from "../activity/charts.mjs";
import { activitySummary, defaults } from "../activity/views.mjs";
import { activityFigures, digits } from "../activity/format.mjs";

const raw = JSON.parse(readFileSync(new URL("../data/calendar.json", import.meta.url)));
const data = activityData();

test("GitHub windows are continuous through leap years, new years and a partial last month", () => {
	const periods = monthWindows("2023-12-17", "2024-03-05");
	assert.deepEqual(
		periods.map((x) => x.month),
		["2023-12", "2024-01", "2024-02", "2024-03"],
	);
	assert.equal(periods[0].from, "2023-12-17T00:00:00.000Z");
	assert.equal(periods[2].to, "2024-02-29T23:59:59.000Z");
	assert.equal(periods.at(-1).to, "2024-03-05T23:59:59.000Z");
	for (let i = 1; i < periods.length; i++) assert.equal(Date.parse(periods[i].from) - Date.parse(periods[i - 1].to), 1000);
	assert.equal(monthWindows("2025-02-28", "2025-02-28").length, 1);
	for (const invalid of ["2024-02-30", '2011-05-01">', null, "2007-12-31", "2024-04-04"])
		assert.throws(() => monthWindows(invalid, "2024-03-02"));
});

test("Batched history reads ask for two counts, recover from timeouts and reject partial results", () => {
	const batches = [];
	const fake = (fields) => {
		assert(!/repository|message|email|organization|nodes/i.test(fields));
		assert.match(fields, /private: restrictedContributionsCount/);
		assert.match(fields, /commits: totalCommitContributions/);
		const windows = [...fields.matchAll(/m(\d+): contributionsCollection\(from:"(\d{4})-(\d{2})/g)];
		batches.push(windows.length);
		if (windows.length > 3) throw new Error("resource limit");
		return {
			user: Object.fromEntries(windows.map(([, i, year, month]) => ["m" + i, { commits: Number(year), private: Number(month) }])),
		};
	};
	const range = ["2025-01-03", "2026-02-03"];
	const actual = readMonths(...range, fake);
	assert.equal(Math.max(...batches), 8);
	assert.equal(Object.keys(actual).length, 14);
	assert.deepEqual(actual["2026-02"], { commits: 2026, private: 2 });
	assert.throws(() => readMonths(...range, () => ({ user: {} })));
	assert.throws(
		() =>
			readMonths(...range, () => {
				throw new Error("authentication failure");
			}),
		/authentication/,
	);
	assert.throws(
		() =>
			readMonths("2024-03-01", "2024-03-02", () => {
				throw new Error("timeout");
			}),
		/timeout/,
	);
});

test("Calendar import exposes only the intended counts and refuses unrecognized fields", () => {
	for (const entry of [
		{ commits: 3, private: -1 },
		{ commits: null, private: 2 },
		{ commits: 3, private: 1, repo: "private-project" },
		{ commits: 0.3, private: 2 },
		{ commits: "1", private: 1 },
		{},
	]) {
		assert.throws(() => validateMonths("2024-03-01", "2024-03-02", { "2024-03": entry }));
	}
	const good = { "2024-03": { commits: 0, private: 1 } };
	validateMonths("2024-03-01", "2024-03-02", good);
	assert.throws(() => validateMonths("2024-03-01", "2024-03-02", { "2024-02": good["2024-03"] }));
	assert.throws(() => githubData({ ...raw, secret: "data" }));
	assert.throws(() => githubData({ ...raw, months: {} }));
});

test("Private contributions, commits and the calendar are independent series", () => {
	const gh = {
		since: "2024-01-01",
		through: "2024-03-08",
		months: { "2024-03": { commits: 22, private: 110 }, "2024-01": { commits: 4, private: 9 }, "2024-02": { commits: 5, private: 20 } },
		years: { 2024: Array(68).fill(1) },
	};
	const privateChart = historySeries(gh);
	assert.deepEqual(
		privateChart.points.map((x) => x.value),
		[9, 29, 139],
	);
	assert.equal(privateChart.peak.key, "2024-02");
	assert.equal(privateChart.latest.open, true);
	assert.equal(readMonth(privateChart.latest), "Mar 2024 so far · +110 · 139 total");
	const commits = historySeries(gh, "commits", "monthly");
	assert.deepEqual(
		commits.points.map((p) => p.value),
		[4, 5, 22],
	);
	assert.equal(commits.total, 31);
	const all = historySeries(gh, "all");
	assert.deepEqual(
		all.points.map((p) => p.count),
		[31, 29, 8],
	);
	assert.equal(all.total, 68);
	assert.throws(() => historySeries(gh, "constructor"));
	assert.throws(() => historySeries(gh, "private", "forecast"));
	assert.throws(() => historySeries({ ...gh, years: {} }, "all"));
});

test("Zero activity and a single month have a sensible scale and finite paths", () => {
	for (const date of ["2024-02-01", "2024-02-29"]) {
		const one = { through: date, since: "2024-02-01", months: { "2024-02": { private: 0, commits: 0 } } };
		const chart = historySeries(one);
		assert.equal(chart.points[0].x, 0.5);
		assert.equal(chart.points[0].y, 1);
		assert.equal(chart.latest.open, date.endsWith("01"));
		assert(!curve(chart, 900, 197, "g", "blue", "gray").match(/NaN|undefined|Infinity/));
		assert(!historyChart(one, defaults(data)).includes("Busiest full month"));
	}
});

test("The homepage summary and both chart modes reconcile to the selected GitHub records", () => {
	const sums = Object.values(data.github.months);
	const figures = activityFigures(data);
	const total = sums.reduce((acc, r) => acc + r.commits, 0);
	assert.equal(figures.find(([name]) => name === "GitHub commits")[1], digits(total));
	const about = activitySummary(data);
	assert(about.includes("/about/stats/") && about.includes(digits(total)));
	assert(!/history-curve|data-history|data-plot|contributionCalendar/.test(about));
	for (const metric of ["private", "commits", "all"]) {
		const cumulative = historySeries(data.github, metric);
		const monthly = historySeries(data.github, metric, "monthly");
		const expected =
			metric === "all" ? Object.values(raw.days).reduce((a, b) => a + b, 0) : sums.reduce((acc, r) => acc + r[metric], 0);
		assert.equal(cumulative.total, expected);
		assert.equal(monthly.total, expected);
		assert.equal(
			monthly.points.reduce((sum, p) => sum + p.value, 0),
			expected,
		);
		for (const p of cumulative.points) assert(p.x >= 0 && p.x <= 1 && p.y >= 0 && p.y <= 1);
	}
});

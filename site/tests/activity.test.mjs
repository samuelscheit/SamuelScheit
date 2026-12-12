import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { mkdtemp, mkdir, writeFile, rm, readFile, readdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { runInNewContext } from "node:vm";
import { calendarDays, calendarQuery } from "../data/calendar.mjs";
import { activityData, personalFigures, payload, validateSnapshot, yearsOfContributions } from "../activity/public.mjs";
import { publish, verifyPreview } from "../activity/live.mjs";
import { digits, hours, getCalendar, percent, short, tokens, topShares } from "../activity/format.mjs";
import { activitySummary, defaults, projectStats, stamp, statistics } from "../activity/views.mjs";

const raw = JSON.parse(readFileSync(new URL("../data/activity.json", import.meta.url)));
const data = activityData(raw);
const sum = (list) => list.reduce((a, b) => a + b, 0);

test("Each time window reconciles usage components, sources and daily or monthly charts", () => {
	for (const [key, w] of Object.entries(data.windows)) {
		assert.equal(sum(Object.values(w.models)), tokens(w.usage));
		assert.equal(sum(Object.values(w.tokens)), tokens(w.usage));
		assert.equal(sum(Object.values(w.time)), w.seconds);
		assert(w.aiDays <= w.usage[4]);
		assert(w.usage[5] <= w.usage[4]);
		assert(sum(Object.values(w.projects).map(tokens)) <= tokens(w.usage));
		for (const [slug, stats] of Object.entries(w.projects)) {
			assert.equal(stats.length, 7);
			assert(data.projects[slug]?.route?.startsWith("/"));
			assert(stats[5] <= stats[4]);
		}
		if (key !== "all") {
			assert.equal(Object.keys(w.tokens).length, Number(key));
			assert.equal(Object.keys(w.tokens).at(-1), w.to);
		}
		assert.equal(w.from <= w.to, true);
	}
	const windows = ["7", "30", "90", "all"].map((p) => data.windows[p]);
	for (let i = 1; i < windows.length; i++) {
		assert(windows[i].seconds >= windows[i - 1].seconds);
		windows[i].usage.forEach((value, k) => assert(value >= windows[i - 1].usage[k]));
	}
});

test("The public data boundary rejects paths, unlisted projects, free text, invalid dates and impossible counts", () => {
	const mutations = [
		(x) => {
			x.user = { email: "private" };
		},
		(x) => {
			x.sources.private = x.firstAI;
		},
		(x) => {
			x.windows.all.projects["client-name"] = Array(7).fill(1);
		},
		(x) => {
			x.windows.all.models["private-account"] = 0;
		},
		(x) => {
			x.windows.all.languages["/home/work/client/file.ts"] = 129;
		},
		(x) => {
			x.windows.all.categories["a private message"] = 1;
		},
		(x) => {
			x.windows.all.usage[0] = -1;
		},
		(x) => {
			x.windows.all.usage[6] = 100;
		},
		(x) => {
			x.windows.all.time["2024-13"] = 1;
		},
		(x) => {
			x.windows.all.usage[1]++;
		},
		(x) => {
			x.windows[7].from = x.firstAI;
		},
		(x) => {
			x.firstTime = "2023-02-29";
		},
		(x) => {
			x.windows.all.projects.tenorm[0] = Number.MAX_SAFE_INTEGER;
		},
		(x) => {
			x.windows.all.projects.tenorm[6] = Infinity;
		},
		(x) => {
			x.windows.all.projects.tenorm = [1];
		},
		(x) => {
			x.windows.all.seconds++;
		},
		(x) => {
			x.windows[30].tokens["2026-03-01"] = -1;
		},
		(x) => {
			x.version = 2;
		},
	];
	for (const mutate of mutations) {
		const copy = structuredClone(raw);
		mutate(copy);
		assert.throws(() => validateSnapshot(copy), undefined, String(mutate));
	}
	assert.throws(() => personalFigures({ training: { routes: [], coordinates: [24, 80] } }));
	assert.throws(() => personalFigures({ listening: { minutes: 1300, year: 2025, tracks: [] } }));
	assert.throws(() => personalFigures({ listening: { minutes: 900000, year: 2025 } }));
	assert.throws(() => personalFigures({ listening: { minutes: -3, year: 2025 } }));
	assert.throws(() => personalFigures({ training: { ...data.personal.training, months: [123] } }));
	assert.throws(() => yearsOfContributions({ through: "2026-01-01", days: { "2026-01-01": 1 }, events: [] }));
});

test("Calendar import retains leap days and refuses duplicate, gapped and incomplete responses", () => {
	const dates = ["2024-01-01", "2024-01-02", "2024-01-03"];
	const mock = (ds) => ({
		year2024: { contributionCalendar: { weeks: [{ contributionDays: ds.map((date, i) => ({ date, contributionCount: i })) }] } },
	});
	const calendar = calendarDays(mock(dates), 2024, dates.at(-1));
	assert.deepEqual(yearsOfContributions(calendar).years[2024], [0, 1, 2]);
	assert.throws(() => calendarDays(mock([...dates, dates[1]]), 2024, dates.at(-1)));
	assert.throws(() => calendarDays(mock([dates[0], dates[2]]), 2024, dates.at(-1)));
	assert.throws(() => calendarDays({}, 2024, dates.at(-1)));
	assert.throws(() => calendarQuery(2027, "2025-02-01"));
	assert(!/repository|email|organization/i.test(calendarQuery(2023, "2024-03-01")));
	const values = Array(366).fill(0);
	values[57] = 1;
	values[58] = 2;
	values[59] = 3;
	values[60] = 5;
	values[365] = 1;
	const cal = getCalendar("2024", values);
	assert.equal(cal.days[59].date, "2024-02-29");
	assert.equal(cal.days.at(-1).date, "2024-12-31");
	assert.deepEqual([cal.active, cal.longest, cal.count], [5, 4, 12]);
	assert.equal(getCalendar("2012", values).weeks, 54);
	assert.equal(getCalendar("2026", [0, 0, 0]).longest, 0);
});

test("Small, large, empty and rounded quantities keep a meaningful unit", () => {
	assert.equal(short(65), "65");
	assert.equal(short(15104936627), "15.1B");
	assert.equal(hours(0), "0 min");
	assert.equal(hours(15), "<1 min");
	assert.equal(hours(3599, true), "1 h");
	assert.equal(hours(59 * 3600 + 40 * 60, true), "59 h 40 min");
	assert.equal(percent(0, 0), "0%");
	assert.deepEqual(topShares({ b: 16, Other: 3, d: 4, c: 2 }, 3), {
		items: [
			["b", 16],
			["d", 4],
			["Other", 5],
		],
		total: 25,
	});
	const shares = topShares({ a: 5, b: 0, c: 1, d: 2, e: 3 }, 2);
	assert.equal(shares.items.length, 2);
	assert.equal(sum(shares.items.map(([, v]) => v)), 11);
	const empty = structuredClone(data);
	empty.windows.all.projects = {};
	assert.equal(projectStats(empty, "tenorm"), "");
	assert.equal(projectStats(data, "birthday-problem"), "");
	assert(!projectStats(data, "puppeteer-stream").includes("AI tokens"));
	assert(!projectStats(data, "puppeteer-stream").includes("token-parts"));
	assert(projectStats(data, "tenorm").includes(digits(tokens(data.windows.all.projects.tenorm))));
	const html = statistics(data, defaults(data));
	assert(!html.includes("Spotify") && !html.includes("listening-tile") && !html.includes("cosmic"));
	assert(!activitySummary(data).includes("Training"));
	assert(!activitySummary(data).includes("Spotify"));
	const future = { ...data, personal: personalFigures({ listening: { year: 2025, minutes: 1200 } }) };
	assert(statistics(future, defaults(future)).includes("1,200 minutes"));
});

test("Only a recent foreground update can claim to be live", () => {
	const now = Date.parse(data.collected);
	assert(!stamp(data, now).includes("is-live"));
	const live = { ...data, live: true };
	assert(stamp(live, now).includes("is-live"));
	assert(!stamp(live, now + 150000).includes("is-live"));
	assert(!stamp(live, now - 6000).includes("is-live"));
});

test("The live publisher writes an isolated activity file and fails safely for a different directory", async () => {
	const tmp = await mkdtemp(join(tmpdir(), "activity-test-"));
	try {
		await assert.rejects(verifyPreview(tmp));
		await mkdir(join(tmp, "about/stats"), { recursive: true });
		await writeFile(join(tmp, "about/stats/index.html"), "<html><title>unrelated</title></html>");
		await assert.rejects(verifyPreview(tmp));
		await writeFile(
			join(tmp, "about/stats/index.html"),
			'<link href="https://samuelscheit.com/about/stats/"><article data-activity="dashboard"></article><script data-activity-source></script>',
		);
		await verifyPreview(tmp);
		await publish(tmp, data);
		assert.deepEqual((await readdir(tmp)).sort(), ["about", "activity-data.js"]);
		const js = await readFile(join(tmp, "activity-data.js"), "utf8");
		assert.equal(js, payload(data));
		let received;
		runInNewContext(js, {
			window: {
				dispatchEvent: (e) => {
					received = e;
				},
			},
			CustomEvent: class {
				constructor(type, { detail }) {
					this.type = type;
					this.detail = detail;
				}
			},
		});
		assert.equal(received.type, "scheit-activity");
		assert.deepEqual(JSON.parse(JSON.stringify(received.detail)), data);
		assert(
			!/\/Users\/|api_key|rollout_path|agent_id|session_id|WAKATIME_|projects\.json|\.jsonl|\.sqlite|\.cfg|\.zst|wakatime-.*@/i.test(
				js,
			),
		);
	} finally {
		await rm(tmp, { recursive: true, force: true });
	}
});

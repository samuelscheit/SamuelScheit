import { digits, short, showDate } from "./format.mjs";

export const historyMetrics = [
	["private", "Private"],
	["commits", "Commits"],
	["all", "All activity"],
];
const labels = { private: "private contributions", commits: "commits", all: "contributions" };
const round = (n) => Math.round(n * 100) / 100;

function ticks(max) {
	// Four equally spaced grid lines with a round, exact top value.
	const unit = 10 ** Math.floor(Math.log10(Math.max(1, max / 4)));
	const step = unit * [1, 2, 2.5, 5, 10].find((n) => n * unit * 4 >= max && Number.isInteger(n * unit));
	return Array.from({ length: 5 }, (_, i) => ({ label: short(step * i), value: step * i, y: 1 - i / 4 }));
}
function axis(points) {
	if (points.length <= 24) {
		const step = Math.max(1, Math.ceil(points.length / 5));
		return points.filter((_, i) => !(i % step)).map((p) => ({ x: p.x, label: showDate(p.key, "axis") }));
	}
	const years = points.filter((p) => p.key.endsWith("-01"));
	const step = Math.max(1, Math.ceil(years.length / 10));
	return years.filter((_, i) => i % step === 0).map((p) => ({ x: p.x, label: p.key.slice(0, 4) }));
}
function calendarTotals(github) {
	const result = {};
	for (const [year, days] of Object.entries(github.years)) {
		for (const [index, value] of days.entries()) {
			const key = new Date(Date.UTC(+year, 0, index + 1)).toISOString().slice(0, 7);
			result[key] = (result[key] ?? 0) + value;
		}
	}
	return result;
}

export function historySeries(github, metric = "private", mode = "cumulative") {
	if (!Object.hasOwn(labels, metric) || !["cumulative", "monthly"].includes(mode)) throw Error("Unknown GitHub history measure");
	const all = metric === "all" ? calendarTotals(github) : null;
	const records = Object.entries(github.months).sort(([a], [b]) => a.localeCompare(b));
	const partial = new Date(Date.parse(github.through) + 86400000).getUTCDate() !== 1;
	let total = 0,
		peak;
	const points = records.map(([key, row], i) => {
		const count = all ? all[key] : row[metric];
		if (!Number.isSafeInteger(count) || count < 0) throw Error("Missing GitHub history values");
		total += count;
		const month = showDate(key, "month");
		const open = partial && i === records.length - 1;
		const point = {
			key,
			month,
			count,
			total,
			open,
			value: mode === "cumulative" ? total : count,
			x: records.length === 1 ? 0.5 : i / (records.length - 1),
		};
		if (!open && (!peak || peak.count < count)) peak = point;
		return point;
	});
	const scale = ticks(Math.max(0, ...points.map((p) => p.value)));
	for (const p of points) p.y = 1 - p.value / scale.at(-1).value;
	return {
		points,
		scale,
		metric,
		mode,
		labels: axis(points),
		name: labels[metric],
		total,
		peak,
		latest: points.at(-1),
		start: points[0].month,
		through: showDate(github.through),
	};
}

export function readMonth(p) {
	return `${p.month}${p.open ? " so far" : ""} · +${digits(p.count)} · ${digits(p.total)} total`;
}

// This geometry is shared by the accessible HTML plot and the static SVGs.
export function curve(series, width, height, id, stroke, grid) {
	const { points, scale, latest } = series;
	const xy = (p) => round(p.x * width) + "," + round(p.y * height);
	const line = points.map(xy);
	const end = latest.open && line.length > 1;
	const solid = end ? line.slice(0, -1) : line;
	const path = solid.join(" ");
	const extension = end ? `<path d="M${line.slice(-2).join(" ")}" stroke-dasharray="3 4" vector-effect="non-scaling-stroke"/>` : "";
	return `<defs><linearGradient id="${id}" x1="0" x2="0" y1="0" y2="1">
	<stop stop-color="${stroke}" stop-opacity=".17"/><stop offset="1" stop-color="${stroke}" stop-opacity=".015"/></linearGradient></defs>
	<g class="curve-grid" stroke="${grid}" fill="none">${scale.map((t) => `<path d="M0 ${round(t.y * height)}H${width}" vector-effect="non-scaling-stroke"/>`).join("")}</g>
	<path d="M${line.join(" ")} V${height} H${round(points[0].x * width)} Z" fill="url(#${id})"/>
	<g class="curve-line" fill="none" stroke="${stroke}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
	<path d="M${path}" vector-effect="non-scaling-stroke"/>${extension}</g>`;
}

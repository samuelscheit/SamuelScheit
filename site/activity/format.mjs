const integer = new Intl.NumberFormat("en-US");
const compact = new Intl.NumberFormat("en-US", { notation: "compact", maximumSignificantDigits: 3 });
export const digits = (n) => integer.format(n);
export const short = (n) => (n < 1000 ? digits(n) : compact.format(n));
export const tokens = (a) => a[0] + a[1] + a[2] + a[3];
export const percent = (part, total) => (total ? ((100 * part) / total).toFixed(1) + "%" : "0%");
export function hours(seconds, precise = false) {
	const minutes = Math.round(seconds / 60);
	if (!minutes) return seconds ? "<1 min" : "0 min";
	if (minutes < 60) return minutes + " min";
	const h = digits(precise ? Math.floor(minutes / 60) : Math.round(minutes / 60));
	return precise && minutes % 60 ? h + " h " + (minutes % 60) + " min" : h + " h";
}
const dateFormats = new Map();
export function showDate(value, shape = "full") {
	const key = shape + value.length;
	if (!dateFormats.has(key)) {
		const opts = { timeZone: "UTC", month: "short" };
		if (shape === "full" || shape === "month") opts.year = "numeric";
		if (value.length > 7 && shape !== "month") opts.day = "numeric";
		if (shape === "axis" && value.length === 7) opts.year = "2-digit";
		dateFormats.set(key, new Intl.DateTimeFormat("en-GB", opts));
	}
	const text = dateFormats.get(key).format(new Date(value.length === 7 ? value + "-01" : value));
	return shape === "axis" && value.length === 7 ? text.replace(/ (\d\d)$/, " ’$1") : text;
}
export function rangeLabel(from, to) {
	if (!from || !to || from > to) return "No coverage";
	return from === to ? showDate(to) : showDate(from, from.slice(0, 4) === to.slice(0, 4) ? "day" : "full") + " – " + showDate(to);
}
export function topShares(values, max = 6) {
	const all = Object.entries(values)
		.filter(([, n]) => n > 0)
		.sort((a, b) => b[1] - a[1]);
	const named = all.filter(([key]) => key !== "Other");
	const total = all.reduce((s, [, n]) => s + n, 0);
	const top = named.slice(0, all.length > max ? max - 1 : max);
	const rest = total - top.reduce((s, [, n]) => s + n, 0);
	if (rest) top.push(["Other", rest]);
	return { items: top, total };
}
export const ranges = [
	["7", "7 days"],
	["30", "30 days"],
	["90", "90 days"],
	["all", "All time"],
];
export function getCalendar(year, values) {
	const start = Date.UTC(Number(year), 0, 1);
	const offset = (new Date(start).getUTCDay() + 6) % 7;
	const weeks = Math.ceil((offset + values.length) / 7);
	let current = 0,
		longest = 0,
		active = 0,
		count = 0;
	const days = values.map((n, i) => {
		count += n;
		current = n ? current + 1 : 0;
		longest = Math.max(longest, current);
		if (n) active++;
		const date = new Date(start + i * 86400000).toISOString().slice(0, 10);
		return { date, n, col: Math.floor((i + offset) / 7) + 1, row: ((i + offset) % 7) + 1 };
	});
	return { days, weeks, active, longest, count };
}

export function activityFigures(data) {
	const { usage, seconds } = data.windows.all;
	const commits = Object.values(data.github.months).reduce((sum, month) => sum + month.commits, 0);
	return [
		["AI tokens", short(tokens(usage))],
		["Sessions", digits(usage[5])],
		["Tracked time", hours(seconds)],
		["GitHub commits", digits(commits)],
	];
}

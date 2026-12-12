import { author } from "./github.mjs";

export function isDay(s) {
	return (
		typeof s === "string" &&
		/^\d{4}-\d{2}-\d{2}$/.test(s) &&
		Number.isFinite(Date.parse(s)) &&
		new Date(s).toISOString().slice(0, 10) === s
	);
}

// A GitHub contribution can be a commit, pull request, review or issue. Keep
// the provider's dates and counts. We never request event bodies or repo names.
export function calendarQuery(firstYear, today) {
	const thisYear = Number(today.slice(0, 4));
	if (!Number.isInteger(firstYear) || firstYear < 2008 || firstYear > thisYear || !isDay(today)) {
		throw Error("Invalid contribution calendar range");
	}
	const years = [];
	for (let year = firstYear; year <= thisYear; year++) {
		const through = year === thisYear ? today : year + "-12-31";
		years.push(`year${year}: contributionsCollection(from:"${year}-01-01T00:00:00Z",to:"${through}T23:59:59Z") {
			contributionCalendar { weeks { contributionDays { date contributionCount } } }
		}`);
	}
	return `user(login:"${author}") { ${years.join("\n")} }`;
}

export function calendarDays(user, firstYear, today) {
	const days = {};
	for (let year = firstYear; year <= Number(today.slice(0, 4)); year++) {
		const source = user?.["year" + year]?.contributionCalendar;
		if (!source) throw Error("Incomplete GitHub calendar");
		for (const { date, contributionCount } of source.weeks.flatMap((w) => w.contributionDays)) {
			if (!date.startsWith(year + "-") || date > today) continue;
			if (!Number.isSafeInteger(contributionCount) || contributionCount < 0 || Object.hasOwn(days, date))
				throw Error("Invalid contribution calendar day");
			days[date] = contributionCount;
		}
	}
	for (let d = Date.parse(firstYear + "-01-01"); d <= Date.parse(today); d += 86400000) {
		const date = new Date(d).toISOString().slice(0, 10);
		if (!Object.hasOwn(days, date)) throw Error("Missing GitHub contribution day " + date);
	}
	return { through: today, days };
}

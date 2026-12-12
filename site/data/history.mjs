import { author } from "./github.mjs";
import { isDay } from "./calendar.mjs";

// GitHub contribution windows are inclusive. Start on account creation and
// close the current month at the last date represented by the calendar.
export function monthWindows(since, through) {
	if (!isDay(since) || !isDay(through) || since > through || since < "2008-01-01") throw Error("Invalid GitHub history dates");
	const windows = [];
	const end = Date.parse(through);
	let start = Date.parse(since);
	while (start <= end) {
		const date = new Date(start);
		const next = Date.UTC(date.getUTCFullYear(), date.getUTCMonth() + 1, 1);
		windows.push({
			month: date.toISOString().slice(0, 7),
			from: date.toISOString(),
			to: new Date(Math.min(next - 1000, end + 86399000)).toISOString(),
		});
		start = next;
	}
	return windows;
}

export function readMonths(since, through, query) {
	const intervals = monthWindows(since, through);
	const months = {};
	function fetchBatch(batch) {
		const fields = batch
			.map(
				({ from, to }, i) =>
					`m${i}: contributionsCollection(from:"${from}",to:"${to}") {
				commits: totalCommitContributions
				private: restrictedContributionsCount
			}`,
			)
			.join("\n");
		let result;
		try {
			result = query(`user(login:"${author}") { ${fields} }`).user;
		} catch (error) {
			// A busy month can push a year-sized query over GitHub's resource limit.
			if (batch.length === 1 || !/timeout|timed out|resource limit|502|504/i.test(String(error))) throw error;
			const middle = Math.floor(batch.length / 2);
			fetchBatch(batch.slice(0, middle));
			fetchBatch(batch.slice(middle));
			return;
		}
		for (const [i, { month }] of batch.entries()) {
			const entry = result?.["m" + i];
			months[month] = { commits: entry?.commits, private: entry?.private };
		}
	}
	for (let i = 0; i < intervals.length; i += 8) fetchBatch(intervals.slice(i, i + 8));
	validateMonths(since, through, months);
	return months;
}

export function validateMonths(since, through, months) {
	const expected = monthWindows(since, through);
	if (!months || Object.getPrototypeOf(months) !== Object.prototype || Object.keys(months).length !== expected.length)
		throw Error("Incomplete GitHub month series");
	for (const { month } of expected) {
		const row = months[month];
		if (
			!row ||
			Object.getPrototypeOf(row) !== Object.prototype ||
			Object.keys(row).length !== 2 ||
			![row.commits, row.private].every((n) => Number.isSafeInteger(n) && n >= 0)
		)
			throw Error("Invalid GitHub counts in " + month);
	}
}

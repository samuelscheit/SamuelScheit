import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, renameSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { readMonths } from "./history.mjs";
import { calendarDays, calendarQuery } from "./calendar.mjs";
import { author, histories, repository } from "./github.mjs";

// Refresh only the public repositories chosen by the author. A failed batch
// must never replace a complete catalog with partial or empty histories.
export function mergeFacts(rows, meta) {
	return rows.map((row, i) => {
		const selected = repository(row);
		if (!selected) return row;
		const data = meta["r" + i];
		if (!data || data.visibility !== "PUBLIC" || data.isPrivate !== false) throw Error("Check repository visibility for " + row.name);
		if (data.nameWithOwner.toLowerCase() !== (selected.owner + "/" + selected.name).toLowerCase()) {
			throw Error("Review renamed project " + row.name + " before updating its link");
		}
		const result = { ...row, archived: data.isArchived, tech: data.primaryLanguage?.name || row.tech };
		if (Object.hasOwn(row, "stars")) result.stars = data.stargazerCount;
		if (row.kind === "Contributions") {
			result.commits = data.defaultBranchRef?.target?.history?.totalCount;
			result.prs = meta["p" + i]?.issueCount;
			histories(result);
		}
		return result;
	});
}

function graphql(fields) {
	const result = JSON.parse(
		execFileSync("gh", ["api", "graphql", "--hostname", "github.com", "-f", "query=query { " + fields + " }"], {
			encoding: "utf8",
			timeout: 45000,
		}),
	);
	if (result.errors?.length || !result.data) throw Error("GitHub returned an incomplete result");
	return result.data;
}

function publish(file, text) {
	const tmp = new URL("./.refresh-" + process.pid + ".tmp", file);
	writeFileSync(tmp, text + "\n", { flag: "wx" });
	renameSync(tmp, file);
}

function update() {
	const file = new URL("./projects.json", import.meta.url);
	const rows = JSON.parse(readFileSync(file, "utf8"));
	const { id, createdAt } = graphql(`user(login:"${author}") { id createdAt }`).user;
	const first = Number(createdAt.slice(0, 4));
	const today = new Date().toISOString().slice(0, 10);
	const calendar = calendarDays(graphql(calendarQuery(first, today)).user, first, today);
	calendar.since = createdAt.slice(0, 10);
	calendar.months = readMonths(calendar.since, today, graphql);
	const queries = rows.flatMap((row, i) => {
		const repo = repository(row);
		if (!repo) return [];
		const contributed = row.kind === "Contributions";
		const commits = contributed
			? `defaultBranchRef { target { ... on Commit { history(first:1,author:{id:${JSON.stringify(id)}}) { totalCount } } } }`
			: "";
		const pulls = contributed
			? `p${i}:search(query:"repo:${repo.owner}/${repo.name} author:${author} is:pr",type:ISSUE,first:1) { issueCount }`
			: "";
		return [
			`r${i}:repository(owner:"${repo.owner}",name:"${repo.name}") { visibility isPrivate isArchived nameWithOwner primaryLanguage { name } stargazerCount ${commits} } ${pulls}`,
		];
	});
	const meta = {};
	for (let i = 0; i < queries.length; i += 10) Object.assign(meta, graphql(queries.slice(i, i + 10).join("\n")));
	const next = mergeFacts(rows, meta);
	publish(file, JSON.stringify(next, null, 2));
	publish(new URL("./calendar.json", import.meta.url), JSON.stringify(calendar));
	console.log(`Refreshed ${queries.length} repositories and ${Object.keys(calendar.months).length} months of GitHub history`);
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) update();

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, renameSync } from "node:fs";
import { pathToFileURL } from "node:url";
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

function update() {
	const file = new URL("./projects.json", import.meta.url);
	const rows = JSON.parse(readFileSync(file, "utf8"));
	const id = graphql(`user(login:"${author}") { id }`).user.id;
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
	const tmp = new URL("./.projects-" + process.pid + ".tmp", file);
	writeFileSync(tmp, JSON.stringify(next, null, 2) + "\n", { flag: "wx" });
	renameSync(tmp, file);
	console.log("Refreshed public facts for " + queries.length + " repositories");
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) update();

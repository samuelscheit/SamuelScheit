import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, renameSync } from "node:fs";
import { pathToFileURL } from "node:url";

// Look up only repositories already selected for the public site. A catalog
// destination may point at a filtered contribution history instead of the root.
export function repository(row) {
	if (!row.url.startsWith("https://github.com/")) return;
	const [owner, name] = new URL(row.url).pathname.split("/").slice(1);
	if (![owner, name].every((s) => s && /^[a-z0-9._-]+$/i.test(s))) return;
	return { owner, name };
}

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
		return result;
	});
}

function update() {
	const file = new URL("./projects.json", import.meta.url);
	const rows = JSON.parse(readFileSync(file, "utf8"));
	const queries = rows.flatMap((p, i) => {
		const id = repository(p);
		if (!id) return [];
		return [
			`r${i}: repository(owner:"${id.owner}", name:"${id.name}") { visibility isPrivate isArchived nameWithOwner primaryLanguage { name } stargazerCount }`,
		];
	});
	const result = JSON.parse(
		execFileSync("gh", ["api", "graphql", "--hostname", "github.com", "-f", "query=query { " + queries.join("\n") + " }"], {
			encoding: "utf8",
			timeout: 25000,
		}),
	);
	if (result.errors?.length) throw Error("GitHub returned an incomplete result");
	const next = mergeFacts(rows, result.data);
	const tmp = new URL("./.projects-" + process.pid + ".tmp", file);
	writeFileSync(tmp, JSON.stringify(next, null, 2) + "\n", { flag: "wx" });
	renameSync(tmp, file);
	console.log("Refreshed public facts for " + queries.length + " repositories");
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) update();

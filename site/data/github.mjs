export const author = "samuelscheit";

export function repository(row) {
	if (!row.url.startsWith("https://github.com/")) return;
	const [owner, name] = new URL(row.url).pathname.split("/").slice(1);
	if (![owner, name].every((s) => s && /^[a-z0-9._-]+$/i.test(s))) return;
	return { owner, name };
}

export function histories(row) {
	if (row.kind !== "Contributions") return [];
	const repo = repository(row);
	if (!repo) throw Error("Missing GitHub repository for " + row.name);
	const url = `https://github.com/${repo.owner}/${repo.name}`;
	const { prs, commits } = row;
	if (![prs, commits].every((n) => Number.isSafeInteger(n) && n >= 0) || !(prs + commits)) {
		throw Error("Review contribution history for " + row.name);
	}
	const links = [];
	if (prs) links.push({ count: prs, label: "pull request", href: url + "/pulls?q=is%3Apr+author%3A" + author, icon: "pull" });
	if (commits) links.push({ count: commits, label: "commit", href: url + "/commits?author=" + author, icon: "commit" });
	return links;
}

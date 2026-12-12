/** Foreground updater for an open static preview. No HTTP server, background
 * install, remote writes or login material in the exported files. */
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { readFile, rename, writeFile, rm } from "node:fs/promises";
import { resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { parseArgs } from "node:util";
import { activityData, payload } from "./public.mjs";

const run = promisify(execFile);
const here = fileURLToPath(new URL("../", import.meta.url));
export async function publish(folder, data) {
	const target = join(folder, "activity-data.js");
	const tmp = target + "." + process.pid + ".tmp";
	try {
		await writeFile(tmp, payload(data), { flag: "wx" });
		await rename(tmp, target);
	} finally {
		await rm(tmp, { force: true });
	}
}
export async function verifyPreview(folder) {
	const page = await readFile(join(folder, "about/stats/index.html"), "utf8");
	if (
		!page.includes('data-activity="dashboard"') ||
		!page.includes("https://samuelscheit.com/about/stats/") ||
		!page.includes("data-activity-source")
	)
		throw Error("Choose a generated Samuel Scheit portfolio directory.");
}

async function main() {
	const { values } = parseArgs({
		options: {
			output: { type: "string", default: join(here, "preview") },
			wakatime: { type: "string" },
			once: { type: "boolean" },
			open: { type: "boolean" },
		},
	});
	const folder = resolve(values.output);
	await verifyPreview(folder);
	const finish = new AbortController();
	for (const name of ["SIGINT", "SIGTERM", "SIGHUP"]) process.once(name, () => finish.abort());
	const args = ["-B", "activity/collect.py", "--stdout"];
	if (values.wakatime) args.push("--wakatime", resolve(values.wakatime));
	let current,
		opened = false;
	console.log(values.once ? "Refreshing local activity." : "Refreshing local activity every minute. Stop with Ctrl+C.");
	try {
		do {
			const started = Date.now();
			try {
				const { stdout, stderr } = await run("python3", args, { cwd: here, signal: finish.signal, maxBuffer: 4 * 1024 * 1024 });
				current = activityData(JSON.parse(stdout), !values.once);
				await publish(folder, current);
				if (values.open && !opened) {
					await run("/usr/bin/open", [join(folder, "about/stats/index.html")]);
					opened = true;
				}
				console.log(new Date().toLocaleTimeString(), stderr.trim());
			} catch (error) {
				if (finish.signal.aborted) break;
				if (values.once || !current) throw error;
				console.error("Update failed. Keeping the last successful sample.", error.message.split("\n")[0]);
				await publish(folder, { ...current, live: false });
			}
			if (values.once) break;
			await delay(Math.max(10000, 60000 - (Date.now() - started)), undefined, { signal: finish.signal }).catch((error) => {
				if (!finish.signal.aborted) throw error;
			});
		} while (!finish.signal.aborted);
	} finally {
		if (current?.live) await publish(folder, { ...current, live: false });
	}
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();

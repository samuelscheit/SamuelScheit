import { readFileSync } from "node:fs";
import { esc } from "./ui.mjs";
const dataset = (name) => JSON.parse(readFileSync(new URL("../../pages/blog/2025/bundestagswahl/" + name + ".json", import.meta.url)));
export function results() {
	const rows = dataset("list");
	const content = rows
		.map(({ wahlkreis, partei, bundesland_id, wahlkreis_id, bundesStimmen, wahlkreis_source, wahlkreisStimmen, diff }) => {
			if (!/^\d+$/.test(bundesland_id) || !/^\d+$/.test(wahlkreis_id)) throw Error("Missing district number for " + wahlkreis);
			if (new URL(wahlkreis_source).protocol !== "https:") throw Error("Unknown source protocol");
			const federal =
				"https://www.bundeswahlleiterin.de/bundestagswahlen/2025/ergebnisse/bund-99/land-" +
				bundesland_id +
				"/wahlkreis-" +
				wahlkreis_id +
				".html";
			return `<tr><th scope="row">${esc(wahlkreis)}</th><td>${esc(partei)}</td><td><a href="${esc(federal)}">${bundesStimmen}</a></td><td><a href="${esc(wahlkreis_source)}">${wahlkreisStimmen}</a></td><td>${diff}</td></tr>`;
		})
		.join("");
	return `<section class="election-data">
    <div><input id="district" type="search" aria-label="Wahlkreis oder Partei suchen" placeholder="Wahlkreis oder Partei suchen"><output id="found" for="district">${rows.length} Einträge</output></div>
    <div role="region" aria-label="Wahlergebnisse nach Wahlkreis" tabindex="0" class="table-wrap">
      <table><thead><tr><th>Wahlkreis</th><th>Partei</th><th>Bund</th><th>Wahlkreis</th><th>Differenz</th></tr></thead><tbody>${content}</tbody></table>
    </div>
  </section>`;
}
export function totals() {
	const rows = Object.entries(dataset("total")).sort((a, b) => b[1] - a[1]);
	const sum = rows.reduce((n, [, count]) => n + Math.abs(count), 0);
	return `<div class="table-wrap" aria-label="Gesamtdifferenzen nach Partei" role="region" tabindex="0"><table><thead><tr><th>Partei</th><th>Stimmen</th></tr></thead><tbody>${rows.map(([name, count]) => `<tr><th scope="row">${esc(name)}</th><td>${count}</td></tr>`).join("")}</tbody><tfoot><tr><th>Gesamt</th><td>${sum}</td></tr></tfoot></table></div>`;
}

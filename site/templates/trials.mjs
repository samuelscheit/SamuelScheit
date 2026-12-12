import { icon, outside } from "./ui.mjs";

// Published trial records. Values in each pair share a scale and a denominator.
const trials = [
	{
		name: "Limit shell output",
		commit: "0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7",
		labels: ["Usual instructions", "Output limit"],
		measures: [
			["Cost per user request", 0.743, 4.09, "$"],
			["Model turns per request", 7.89, 40.47],
			["Cost per model turn", 0.094, 0.101, "$"],
		],
		result: "Stopped after 79 sessions. The group with the new rule cost $3.35 more per user request.",
	},
	{
		name: "Use a cheaper model for delegated work",
		commit: "140d1021da8ba8cca56fa56d0ff97b4dcec4fc91",
		labels: ["Opus", "Sonnet"],
		measures: [
			["Cost per request", 6.79, 1.83, "$"],
			["Tool calls that failed", 2.9, 5.5, "%"],
		],
		result: "Stopped on November 22. In 50 sessions the cheaper model had nearly twice the rate of tool errors.",
	},
	{
		name: "Give delegated agents less thinking time",
		commit: "14c4860f0c065ccf9d5530b15fe34e0c5db5c322",
		labels: ["Medium", "Low"],
		measures: [
			["Cost per request", 2.11, 1.64, "$"],
			["Blind review score out of 10", 6.97, 5.74, "", 10],
		],
		result: "Stopped on November 24. Across 94 blind reviews the average score fell by 1.23 points.",
	},
];
function pairedBars(labels, [title, a, b, unit = "", max = Math.max(a, b)]) {
	const value = (v) => (unit === "$" ? "$" + v : v + unit);
	return `<div class="measure"><span>${title}</span>${[a, b]
		.map(
			(v, i) =>
				`<div class="measure-row"><span>${labels[i]}</span><div aria-hidden="true"><i style="width:${((v / max) * 100).toFixed(3)}%"></i></div><b>${value(v)}</b></div>`,
		)
		.join("")}</div>`;
}
const trial = ({ name, labels, measures, result, commit }) => `<figure class="trial">
    <div class="trial-title"><strong>${name}</strong><a href="https://github.com/samuelscheit/pi-harness/commit/${commit}" ${outside} aria-label="${commit.slice(0, 7)} · View experiment record for ${name}">${commit.slice(0, 7)} ${icon("external", 14)}</a></div>
    ${measures.map((m) => pairedBars(labels, m)).join("")}
    <figcaption>${result}</figcaption>
 </figure>`;

export const lab = {
	context: `<figure class="context-shares">
	<strong>Requests with at least 400,000 tokens of context</strong>
	${[
		["Share of model requests", 29.8],
		["Share of estimated cost", 47.5],
	]
		.map(
			([label, percent]) =>
				`<div><span>${label}</span><b>${percent}%</b><div aria-hidden="true"><i style="width:${percent}%"></i></div></div>`,
		)
		.join("")}
	<figcaption>65,342 of 219,434 model requests accounted for $9,996 of $21,034 at list prices. October 2 to November 12, 2026.</figcaption>
 </figure>`,
	prediction: `<figure class="forecast">
	<div><span>Estimated weekly cost of carrying shell output</span><strong>$4,500</strong></div>
	<div class="forecast-track" aria-hidden="true"><i></i></div>
	<div><span>Predicted saving from trimming it by 25%</span><strong>≈ $1,100</strong></div>
	<figcaption>November 21 · Forecast before the experiment</figcaption>
 </figure>`,
	budget: trial(trials[0]),
	quality: trials.slice(1).map(trial).join(""),
};

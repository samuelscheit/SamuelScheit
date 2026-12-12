import { activitySummary, defaults, metrics, projectStats, projectTable, stamp } from "../activity/views.mjs";
import { trend, githubGraph, historyChart } from "../activity/charts.mjs";

const source = document.querySelector("script[data-activity-source]");
const region = document.querySelector("[data-activity]");
const base = source.getAttribute("src").replace(/activity-data\.js(?:\?.*)?$/, "");
function link(value) {
	const [file, fragment] = value.slice(1).split("#");
	return base + file + (location.protocol === "file:" && file.endsWith("/") ? "index.html" : "") + (fragment ? "#" + fragment : "");
}
let data, state;
const key = region.dataset.activity;
const query = (sel) => region.querySelector(sel);
const period = () => data.windows[state.period];

function setPlot(plot, point) {
	if (!point) return;
	const last = plot.querySelector("[data-current]");
	if (last === point) return;
	last?.removeAttribute("data-current");
	point.dataset.current = "";
	plot.setAttribute("aria-valuenow", Number(point.dataset.point) + 1);
	plot.setAttribute("aria-valuetext", point.dataset.text);
	plot.closest(".stat-card").querySelector("[data-reading]").textContent = point.dataset.text;
}
function pointAt(event) {
	if (event.type === "pointermove" && event.pointerType === "mouse" && event.movementX === 0 && event.movementY === 0) return;
	const target = event.pointerType === "touch" ? document.elementFromPoint(event.clientX, event.clientY) : event.target;
	const point = target?.closest("[data-point]");
	if (point) setPlot(point.closest("[data-plot]"), point);
}
// Focusing a chart can scroll a bar under a stationary pointer. Only real
// pointer movement or a press should supersede a keyboard selection.
region.addEventListener("pointermove", pointAt);
region.addEventListener("pointerdown", pointAt);
region.addEventListener("keydown", (event) => {
	const plot = event.target.closest("[data-plot]");
	if (!plot) return;
	const i = Number(plot.getAttribute("aria-valuenow")) - 1;
	const last = Number(plot.getAttribute("aria-valuemax")) - 1;
	const vertical = plot.dataset.plot === "calendar";
	const next = {
		ArrowLeft: i - (vertical ? 7 : 1),
		ArrowRight: i + (vertical ? 7 : 1),
		ArrowUp: i + (vertical ? -1 : 1),
		ArrowDown: i + (vertical ? 1 : -1),
		Home: 0,
		End: last,
	};
	if (!Object.hasOwn(next, event.key)) return;
	event.preventDefault();
	const point = plot.querySelector(`[data-point="${Math.max(0, Math.min(last, next[event.key]))}"]`);
	setPlot(plot, point);
	if (vertical && point) point.scrollIntoView({ block: "nearest", inline: "nearest" });
});

function timeline() {
	query("[data-history]").innerHTML = historyChart(data.github, state);
}
function year() {
	const box = query("[data-github]");
	box.innerHTML = githubGraph(data.github, state.year);
	const scroll = box.querySelector(".stat-grid-scroll");
	scroll.scrollLeft = scroll.scrollWidth;
}
function projects() {
	query("[data-project-table]").innerHTML = projectTable(data, period(), state, link);
}
function range() {
	for (const b of region.querySelectorAll('[data-stat-action="period"]'))
		b.setAttribute("aria-pressed", String(b.value === state.period));
	query("[data-metrics]").innerHTML = metrics(data, state, link);
}
function selected() {
	const params = new URLSearchParams(location.search);
	for (const name of ["period", "metric", "order", "history", "view"]) {
		const value = params.get(name);
		if (Array.from(region.querySelectorAll(`[data-stat-action="${name}"]`)).some((b) => b.value === value)) state[name] = value;
	}
	if (Object.hasOwn(data.github.years, params.get("year"))) state.year = params.get("year");
	if (location.hash.startsWith("#project-")) state.allProjects = true;
}
function storeSelections() {
	const url = new URL(location.href),
		original = defaults(data);
	for (const k of ["period", "metric", "order", "year", "history", "view"]) {
		if (state[k] === original[k]) url.searchParams.delete(k);
		else url.searchParams.set(k, state[k]);
	}
	if (url.hash.startsWith("#project-")) url.hash = "";
	try {
		history.replaceState(null, "", url);
	} catch {}
}
function revealProject() {
	if (key !== "dashboard" || !location.hash.startsWith("#project-") || !data) return;
	if (!state.allProjects) {
		state.allProjects = true;
		projects();
	}
	const row = document.getElementById(location.hash.slice(1));
	if (row) requestAnimationFrame(() => row.scrollIntoView({ block: "center" }));
}
addEventListener("hashchange", revealProject);

region.addEventListener("click", (event) => {
	const b = event.target.closest("[data-stat-action]");
	if (!b || !state) return;
	const action = b.dataset.statAction;
	if (action === "more") state.allProjects = !state.allProjects;
	else state[action] = b.value;
	if (action === "period") range();
	if (action === "history" || action === "view") timeline();
	if (action === "metric") query("[data-trend]").innerHTML = trend(period(), state.metric);
	if (action === "order" || action === "more") projects();
	storeSelections();
	if (document.activeElement !== b) {
		query(`[data-stat-action="${action}"][value="${b.value}"]`)?.focus({ preventScroll: true });
		if (action === "more") query('[data-stat-action="more"]')?.focus({ preventScroll: true });
	}
});
region.addEventListener("change", (event) => {
	if (event.target.matches("[data-stat-year]")) {
		state.year = event.target.value;
		year();
		storeSelections();
		query("[data-stat-year]").focus({ preventScroll: true });
	}
});

function syncLabel() {
	const badge = query("[data-sync]");
	if (badge && data) badge.outerHTML = stamp(data);
}
let deferredRange = false;
region.addEventListener("focusout", () => {
	if (!deferredRange) return;
	queueMicrotask(() => {
		if (deferredRange && !query("[data-metrics]").contains(document.activeElement)) {
			deferredRange = false;
			range();
		}
	});
});
function paint(fresh) {
	if (!fresh || fresh.version !== 1) return;
	const first = !data;
	const historyChanged = !first && JSON.stringify(data.github) !== JSON.stringify(fresh.github);
	const changed = first ? region.dataset.version !== fresh.collected : data.collected !== fresh.collected || historyChanged;
	data = fresh;
	if (key === "dashboard") {
		if (first) {
			state = defaults(data);
			selected();
			timeline();
			range();
			year();
			revealProject();
		} else if (changed) {
			// A live reading should leave an active keyboard control alone.
			const panel = query("[data-metrics]");
			deferredRange = panel.contains(document.activeElement);
			if (!deferredRange) range();
		}
		if (historyChanged) {
			if (!new URLSearchParams(location.search).has("year") || !Object.hasOwn(data.github.years, state.year))
				state.year = defaults(data).year;
			for (const [selector, refresh] of [
				["[data-history]", timeline],
				["[data-github]", year],
			]) {
				const box = query(selector);
				if (box.contains(document.activeElement)) box.addEventListener("focusout", refresh, { once: true });
				else refresh();
			}
		}
		syncLabel();
	} else if (changed) {
		const open = query("details")?.open;
		const focus = region.contains(document.activeElement) ? document.activeElement.tagName.toLowerCase() : "";
		region.innerHTML = key === "about" ? activitySummary(data, link) : projectStats(data, key, link);
		if (open && query("details")) query("details").open = true;
		if (focus) query(focus)?.focus({ preventScroll: true });
	}
}
addEventListener("scheit-activity", ({ detail }) => paint(detail));

// A small, same-origin sidecar works on static hosting and from Finder.
// The local foreground process writes it atomically. No local server or secrets.
let pending = false,
	checked = Date.now();
function requestFresh() {
	syncLabel();
	if (document.hidden || pending || Date.now() - checked < 15000) return;
	checked = Date.now();
	pending = true;
	const script = document.createElement("script");
	const url = new URL(source.src);
	url.searchParams.set("sample", String(Math.floor(checked / 20000)));
	script.src = url.toString();
	script.onload = script.onerror = () => {
		pending = false;
		script.remove();
	};
	document.head.append(script);
}
setInterval(requestFresh, location.protocol === "file:" ? 20000 : 60000);
document.addEventListener("visibilitychange", requestFresh);
addEventListener("pageshow", (event) => {
	if (event.persisted) requestFresh();
});

(() => {
	const catalog = document.getElementById("catalog");
	if (!catalog) return;
	const norm = (text) => text.normalize("NFKD").toLowerCase().replace(/\p{M}/gu, "");
	const filterButtons = [...document.querySelectorAll("[data-filter]")];
	const search = document.querySelector(".catalog-search input");
	const switcher = document.querySelector(".view-switch");
	const order = document.getElementById("sort-contributions");
	const list = catalog.querySelector(".contribution-list");
	const defaults = [...list.children];
	const byName = (a, b) => a.dataset.project.localeCompare(b.dataset.project, "en");
	const sorting = {
		featured: null,
		recent: (a, b) => b.dataset.year - a.dataset.year || byName(a, b),
		name: byName,
		prs: (a, b) => b.dataset.prs - a.dataset.prs || b.dataset.commits - a.dataset.commits || byName(a, b),
		commits: (a, b) => b.dataset.commits - a.dataset.commits || byName(a, b),
	};
	const groups = [...catalog.querySelectorAll("[data-group]")].map((group) => ({
		group,
		grid: group.querySelector(".all-projects"),
		count: group.querySelector(".group-count"),
		items: [...group.querySelectorAll("[data-project]")].map((node) => ({
			node,
			text: norm(node.dataset.search),
			kind: node.dataset.kind,
			story: node.dataset.story === "true",
		})),
	}));
	const more = document.getElementById("more");
	const total = document.getElementById("result-count");
	const reset = document.querySelector("[data-reset]");
	const pageSize = 17;
	const state = { filter: "All", view: "grid", limit: pageSize };
	function sortRows() {
		const compare = sorting[order.value];
		list.replaceChildren(...(compare ? [...defaults].sort(compare) : defaults));
	}
	function restore() {
		const params = new URLSearchParams(location.search);
		search.value = params.get("q") || "";
		state.filter = filterButtons.find((b) => b.dataset.filter.toLowerCase() === params.get("type"))?.dataset.filter || "All";
		state.view = params.get("view") === "list" ? "list" : "grid";
		state.limit = Number.isSafeInteger(history.state?.limit) ? Math.max(pageSize, history.state.limit) : pageSize;
		order.value = Object.hasOwn(sorting, params.get("sort")) ? params.get("sort") : "featured";
		sortRows();
		draw();
	}
	function draw() {
		const terms = norm(search.value.trim()).split(/\s+/).filter(Boolean);
		const limited = state.view === "grid" && state.filter === "All" && !terms.length;
		let matches = 0,
			grids = 0;
		for (const { group, items, grid, count } of groups) {
			let n = 0;
			const paged = group.contains(more);
			for (const item of items) {
				const accepted = state.filter === "All" || state.filter === item.kind || (state.filter === "Stories" && item.story);
				const found = accepted && terms.every((w) => item.text.includes(w));
				if (found) n++;
				item.node.hidden = !found || (paged && limited && n > state.limit);
			}
			group.hidden = !n;
			matches += n;
			if (count) count.textContent = n;
			if (grid) {
				grids += n;
				grid.classList.toggle("filtered", !!terms.length || state.filter === "Stories");
				grid.classList.toggle("as-list", state.view === "list");
			}
			if (paged) {
				more.parentElement.hidden = !limited || state.limit >= n;
				more.nextElementSibling.textContent = Math.min(state.limit, n) + " of " + n + " projects";
			}
		}
		for (const b of filterButtons) b.setAttribute("aria-pressed", String(b.dataset.filter === state.filter));
		const other = state.view === "list" ? "grid" : "list";
		switcher.hidden = !grids;
		switcher.dataset.view = other;
		switcher.title = "Switch to " + other;
		switcher.setAttribute("aria-label", switcher.title);
		total.textContent = matches + (matches === 1 ? " result" : " results");
		reset.closest("section").hidden = matches !== 0;
	}
	function update() {
		const next = new URL(location.href);
		for (const [key, value] of [
			["type", state.filter !== "All" ? state.filter.toLowerCase() : ""],
			["q", search.value.trim()],
			["view", state.view === "list" ? "list" : ""],
			["sort", order.value !== "featured" ? order.value : ""],
		]) {
			if (value) next.searchParams.set(key, value);
			else next.searchParams.delete(key);
		}
		try {
			history.replaceState({ limit: state.limit }, "", next);
		} catch {}
		draw();
	}
	for (const button of filterButtons)
		button.onclick = () => {
			state.filter = button.dataset.filter;
			state.limit = pageSize;
			update();
		};
	order.onchange = () => {
		sortRows();
		update();
		if (list.getBoundingClientRect().top < 0) list.parentElement.scrollIntoView({ block: "start" });
	};
	search.oninput = () => {
		state.limit = pageSize;
		update();
	};
	switcher.onclick = () => {
		state.view = switcher.dataset.view;
		update();
	};
	more.onclick = () => {
		const first = document.querySelector("#own-projects [data-project][hidden]");
		state.limit += 12;
		update();
		if (first) {
			first.focus({ preventScroll: true });
			first.scrollIntoView({ block: "nearest" });
		}
	};
	reset.onclick = () => {
		search.value = "";
		state.filter = "All";
		state.limit = pageSize;
		update();
		search.focus();
	};
	document.addEventListener("keydown", (e) => {
		if (e.key === "/" && !e.ctrlKey && !e.metaKey && !e.altKey && !e.target.closest("input,textarea,select,[contenteditable]")) {
			e.preventDefault();
			search.focus();
			search.select();
		}
		if (e.key === "Escape" && e.target === search && search.value) {
			e.preventDefault();
			search.value = "";
			update();
		}
	});
	addEventListener("pageshow", (event) => {
		if (event.persisted) restore();
	});
	restore();
})();

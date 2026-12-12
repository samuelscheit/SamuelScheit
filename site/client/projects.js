(() => {
	const grid = document.getElementById("catalog");
	if (!grid) return;
	const norm = (text) => text.normalize("NFKD").toLowerCase().replace(/\p{M}/gu, "");
	const filterButtons = [...document.querySelectorAll("[data-filter]")];
	const search = document.querySelector(".catalog-search input");
	const switcher = document.querySelector(".view-switch");
	const items = [...grid.querySelectorAll("[data-project]")].map((node) => ({
		node,
		text: norm(node.dataset.search),
		kind: node.dataset.kind,
		story: node.dataset.story === "true",
	}));
	const more = document.getElementById("more");
	const total = document.getElementById("result-count");
	const reset = document.querySelector("[data-reset]");
	const pageSize = 17;
	const state = { filter: "All", view: "grid", limit: pageSize };
	function restore() {
		const params = new URLSearchParams(location.search);
		search.value = params.get("q") || "";
		state.filter = filterButtons.find((b) => b.dataset.filter.toLowerCase() === params.get("type"))?.dataset.filter || "All";
		state.view = params.get("view") === "list" ? "list" : "grid";
		state.limit = Number.isSafeInteger(history.state?.limit) ? Math.max(pageSize, history.state.limit) : pageSize;
		draw();
	}
	function draw() {
		const terms = norm(search.value.trim()).split(/\s+/);
		const filtered = state.filter !== "All" || !!search.value.trim();
		const list = state.view === "list";
		const selected = items.filter((item) => {
			const accepted = state.filter === "All" || state.filter === item.kind || (state.filter === "Stories" && item.story);
			return accepted && terms.every((w) => item.text.includes(w));
		});
		const show = list || filtered ? selected.length : Math.min(state.limit, selected.length);
		const visible = new Set(selected.slice(0, show));
		for (const item of items) item.node.hidden = !visible.has(item);
		grid.classList.toggle("filtered", filtered);
		grid.classList.toggle("as-list", list);
		for (const b of filterButtons) b.setAttribute("aria-pressed", String(b.dataset.filter === state.filter));
		const other = list ? "grid" : "list";
		switcher.dataset.view = other;
		switcher.title = "Switch to " + other;
		switcher.setAttribute("aria-label", switcher.title);
		more.hidden = show === selected.length;
		total.textContent = selected.length + (selected.length === 1 ? " project" : " projects");
		more.parentElement.hidden = selected.length === 0;
		more.nextElementSibling.textContent = show === selected.length ? total.textContent : show + " of " + selected.length + " projects";
		reset.closest("section").hidden = selected.length !== 0;
		return selected;
	}
	function update() {
		const next = new URL(location.href);
		for (const [key, value] of [
			["type", state.filter !== "All" ? state.filter.toLowerCase() : ""],
			["q", search.value.trim()],
			["view", state.view === "list" ? "list" : ""],
		]) {
			if (value) next.searchParams.set(key, value);
			else next.searchParams.delete(key);
		}
		try {
			history.replaceState({ limit: state.limit }, "", next);
		} catch {}
		return draw();
	}
	for (const button of filterButtons)
		button.onclick = () => {
			state.filter = button.dataset.filter;
			state.limit = pageSize;
			update();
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
		const index = state.limit;
		state.limit += 12;
		const first = update()[index]?.node;
		if (first) {
			first.tabIndex = -1;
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

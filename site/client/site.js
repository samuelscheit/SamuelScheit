(() => {
	const root = document.documentElement;
	const theme = document.querySelector(".theme-toggle");
	function themeLabel() {
		theme.setAttribute("aria-label", root.dataset.theme === "dark" ? "Switch to light mode" : "Switch to dark mode");
	}
	themeLabel();
	theme.onclick = () => {
		root.classList.add("changing-theme");
		root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
		themeLabel();
		try {
			localStorage.setItem("scheit.theme", root.dataset.theme);
		} catch {}
		void root.offsetWidth;
		root.classList.remove("changing-theme");
	};
	const header = document.querySelector(".masthead");
	const button = header.querySelector(".mobile-nav");
	function openMenu(open) {
		header.classList.toggle("open", open);
		button.setAttribute("aria-expanded", String(open));
		button.setAttribute("aria-label", open ? "Close menu" : "Menu");
	}
	button.onclick = () => openMenu(!header.classList.contains("open"));
	document.addEventListener("keydown", (e) => {
		if (e.key === "Escape" && header.classList.contains("open")) {
			openMenu(false);
			button.focus();
		}
	});
	document.addEventListener("click", (e) => {
		if (!header.contains(e.target) || e.target.closest("nav a")) openMenu(false);
	});
	header.addEventListener("focusout", (e) => {
		if (e.relatedTarget && !header.contains(e.relatedTarget)) openMenu(false);
	});
	matchMedia("(max-width:750px)").addEventListener("change", () => openMenu(false));
	const status = document.getElementById("status");
	for (const control of document.querySelectorAll("[data-copy]")) {
		control.onclick = async () => {
			const content = control.dataset.copy || control.closest("pre")?.querySelector("code").textContent;
			try {
				await navigator.clipboard.writeText(content);
				control.classList.add("copied");
				status.textContent = "Copied to clipboard";
				setTimeout(() => {
					control.classList.remove("copied");
					status.textContent = "";
				}, 1700);
			} catch {
				const text = control.closest("pre")?.querySelector("code") || control.previousElementSibling;
				if (!text) return;
				const range = document.createRange();
				range.selectNodeContents(text);
				window.getSelection().removeAllRanges();
				window.getSelection().addRange(range);
				status.textContent = "Selected for copying";
			}
		};
	}
})();

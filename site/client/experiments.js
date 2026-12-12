(() => {
	const results = [
		[["Team A", "2"], ["Team B", "1"], ["Format", "Best of 3"], "A series has two sides. Each map can also have its own score."],
		[
			["Placement", "4th"],
			["Points", "42"],
			["Eliminations", "7"],
			"A lobby has many participants. The result is a placement with points and eliminations.",
		],
		[
			["Grid position", "8th"],
			["Finish", "3rd"],
			["Best lap", "1:32.4"],
			"A race needs both the starting grid and the finishing order. A lap time tells another part of the story.",
		],
	];
	const number = (n) => n.toLocaleString("en-US");
	const demos = {
		birthday(box, _, n) {
			const pairs = (n * (n - 1)) / 2;
			let log = 0;
			for (let j = 1; j < n; j++) log += Math.log1p(-j / 365);
			const values = [-Math.expm1(log), -Math.expm1(-pairs / 365)];
			box.querySelector("output").value = n;
			box.querySelectorAll(".birthday-lines>div").forEach((el, i) => {
				const pc = 100 * values[i];
				el.querySelector("strong").textContent = pc.toFixed(2) + "%";
				el.querySelector("i").style.setProperty("--chance", pc + "%");
			});
			box.querySelector(".experiment-note").textContent =
				number(pairs) +
				" possible " +
				(pairs === 1 ? "pair" : "pairs") +
				". The two calculations differ by " +
				((values[0] - values[1]) * 100).toFixed(3) +
				" percentage points.";
		},
		match(box, i) {
			const result = results[i];
			box.querySelectorAll(".example-score>div").forEach((col, j) => {
				col.querySelector("small").textContent = result[j][0];
				col.querySelector("strong").textContent = result[j][1];
			});
			box.querySelector(".experiment-note").textContent = result[3];
		},
		bench(box, i) {
			const values = i ? [52, 164, 196] : [442, 4417, 4165];
			box.querySelectorAll(".bench-chart>div").forEach((bar, j) => {
				bar.querySelector("i").style.setProperty("--pct", (values[j] / Math.max(...values)) * 100 + "%");
				bar.querySelector("b").textContent = number(values[j]) + (i ? "" : " ms");
			});
		},
		motion(box, _, n) {
			const label = (v) => v + " screen" + (v === 1 ? "" : "s");
			box.querySelector("output").value = label(n);
			box.querySelector(".prepared-screens").style.width = Math.min(n, 2) * 20 + "%";
			box.querySelector(".destination").style.left = n * 20 + "%";
			box.querySelector(".experiment-note").textContent =
				n > 2
					? "The list prepares two extra screens. The predicted stop is still " + label(n) + " away."
					: n === 0
						? "The list has no extra rows to prepare."
						: "The list prepares " + n + " extra screen" + (n === 1 ? "" : "s") + ".";
		},
		tiles(box, _, n) {
			const side = 2 ** n;
			box.querySelector("output").value = n;
			box.querySelector("#tile-dimension").textContent = number(side) + " × " + number(side);
			box.querySelector("#tile-count").textContent = number(side ** 2);
			box.querySelector("#pixel-count").textContent = number(side ** 2 * 1e6);
			box.querySelector(".tile-figure").style.setProperty("--cells", Math.min(24, side));
			const coverage = 4 ** (Number(box.querySelector("input").max) - n);
			box.querySelector(".experiment-note").textContent =
				coverage === 1
					? "At full resolution, each tile contains one million original pixels. Zoom out one step to combine four neighboring tiles."
					: n === 0
						? "One tile now represents the entire world. Each pixel summarizes " + number(coverage) + " original pixels."
						: "A single tile now covers the same area as " +
							number(coverage) +
							" full-resolution tiles. Zoom out again and it covers " +
							number(coverage * 4) +
							".";
		},
		dispatch(box, i) {
			box.querySelectorAll(".dispatch-result").forEach((el, j) => {
				el.hidden = i !== j;
			});
		},
		frames(box, i) {
			box.toggleAttribute("data-stalled", i === 0);
		},
	};
	for (const box of document.querySelectorAll("[data-demo]")) {
		const controls = Array.from(box.querySelectorAll("[data-choice]"));
		const input = box.querySelector("input[type=range]");
		const update = () =>
			demos[box.dataset.demo](
				box,
				controls.findIndex((b) => b.ariaPressed === "true"),
				Number(input?.value),
			);
		for (const b of controls)
			b.onclick = () => {
				for (const btn of controls) btn.ariaPressed = String(btn === b);
				update();
			};
		if (input) input.oninput = update;
		update();
	}
})();
(() => {
	const input = document.getElementById("district");
	if (input) {
		const rows = [...document.querySelectorAll(".election-data tbody tr")].map((row) => [
			row,
			(row.cells[0].textContent + " " + row.cells[1].textContent).toLocaleLowerCase("de"),
		]);
		input.oninput = () => {
			const parts = input.value.trim().toLocaleLowerCase("de").split(/\s+/);
			let n = 0;
			for (const [tr, label] of rows) {
				tr.hidden = !parts.every((q) => label.includes(q));
				if (!tr.hidden) n++;
			}
			document.querySelector("#found").textContent = n + (n === 1 ? " Eintrag" : " Einträge");
			document.querySelector(".election-data .table-wrap").scrollTop = 0;
		};
	}
	const toc = [...document.querySelectorAll('.article-toc a[href^="#"]:not(.to-top)')];
	if (toc.length) {
		const targets = toc.map((link) => document.getElementById(link.hash.slice(1)));
		let last = -1,
			queued = false;
		function update() {
			queued = false;
			let current = targets.findLastIndex((t) => t && t.getBoundingClientRect().top <= Math.max(98, innerHeight * 0.27));
			if (current === -1) current = 0;
			if (current === last) return;
			toc.forEach((a, i) => {
				if (current === i) a.setAttribute("aria-current", "location");
				else a.removeAttribute("aria-current");
			});
			last = current;
		}
		function tick() {
			if (!queued) {
				queued = true;
				requestAnimationFrame(update);
			}
		}
		addEventListener("scroll", tick, { passive: true });
		addEventListener("resize", tick);
		update();
	}
})();
(() => {
	const shots = document.querySelectorAll(".product-shot img,.evidence img");
	if (!shots.length || !window.HTMLDialogElement) return;
	const dialog = document.createElement("dialog");
	dialog.className = "image-dialog";
	dialog.setAttribute("aria-label", "Image detail");
	const button = document.createElement("button");
	button.type = "button";
	button.className = "icon-button";
	button.setAttribute("aria-label", "Close image");
	button.append(document.querySelector(".mobile-nav .i-close").cloneNode(true));
	const img = new Image();
	dialog.append(button, img);
	document.body.append(dialog);
	for (const shot of shots) {
		const zoom = document.createElement("button");
		zoom.type = "button";
		zoom.className = "image-open";
		zoom.setAttribute("aria-label", "Enlarge " + shot.alt);
		shot.replaceWith(zoom);
		zoom.append(shot);
		zoom.onclick = () => {
			img.src = shot.src;
			img.alt = shot.alt;
			dialog.showModal();
		};
	}
	dialog.onclick = () => dialog.close();
})();

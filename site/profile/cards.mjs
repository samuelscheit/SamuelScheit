import { glyph, group, link, picture, text } from "./graphics.mjs";
import { featured } from "../data/work.mjs";

// Compose the portfolio's five covers from their original transparent artwork.
// Geometry is in the same 960-unit grid for the full page and README tiles.
const covers = {
	tenorm: { colors: ["#ffebdc", "#ffceb0", "#572414"], image: [210, 36, 307], lines: [20, 18], pattern: "stripes" },
	myrodex: { colors: ["#251141", "#7926f2", "#ffffff"], image: [219, -26, 293], lines: [17, 17], pattern: "dots" },
	nativeview: { colors: ["#edf3ff", "#b5ccff", "#10265a"], image: [123, 66, 210], lines: [20], pattern: "grid" },
	respond: { colors: ["#fff1bc", "#ffcc48", "#31220c"], image: [125, 69, 205], lines: [22], pattern: "rings" },
	spacebar: { colors: ["#eae8ff", "#c4bfff", "#2a214e"], image: [118, 78, 230], lines: [25, 21], pattern: "dots" },
};
export const gap = 15;
export const width = 960;
export const cards = featured.map((row, i) => {
	const large = i < 2;
	const w = large ? (width - gap) / 2 : (width - gap * 2) / 3;
	return { ...row, large, w, h: large ? 252 : 236, x: (w + gap) * (large ? i : i - 2), y: large ? 0 : 252 + gap };
});
export const gridHeight = cards.at(-1).h + cards.at(-1).y;
function texture(shape, id, ink, w, h) {
	if (shape === "rings") {
		return Array.from(
			{ length: 10 },
			(_, i) => `<circle cx="238" cy="169" r="${22 * (i + 1)}" stroke="#f59b27" fill="none" stroke-opacity=".35"/>`,
		).join("");
	}
	const tile = shape === "grid" ? 30 : shape === "stripes" ? 9 : 15;
	const fill =
		shape === "dots"
			? `<circle cx="2" cy="2" r="1.1" fill="${ink}" opacity=".28"/>`
			: `<path d="${shape === "grid" ? "M0 0H30V30" : "M0 0V9"}" fill="none" stroke="${ink}" stroke-opacity=".13"/>`;
	const rotate = shape === "stripes" ? "-45" : shape === "grid" ? "-28" : "0";
	return `<pattern id="texture-${id}" patternUnits="userSpaceOnUse" width="${tile}" height="${tile}" patternTransform="rotate(${rotate})">${fill}</pattern>
	  <rect width="${w}" height="${h}" fill="url(#texture-${id})"/>`;
}
function linesOf(summary, limits) {
	const lines = [""];
	for (const word of summary.split(" ")) {
		const last = lines.at(-1),
			limit = limits[lines.length - 1] ?? limits.at(-1);
		if (last.length && last.length + word.length + 1 > limit) lines.push(word);
		else lines[lines.length - 1] = (last + " " + word).trim();
	}
	return lines;
}

export function projectCover(card, url, site = false) {
	const { w, h, story, name, large } = card,
		id = story.slug;
	const {
		image: [x, y, side],
		colors: [a, b, ink],
		lines,
		pattern,
	} = covers[id];
	const pad = large ? 24 : 21,
		arrow = large ? 34 : 30;
	const content = `<defs>
	  <linearGradient id="bg-${id}" x1="0" y1="0" x2="1" y2=".6"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>
	  <clipPath id="clip-${id}"><rect width="${w}" height="${h}" rx="21"/></clipPath>
	  <linearGradient id="fade-${id}" x1=".2" y1=".1" x2=".95" y2=".6"><stop stop-color="black"/><stop offset="1" stop-color="white"/></linearGradient>
	  <mask id="mask-${id}"><rect width="${w}" height="${h}" fill="url(#fade-${id})"/></mask>
	  <filter id="shadow-${id}" x="-.3" y="-.3" width="1.6" height="1.6"><feDropShadow dx="0" dy="13" stdDeviation="10" flood-color="#201744" flood-opacity=".22"/></filter>
	 </defs>
	<g clip-path="url(#clip-${id})">
	 <rect width="${w}" height="${h}" fill="url(#bg-${id})"/>
	 <g mask="url(#mask-${id})">${texture(pattern, id, ink, w, h)}</g>
	 ${picture("/media/art/" + id + ".webp", x, y, side, `class="illustration" filter="url(#shadow-${id})"`)}
	 <g class="cover-copy">
	  ${text(pad, large ? 51 : 45, name, large ? 31 : 26, 610, ink, -0.052)}
	  ${linesOf(story.summary, lines)
			.map((line, i) => text(pad, (large ? 81 : 72) + i * 21, line, large ? 17 : 15.5, 460, ink, -0.019))
			.join("")}
	  ${text(pad, h - 25, site ? "Read story" : "View project", 15, 560, ink, -0.02)}
	  ${glyph("arrow", pad + (site ? 82 : 96), h - 39, 17, ink)}
	 </g>
	 <g class="cover-small">${text(large ? 26 : 20, large ? 62 : 49, name, large ? 42 : 34, 620, ink, -0.05)}</g>
	 <g class="round-arrow" transform="translate(${w - arrow - pad + 2} ${pad - 2})">
	  <circle r="${arrow / 2}" cx="${arrow / 2}" cy="${arrow / 2}" fill="${ink}" opacity=".09"/>
	  ${glyph("external", 6, 6, arrow - 12, ink)}
	 </g>
	</g>
	<rect x=".6" y=".6" width="${w - 1.2}" height="${h - 1.2}" rx="21" stroke="${ink}" stroke-opacity=".08" fill="none"/>`;
	return link(url, name, w, h, content, 21);
}
export function projectGrid(urls, site) {
	return cards.map((card) => group(card.x, card.y, projectCover(card, urls[card.story.slug], site))).join("");
}
export const coverStyle = `
	.cover-small{display:none}
	.illustration{transition:transform .2s ease-out}
	a:hover .illustration,a:focus .illustration{transform:translateY(-5px)}
	@media(prefers-reduced-motion:reduce){.illustration{transition:none}a:hover .illustration,a:focus .illustration{transform:none}}`;
export const tileStyle = (large) =>
	coverStyle +
	`
	@media(max-width:${large ? 260 : 180}px){
	 .cover-copy{display:none}.cover-small{display:inline}
	 .round-arrow{display:none}
	 .illustration{transform:${large ? "translate(-25px,22px)" : "translate(-53px,-2px)"}}
	}`;

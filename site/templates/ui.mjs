import { readdirSync } from "node:fs";
const strokes = {
	bubble: '<path d="M7 3.5h10a4 4 0 0 1 4 4V14a4 4 0 0 1-4 4H9l-5.8 3 .6-4.6A4 4 0 0 1 3 14V7.5a4 4 0 0 1 4-4Z" fill="currentColor" stroke="none"/>',
	pull: '<circle cx="6" cy="5" r="2.5"/><circle cx="6" cy="19" r="2.5"/><circle cx="18" cy="19" r="2.5"/><path d="M6 7.5v9M18 16.5V9a4 4 0 0 0-4-4h-2m3-3-3 3 3 3"/>',
	commit: '<circle cx="12" cy="12" r="4.6"/><path d="M2 12h5.4M16.6 12H22"/>',
	car: '<path d="M4.5 10 6 5.5Q6.5 4 8 4h8q1.5 0 2 1.5l1.5 4.5M2 9l2 1h16l2-1M4 10l-1 2v5q0 1 1 1h16q1 0 1-1v-5l-1-2M5 18v2M19 18v2M6.5 14h2m7 0h2"/>',
	key: '<path d="M13 13.5A6 6 0 1 0 10.5 11L3 18.5V22h4v-3h3v-2.5z"/><circle cx="17" cy="7" r="1"/>',
	arrow: '<path d="M4 12h16m-7-7 7 7-7 7"/>',
	back: '<path d="M20 12H4m7 7-7-7 7-7"/>',
	external: '<path d="M5.5 18.5 18 6M6 6h12v12"/>',
	down: '<path d="m6 9 6 6 6-6"/>',
	search: '<circle cx="10.6" cy="10.6" r="6.8"/><path d="m16 16 5 5"/>',
	mail: '<rect x="2.5" y="4.5" width="19" height="15" rx="3"/><path d="m3 6 9 7 9-7"/>',
	copy: '<rect x="8" y="8" width="13" height="13" rx="3"/><path d="M15 5V4a2 2 0 0 0-2-2H5a3 3 0 0 0-3 3v8a2 2 0 0 0 2 2h1"/>',
	check: '<path d="m4 12 5 5L20 6"/>',
	sun: '<circle cx="12" cy="12" r="4.3"/><path d="M12 1v2.5M12 20.5V23M1 12h2.5M20.5 12H23M4.2 4.2 6 6M18 18l1.8 1.8M4.2 19.8 6 18M18 6l1.8-1.8"/>',
	moon: '<path d="M20.9 14.2A9.1 9.1 0 0 1 9.8 3.1a9.1 9.1 0 1 0 11.1 11.1Z"/>',
	rss: '<path d="M4 4c9 0 16 7 16 16M4 11c5.1 0 9 3.9 9 9"/><circle cx="5" cy="19" r="1.5" fill="currentColor"/>',
	clock: '<circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>',
	grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
	list: '<path d="M3 5.5h2M3 12h2M3 18.5h2M9 5.5h12M9 12h12M9 18.5h12"/>',
	link: '<path d="m9 15 6-6m-4.8-2.8 1.5-1.5a5.4 5.4 0 0 1 7.6 7.6l-1.5 1.5m-4 4-1.5 1.5a5.4 5.4 0 0 1-7.6-7.6l1.5-1.5"/>',
	menu: '<path d="M3 8h18M3 16h18"/>',
	close: '<path d="m6 6 12 12M6 18 18 6"/>',
	star: '<path d="m12 2.5 3.1 6.1 6.8 1-5 4.9 1.2 6.8-6.1-3.2-6.1 3.2 1.2-6.8-5-4.9 6.8-1Z"/>',
	code: '<path d="m7 6-6 6 6 6M17 6l6 6-6 6M14 3l-4 18"/>',
	book: '<path d="M12 6Q6 2 2 5v14q4-3 10 1 6-4 10-1V5q-5-3-10 1v14"/>',
	up: '<path d="M12 20V4m-7 7 7-7 7 7"/>',
	document: '<path d="M13 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8zM13 2v6h7M8 13h8M8 17h6"/>',
};
const brands = {
	github: '<path fill="currentColor" stroke="none" d="M12 .7a11.5 11.5 0 0 0-3.64 22.41c.58.1.79-.25.79-.55v-2.14c-3.21.7-3.89-1.36-3.89-1.36-.52-1.34-1.28-1.69-1.28-1.69-1.04-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.02 1.76 2.7 1.25 3.36.96.11-.75.4-1.26.74-1.55-2.57-.29-5.27-1.29-5.27-5.72 0-1.27.45-2.3 1.19-3.1-.12-.29-.52-1.47.11-3.06 0 0 .97-.31 3.17 1.18a10.94 10.94 0 0 1 5.78 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.77.11 3.06.74.8 1.19 1.83 1.19 3.1 0 4.44-2.71 5.43-5.28 5.71.42.36.78 1.06.78 2.14v3.16c0 .31.21.66.8.55A11.5 11.5 0 0 0 12 .7Z"/>',
	linkedin:
		'<path fill="currentColor" stroke="none" d="M20.5 1.5h-17a2 2 0 0 0-2 2v17a2 2 0 0 0 2 2h17a2 2 0 0 0 2-2v-17a2 2 0 0 0-2-2ZM8 19.3H4.9V9.2H8v10.1ZM6.45 7.8a1.8 1.8 0 1 1 0-3.6 1.8 1.8 0 0 1 0 3.6ZM19.4 19.3h-3.1v-5c0-1.2 0-2.7-1.66-2.7s-1.9 1.28-1.9 2.61v5.09H9.7V9.2h2.94v1.38h.04a3.3 3.3 0 0 1 2.98-1.64c3.18 0 3.74 2.09 3.74 4.81Z"/>',
	x: '<path fill="currentColor" stroke="none" d="M18.8 2h3.36l-7.34 8.38L23.46 22H16.7l-5.3-6.92L5.33 22H1.95l7.88-9L1.55 2H8.5l4.8 6.35L18.8 2Zm-1.19 18h1.86L7.49 3.85H5.5Z"/>',
};
export function icon(name, size = 20) {
	const shape = strokes[name] ?? brands[name];
	if (!shape) throw new Error("Missing icon " + name);
	return `<svg aria-hidden="true" class="i i-${name}" viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${shape}</svg>`;
}
export const esc = (value) =>
	String(value).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
export const mail = "contact@samuelscheit.com";
export const socials = {
	github: ["GitHub", "https://github.com/samuelscheit"],
	linkedin: ["LinkedIn", "https://www.linkedin.com/in/samuel-scheit-343436247/"],
	x: ["X", "https://x.com/SamuelScheit"],
};
export const outside = 'target="_blank" rel="noopener noreferrer"';
const monogram =
	'<svg aria-hidden="true" class="monogram" width="42" height="42" viewBox="0 0 48 48" fill="none" stroke="currentColor" stroke-width="7"><path d="M24 2v44M2 24h44" transform="rotate(-12 24 24)"/><path d="M24 2v44M2 24h44" transform="rotate(33 24 24)"/></svg>';
export const heading = (name, link, label) =>
	`<div class="section-top"><h2>${name}</h2>${link ? `<a href="${link}" class="text-link">${label} ${icon("arrow", 17)}</a>` : ""}</div>`;
const brandFiles = new Map(readdirSync(new URL("../media/brand/", import.meta.url)).map((name) => [name.split(".")[0], name]));
export function badge(id) {
	const file = brandFiles.get(id);
	if (!file) throw Error("Missing branding for " + id);
	return `<img class="brand-icon" src="/media/brand/${file}" alt="" width="24" height="24">`;
}
export function nav(active) {
	const sections = [
		["Home", "/"],
		["Projects", "/projects/"],
		["Writing", "/writing/"],
		["About", "/about/"],
	];
	return `<header class="masthead wrap">
    <a class="brand" href="/" aria-label="Samuel Scheit, home">${monogram}</a>
    <nav id="navigation" aria-label="Main">${sections.map(([title, url]) => `<a${active === title ? ' aria-current="page"' : ""} href="${url}">${title}</a>`).join("")}</nav>
    <div class="head-actions"><button class="icon-button theme-toggle" type="button" aria-label="Switch to dark mode" title="Toggle theme">${icon("sun", 20)}${icon("moon", 20)}</button>
    <a class="head-email" href="mailto:${mail}">Get in touch ${icon("external", 16)}</a>
    <button class="icon-button mobile-nav" aria-controls="navigation" aria-label="Menu" aria-expanded="false">${icon("menu", 22)}${icon("close", 22)}</button></div>
  </header>`;
}
export function footer() {
	return `<footer class="wrap footer" id="contact"><div class="sign-off">
    <h2>What are you building?</h2>
    <p>I’d love to hear about a hard problem you’re working on.</p>
    <div class="copy-line"><a class="text-link" href="mailto:${mail}">${mail} ${icon("external", 17)}</a><button type="button" class="icon-button" data-copy="${mail}" aria-label="Copy email address" title="Copy email">${icon("copy", 16)}${icon("check", 16)}</button></div>
    </div><div class="colophon"><span>© ${new Date().getUTCFullYear()} Samuel Scheit</span><div>${Object.entries(socials)
		.map(([id, [label, url]]) => `<a href="${url}" ${outside} aria-label="${label}">${icon(id, 18)}</a>`)
		.join(
			"",
		)}<a href="/feed.xml" aria-label="RSS feed">${icon("rss", 18)}</a><a href="#top" aria-label="Back to top">${icon("up", 19)}</a></div></div></footer><span class="sr" role="status" id="status"></span>`;
}

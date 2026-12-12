import { readdirSync } from "node:fs";
import { esc, icon } from "./icons.mjs";
export { esc, icon };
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
export function brandPath(id) {
	const file = brandFiles.get(id);
	if (!file) throw Error("Missing branding for " + id);
	return "/media/brand/" + file;
}
export function badge(id) {
	return `<img class="brand-icon" src="${brandPath(id)}" alt="" width="24" height="24">`;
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

import { readFileSync } from "node:fs";
import { esc, icon } from "../templates/icons.mjs";
import { brandPath } from "../templates/ui.mjs";
import { intro, now } from "../data/home.mjs";

const resources = new Map();
export function resource(url) {
	if (!resources.has(url)) {
		const bytes = readFileSync(new URL(".." + url, import.meta.url));
		const type = url.endsWith(".woff2") ? "font/woff2" : url.endsWith(".svg") ? "image/svg+xml" : "image/webp";
		resources.set(url, `data:${type};base64,${bytes.toString("base64")}`);
	}
	return resources.get(url);
}

const palette = {
	light: ["#1b1b1d", "#46464c", "#65656d", "#314ff5", "#e4e4e5", "#fdfdfc"],
	dark: ["#f7f6f5", "#cfced2", "#acabb3", "#91a5ff", "#343439", "#141416"],
};
function themeStyles(theme) {
	const [ink, mid, muted, blue, line, paper] = palette[theme];
	return `.ink{fill:${ink};color:${ink}}.mid{fill:${mid};color:${mid}}.muted{fill:${muted};color:${muted}}.blue{fill:${blue};color:${blue}}.rule,.curve-grid{stroke:${line}}.curve-line{stroke:${blue}}.paper{fill:${paper};color:${paper}}.end-point{stroke:${paper};fill:${blue}}.tile-line{stroke:${line};fill:none}a:focus .hit{stroke:${blue};stroke-width:3}a:hover .linked,a:focus .linked{fill:${blue};color:${blue}}`;
}
const license = readFileSync(new URL("../fonts/geist-license.txt", import.meta.url), "utf8");
export function svg({ title, description, width, height, body, theme = "auto", paper = false, css = "" }) {
	return `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" role="${paper ? "group" : "img"}" aria-labelledby="name description" lang="en"${paper ? ' style="display:block;max-width:100%;height:auto;margin:0 auto"' : ""}>
	<title id="name">${esc(title)}</title>
	<desc id="description">${esc(description)}</desc>
	<metadata>${esc(license)}</metadata>
	<style>
	 @font-face{font-family:Geist;src:url("${resource("/fonts/geist.woff2")}") format("woff2");font-weight:100 900;font-style:normal}
	 text{font-family:Geist,-apple-system,BlinkMacSystemFont,"Segoe UI",Arial,sans-serif}
	 .hit{fill:transparent;pointer-events:all}
	 a{text-decoration:none;cursor:pointer}
	 ${themeStyles(theme === "dark" ? "dark" : "light")}
	 ${theme === "auto" ? "@media (prefers-color-scheme:dark){" + themeStyles("dark") + "}" : ""}
	 ${css}
	</style>
	${paper ? '<rect class="paper" width="100%" height="100%"/>' : ""}
	${body}
</svg>\n`;
}

export const group = (x, y, body, extra = "") => `<g transform="translate(${x} ${y})" ${extra}>${body}</g>`;
export const text = (x, y, string, size = 18, weight = 460, fill = "ink", tracking = -0.024, attrs = "") =>
	`<text x="${x}" y="${y}" font-size="${size}" font-weight="${weight}" letter-spacing="${tracking}em" ${fill.startsWith("#") ? `fill="${fill}"` : `class="${fill}"`} ${attrs}>${esc(string)}</text>`;
export const rule = (y, width) => `<path class="rule" d="M0 ${y}h${width}"/>`;
export function picture(url, x, y, width, extra = "") {
	return `<image x="${x}" y="${y}" width="${width}" height="${width}" xlink:href="${resource(url)}" ${extra}/>`;
}
export function glyph(name, x, y, size, fill = "ink") {
	const cls = fill.startsWith("#") ? `color="${fill}"` : `class="${fill}"`;
	return group(x, y, icon(name, size), cls);
}
export function link(url, label, width, height, content, rx = 5) {
	if (!url) return content;
	return `<a href="${esc(url)}" aria-label="${esc(label)}"><title>${esc(label)}</title>${content}<rect class="hit" x="1.5" y="1.5" rx="${rx}" width="${width - 3}" height="${height - 3}"/></a>`;
}
function portrait(x, y, side) {
	const z = side / 180;
	return `<g transform="translate(${x} ${y}) scale(${z})">
	  <defs>
	   <linearGradient id="warm" x2="1" y2="1"><stop stop-color="#ffbf3b"/><stop offset="1" stop-color="#ff5c2a"/></linearGradient>
	   <clipPath id="frame"><rect x="6" y="6" width="168" height="168" rx="14"/></clipPath>
	   <filter id="shade" x="-35%" y="-35%" width="180%" height="190%"><feDropShadow dx="0" dy="10" stdDeviation="9" flood-color="#141a36" flood-opacity=".17"/></filter>
	  </defs>
	  <rect x="-7" y="4" width="180" height="180" fill="url(#warm)" rx="18" transform="rotate(-7 90 90)"/>
	  <g transform="rotate(6 90 90)"><rect width="180" height="180" fill="white" rx="19" filter="url(#shade)"/>
	   ${picture("/media/photo/samuel-scheit.webp", 6, 6, 168, 'clip-path="url(#frame)"')}</g>
	  <path stroke="currentColor" fill="none" stroke-width="4" stroke-linecap="round" class="blue" d="M174-10l4-16m8 22 13-15m-4 23 16-4"/>
	</g>`;
}
export function introduction({ compact = false, linked = false, urls = {} } = {}) {
	const { name, lead, start, prefix, hook, end } = intro;
	const heading = `<text class="ink linked" x="0" y="${compact ? 71 : 82}" font-size="${compact ? 48 : 72}" font-weight="600" letter-spacing="-.061em">${esc(name)}<tspan class="blue" dx="3" font-size="${compact ? 12 : 17}" letter-spacing="0">●</tspan></text>`;
	if (compact)
		return (
			heading +
			text(2, 106, lead, 19, 450, "mid") +
			text(2, 145, "samuelscheit.com", 17, 560, "blue") +
			glyph("external", 149, 130, 19, "blue") +
			portrait(370, 30, 108)
		);
	const copy = heading + text(3, 126, lead + " " + start, 22, 450, "mid") + text(3, 157, prefix + " " + hook + " " + end, 22, 450, "mid");
	const labels = now
		.map((p, i) => {
			const name = p.name + (i === 0 ? "," : i === 2 ? "." : "");
			const at = [160, 270, 423][i];
			return group(
				at,
				178,
				link(
					linked ? urls[p.story.slug] : null,
					p.name,
					i === 2 ? 125 : 109,
					34,
					picture(brandPath(p.icon), 3, 6, 21) + text(31, 23, name, 17.5, 560, "ink linked"),
				),
			);
		})
		.join("");
	return (
		link(linked ? urls.home : null, "Samuel Scheit’s website", 660, 171, copy) +
		text(3, 201, "Currently building", 17.5, 450, "muted") +
		labels +
		text(385, 201, "and", 17.5, 450, "muted") +
		group(704, 0, link(linked ? urls.about : null, "About Samuel Scheit", 206, 214, portrait(25, 23, 172)))
	);
}

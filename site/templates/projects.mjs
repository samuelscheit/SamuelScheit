import { readFileSync } from "node:fs";
import { icon, esc, heading, badge, outside } from "./ui.mjs";
import { catalog, featured, stories } from "../data/work.mjs";
const keyFor = (item) =>
	item.name
		.toLowerCase()
		.normalize("NFD")
		.replace(/[\u0300-\u036f]/g, "")
		.replace(/[^a-z0-9]+/g, "-");
const glyphs = JSON.parse(readFileSync(new URL("../data/glyphs.json", import.meta.url)));
function mark(project) {
	if (project.icon) return badge(project.icon);
	const paths = glyphs[project.glyph];
	if (!paths) throw new Error("Missing artwork for " + project.name);
	return `<span aria-hidden="true" class="brand-fallback" data-tone="${project.order % 7}"><svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${paths}</svg></span>`;
}
const dataFor = (p) =>
	`data-project="${keyFor(p)}" data-kind="${p.kind}" data-year="${p.year}" data-story="${/^\/(?:projects|blog)\//.test(p.route) && !p.route.includes("#")}" data-search="${esc([p.name, p.desc, p.tech, p.year, p.story?.title, p.story?.category, p.story?.role, p.kind === "Contributions" ? new URL(p.url).pathname : "", p.name === "Baileys" ? "WhatsApp" : "", p.name === "Phishing Support" ? "phishing.support" : ""].filter(Boolean).join(" "))}"`;

export function artwork(slug, priority = false) {
	return `<div class="artwork art-${slug}" aria-hidden="true">
    <div class="art-pattern"></div><img src="/media/art/${slug}.webp" width="1080" height="1080" alt=""${priority ? ' fetchpriority="high"' : ' loading="lazy"'} decoding="async">
  </div>`;
}
function tile(project, i = 0, collection = false) {
	const { story } = project;
	return `<a href="${project.route}" class="project-tile cover cover-${story.slug}" ${collection ? dataFor(project) : ""}>
   ${artwork(story.slug, i < 2)}
   <div class="cover-text">
     <h3>${esc(project.name)}</h3>
     <p>${esc(story.summary)}</p>
   </div>
   <span class="open-arrow">${icon("external", 21)}</span>
   <span class="cover-link">Read story ${icon("arrow", 15)}</span>
 </a>`;
}
function smallCard(p) {
	const internal = p.route.startsWith("/");
	const type = p.route.startsWith("/about/") ? "Read more" : "Read story";

	const banner = p.cover
		? `<div class="social-preview cover-${p.cover}">${artwork(p.cover)}</div>`
		: p.banner
			? `<div class="social-preview"><img src="/media/social/${p.banner}.webp" loading="lazy" decoding="async" alt=""></div>`
			: "";
	return `<a href="${esc(p.route)}" ${internal ? "" : outside} class="project-tile archive-item ${banner ? "has-image" : "no-image"} ${p.story ? "has-story" : ""}" ${dataFor(p)}>
     ${banner}
     <div class="archive-info">
       <div class="archive-name">${mark(p)}<h3>${esc(p.name)}</h3>${icon(internal ? "arrow" : "external", 18)}</div>
       <p>${esc(p.headline)}</p>
       <div class="item-info"><span>${p.year}</span>${p.stars ? `<span class="star-count" aria-label="${p.stars} stars on GitHub">${icon("star", 13)} ${p.stars.toLocaleString("en-US")}</span>` : ""}${p.tech ? `<span>${esc(p.tech)}</span>` : ""}${p.archived ? "<span>Archived</span>" : ""}${internal ? `<span class="story-link">${type} ${icon("arrow", 14)}</span>` : p.kind === "Clients" ? "<span>Client work</span>" : ""}</div>
     </div>
 </a>`;
}
export function selectedWork() {
	return `<section class="work-section wrap" id="work">${heading("Selected projects", "/projects/", "All projects")}
    <div class="feature-grid">${featured.map((item, i) => tile(item, i)).join("")}</div>
 </section>`;
}
function contribution(p) {
	const links = p.contributions.map(({ count, label, href, icon: glyph }) => {
		const activity = count.toLocaleString("en-US") + " " + label + (count === 1 ? "" : "s");
		return `<a href="${esc(href)}" ${outside} aria-label="${esc(p.name)} · ${activity} by Samuel Scheit">${icon(glyph, 16)}${activity}</a>`;
	});
	return `<li class="contribution" ${dataFor(p)} data-commits="${p.commits}" data-prs="${p.prs}">
     ${mark(p)}
     <div class="repo-info"><h3><a href="${esc(p.route)}" ${outside}>${esc(p.name)} ${icon("external", 15)}</a></h3>
       <p>${esc(p.headline)}</p></div>
     <div class="history-links">${links.join("")}</div>
     <span class="repo-year">${p.year}</span></li>`;
}

function contributionsSection(items) {
	const picks = ["Baileys", "React Native Skia", "spacebarchat/server", "langchain-ai/langchainjs"];
	const rank = (p) => (picks.includes(p.name) ? picks.indexOf(p.name) : picks.length);
	items.sort((a, b) => rank(a) - rank(b) || b.year - a.year || b.commits - a.commits);
	return `<section class="catalog-group contributions" aria-labelledby="contributions" data-group>
    <div class="contribution-bar">
      <h2 id="contributions">Contributions <span class="group-count">${items.length}</span></h2>
      <label class="contribution-order">
        <span class="sr">Sort contributions</span>
        <select id="sort-contributions">
          <option value="featured">Featured first</option>
          <option value="commits">Most commits</option>
          <option value="prs">Most pull requests</option>
          <option value="recent">Newest first</option>
          <option value="name">Name A–Z</option>
        </select>${icon("down", 16)}
      </label>
    </div>
    <ul class="contribution-list" role="list">${items.map(contribution).join("")}</ul>
  </section>`;
}
export function projectsPage() {
	const projects = catalog.filter((p) => p.kind === "Projects" && !featured.includes(p));
	const priority = [
		"React Native Skia List",
		"Bundestagswahl 2025",
		"Browser fingerprinting",
		"Discord Bot Client",
		"CCC Berlin Service Point",
	];
	const front = [...stories.filter((p) => !featured.includes(p)), ...priority.map((name) => projects.find((p) => p.name === name))];
	const rest = projects.filter((item) => !front.includes(item)).sort((a, b) => Number(!!b.banner) - Number(!!a.banner));
	const clients = catalog.filter((p) => p.kind === "Clients");
	const contributions = catalog.filter((p) => p.kind === "Contributions");
	const topics = [
		["All", "All"],
		["Stories", "Deep dives"],
		["Projects", "Projects"],
		["Clients", "Client work"],
		["Contributions", "Contributions"],
	];
	return `<section class="wrap collection">
  <header class="page-intro"><h1>Projects<span class="dot">.</span></h1>
   <p>Products I’ve built, experiments that turned into libraries, and open-source projects I’ve contributed to.</p>
  </header>
  <div class="catalog-tools">
    <div role="group" class="filters" aria-label="Filter projects">${topics.map(([key, label]) => `<button data-filter="${key}" aria-pressed="${key === "All"}">${label}</button>`).join("")}</div>
    <div class="search-tools">
      <label class="catalog-search">${icon("search", 18)}<input type="search" aria-label="Search projects" placeholder="Search projects" autocomplete="off" spellcheck="false"><kbd>/</kbd></label>
      <button class="view-switch icon-button" data-view="list" aria-label="Switch to list" title="Switch to list">${icon("list", 20)}${icon("grid", 20)}</button>
    </div>
  </div>
  <p id="result-count" class="sr" role="status">${catalog.length} projects</p>
  <div id="catalog">
   <section data-group aria-label="Projects and articles">
    <h2 class="sr">Projects and articles</h2>
    <div class="all-projects" id="own-projects">
      ${featured.map((p, i) => tile(p, i, true)).join("")}
      ${[...front, ...rest].map(smallCard).join("")}
    </div>
    <div class="more" hidden><button class="pill" type="button" id="more" aria-controls="own-projects">Show more projects ${icon("down", 17)}</button><span></span></div>
   </section>
   <section data-group class="catalog-group client-work" aria-labelledby="client-work">
    <h2 id="client-work">Client work</h2><div class="all-projects">${clients.map(smallCard).join("")}</div>
   </section>
   ${contributionsSection(contributions)}
  </div>
  <section class="no-results" hidden><h2>No matches</h2><p>Try a project name, year, or language.</p><button class="pill" data-reset>Clear search and filters</button></section>
 </section>`;
}

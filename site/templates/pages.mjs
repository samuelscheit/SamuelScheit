import { badge, esc, icon, heading, socials, outside } from "./ui.mjs";
import { selectedWork } from "./projects.mjs";
import { stories } from "../data/work.mjs";

function socialLinks() {
	return `<div class="socials">${Object.entries(socials)
		.map(
			([id, [label, url]]) =>
				`<a href="${url}" ${outside} aria-label="${label}">${icon(id, id === "x" ? 17 : 19)}<span>${id === "x" ? "Twitter" : label}</span></a>`,
		)
		.join("")}</div>`;
}
function photo() {
	return `<div class="portrait">
   <div class="underlay"></div>
   <div class="print"><img src="/media/photo/samuel-scheit.webp" width="900" height="900" alt="Samuel Scheit" fetchpriority="high"></div>
   <svg class="rays" viewBox="0 0 52 50" fill="none" stroke="currentColor" stroke-width="4.3" stroke-linecap="round" aria-hidden="true">
     <path d="M7 22Q9 11 8 5m10 22Q26 14 31 11m-5 25q8-5 21-5"/>
   </svg>
 </div>`;
}
const articles = [
	{
		title: "Why one broken check started 21 repair threads",
		type: "Engineering",
		date: "Dec 2026",
		href: "/projects/pi-harness/",
		id: "agent",
	},
	{
		title: "From Discord bots to a UI engine",
		type: "Personal",
		date: "Dec 2026",
		href: "/writing/from-bots-to-nativeview/",
		id: "story",
	},
	{
		title: "Fehlende Stimmen bei der Bundestagswahl 2025?",
		type: "Research · DE",
		date: "Feb 2025",
		href: "/blog/2025/bundestagswahl/",
		id: "election",
	},
	{
		title: "Implementing the fastest list renderer for React Native",
		type: "Engineering",
		date: "Oct 2024",
		href: "/blog/2024/react-native-skia-list/",
		id: "skia",
	},
	{
		title: "Using Rust in React Native with jsi-rs",
		type: "Engineering",
		date: "Jul 2023",
		href: "/blog/2023/react-native-rust/",
		id: "rust",
	},
	{
		title: "Eine Abrechnung mit dem Schulsystem",
		type: "Essay · DE · PDF",
		date: "2022",
		href: "/media/schulsystem-2022.pdf",
		id: "school",
	},
];
function readingList(items, short = false) {
	return `<div class="reading-list${short ? " compact" : ""}">${items.map((a) => `<a class="reading-entry" href="${a.href}" ${a.href.endsWith(".pdf") ? outside : ""}><span class="article-name">${esc(a.title)}</span><span class="article-type">${esc(a.type)}</span><span class="article-date">${esc(a.date)}</span>${icon("external", 18)}</a>`).join("")}</div>`;
}
function inlineProject(slug) {
	const { name, icon } = stories.find((p) => p.story.slug === slug);
	return `<a class="in-project" href="/projects/${slug}/">${badge(icon)}${name}</a>`;
}
export function home() {
	return `<section class="intro wrap">
   <div class="intro-copy">
     <h1>Samuel Scheit<span class="dot">.</span></h1>
     <p>I’m a software engineer and founder. I went from writing <a class="story-hook" href="/writing/from-bots-to-nativeview/">Discord bots</a> to building a UI engine in Rust.</p>
     <p class="now">Currently building ${inlineProject("tenorm")}, ${inlineProject("myrodex")} and ${inlineProject("nativeview")}.</p>
     ${socialLinks()}
   </div>
   ${photo()}
 </section>
 ${selectedWork()}
 <section class="wrap writing-section">${heading("Recent writing", "/writing/", "All writing")}${readingList(articles.slice(0, 4), true)}</section>`;
}
export function writingPage() {
	return `<section class="wrap writing-page">
    <header class="page-intro"><h1>Writing<span class="dot">.</span></h1><p>What I’ve learned from building things, and the questions I keep coming back to.</p></header>
    ${readingList(articles)}
    <div class="reading-end"><a class="text-link" href="/feed.xml">${icon("rss", 16)} RSS feed</a></div>
    ${heading("Project stories", "/projects/", "All projects")}
    ${readingList(stories.filter((p) => p.story.slug !== "pi-harness").map(({ name, story, year }) => ({ href: "/projects/" + story.slug + "/", title: story.title, type: name, date: year })))}
  </section>`;
}
export function aboutPage() {
	return `<article class="wrap about-page">
 <div class="about-top"><header class="page-intro"><h1>About me<span class="dot">.</span></h1>
 <p>I learn by picking a project that’s a little too big for what I know. The first one involved an old laptop and a few friends who wanted to play Minecraft.</p>${socialLinks()}</header>${photo()}</div>
 <div class="bio">
 ${chapters.map(([year, title, body]) => `<section${year === "2018 – 2021" ? " id=school" : ""}><div class="chapter-year">${year}</div><div><h2>${title}</h2>${body}</div></section>`).join("")}
 </div></article>`;
}
const chapters = [
	[
		"2014 – 2017",
		"The deal that got me a computer",
		`<p>I was born in Munich in 2003. My family said I could have my own computer if I learned to program first. They could help me with C, so I wrote a Sudoku solver for my grandfather.</p><p>Then I got the computer and played Minecraft. Hosting servers for friends led to Linux and an old laptop. Keeping track of them led to <a href="https://github.com/samuelscheit/minecraft-server-admin-panel" ${outside}>my first web app</a>. I learned HTML, CSS, PHP and SQL one problem at a time.</p>`,
	],
	[
		"2018 – 2021",
		"Software for people I knew",
		`<p>My classmates wanted a way to collaborate on our tablets. What began as a communication tool turned into GyKi, a school app for timetables and substitutions.</p><p>After school I talked to friends on Discord and wrote bots. I built a <a href="https://github.com/samuelscheit/discord-bot-client" ${outside}>client to manage them</a>. When I lost access to my account and bots, I wanted to be able to run the service myself. I started writing a server in late 2020 and founded Fosscord, now <a href="/projects/spacebar/">Spacebar</a>, in 2021.</p><p>It was my first time coordinating an open-source community around the world. Two people could spend a week solving the same problem without knowing about each other. I learned to make work visible, talk through disagreements and set expectations for how we treated each other.</p>`,
	],
	[
		"2021 – 2024",
		"A messenger of my own",
		`<p>While I was still at school, I started the project that became <a href="/projects/respond/">Respond</a>. I wanted to type a friend’s name and start writing, regardless of which messaging app they used.</p><p>Making that work took me into mobile protocols, encryption, calls and the internals of React Native. I contributed to <a href="https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit" ${outside}>Baileys</a>, wrote Faster MobX and built a <a href="/blog/2024/react-native-skia-list/">list renderer with Skia</a>.</p>`,
	],
	[
		"2022 – 2024",
		"Four semesters at TUM",
		`<p>I studied computer science at the Technical University of Munich. What stayed with me most were the friendships and the experience of working alongside people just as curious as I was.</p><p>In the computer architecture lab, David Lorenzini, Leonard Hintz and I compared approximations for square roots and logarithms in the <a href="/projects/birthday-problem/">birthday problem</a>. The fastest calculation could also give a poor answer. That trade-off made the math interesting to me.</p><p>James Bergfeld and I investigated <a href="https://github.com/samuelscheit/fingerprinting" ${outside}>browser fingerprinting</a> for a seminar on security and privacy economics. I’d written about how I wanted to learn in <a href="/media/schulsystem-2022.pdf" ${outside}>my school yearbook</a> two years earlier.</p>`,
	],
	[
		"2025",
		"Working in public",
		`<p><a href="/projects/puppeteer-stream/">Puppeteer Stream</a> started as a way to record a browser tab. Years later, PHONT found it while working on a subtitle editor. I helped build a frame-by-frame video export engine.</p><p>An engineer at Exodus read my Skia List article and reached out. I ended up working on gestures, transitions and custom shaders in React Native. In both cases I’d shared the work long before I knew who might need it.</p>`,
	],
	[
		"Since 2025",
		"Starting Myrodex",
		`<p>Mutual friends introduced me to Pascal Richter. He wanted to build software for esports organizations, and we started <a href="/projects/myrodex/">Myrodex</a> together. Jack Tigges joined us later. Our first beta teams are trying it out as we prepare for launch.</p>`,
	],
	[
		"Now",
		"Finding the common part",
		`<p>In Respond, I wanted a common interface across messaging services. With <a href="/projects/nativeview/">NativeView</a>, I’m trying the same idea one layer deeper. Another question from school has become <a href="/projects/tenorm/">Tenorm</a>, where I work on expressing legal rules as software.</p><p>I like finding out what I can reuse. If a library gets me there, great. If something still doesn’t work, I want to understand the constraint well enough to build that piece myself.</p><p>Away from my desk, I run and listen to a lot of music. Some of my run titles could double as <a href="https://open.spotify.com/playlist/5h8nAYlewF8tBWk9RExcVN" ${outside}>a playlist</a>.</p>`,
	],
];

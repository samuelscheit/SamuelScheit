import { activitySummary, statistics, defaults } from "../activity/views.mjs";
import { badge, esc, icon, heading, socials, outside } from "./ui.mjs";
import { selectedWork } from "./projects.mjs";
import { stories } from "../data/work.mjs";
import { posts, schoolPost } from "../data/posts.mjs";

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
const pi = stories.find((row) => row.story.slug === "pi-harness");
const newest = { title: pi.story.title, type: "Engineering", shortDate: "Dec 2026", path: pi.route };
function readingList(items) {
	return `<div class="reading-list">${items.map((a) => `<a class="reading-entry" href="${a.path}"><span class="article-name" lang="${a.lang || "en"}">${esc(a.title)}</span><span class="article-type">${esc(a.type)}</span><span class="article-date">${esc(a.shortDate)}</span>${icon("arrow", 18)}</a>`).join("")}</div>`;
}
function inlineProject(slug) {
	const { name, icon } = stories.find((p) => p.story.slug === slug);
	return `<a class="in-project" href="/projects/${slug}/">${badge(icon)}${name}</a>`;
}
export function home() {
	return `<section class="intro wrap">
   <div class="intro-copy">
     <h1>Samuel Scheit<span class="dot">.</span></h1>
     <p>I’m a software engineer and founder. Since school I’ve wondered how much of a <a class="story-hook" href="/projects/tenorm/">legal argument</a> you can express in code.</p>
     <p class="now">Currently building ${inlineProject("tenorm")}, ${inlineProject("myrodex")} and ${inlineProject("nativeview")}.</p>
     ${socialLinks()}
   </div>
   ${photo()}
 </section>
 ${selectedWork()}
 <section class="wrap writing-section">${heading("Recent writing", "/writing/", "All writing")}${readingList([newest, ...posts].slice(0, 4))}</section>`;
}
export function writingPage() {
	const projects = stories
		.filter((row) => row !== pi)
		.map(({ name, story, year, route }) => ({ path: route, title: story.title, type: name, shortDate: year }));
	return `<section class="wrap writing-page">
    <header class="page-intro"><h1>Writing<span class="dot">.</span></h1><p>Engineering articles, research and the stories behind my projects.</p></header>
    <section id="articles">
      ${heading("Articles", "/feed.xml", "RSS feed")}
      ${readingList([newest, ...posts])}
    </section>
    <section id="project-stories">
      ${heading("Project stories", "/projects/", "All projects")}
      ${readingList(projects)}
    </section>
  </section>`;
}
export function statsPage(data) {
	return `<article class="wrap stats-page" data-activity="dashboard" data-version="${data.collected}">${statistics(data, defaults(data))}</article>`;
}

export function aboutPage(data) {
	return `<article class="wrap about-page">
 <div class="about-top"><header class="page-intro"><h1>About me<span class="dot">.</span></h1>
 <p>I’m Samuel, a software engineer and founder from Munich. I learn best when I want to build something and don’t know how to do it yet.</p>${socialLinks()}</header>${photo()}</div>
 <div class="bio">
 <section class="stats-link-wrap" aria-label="Activity" data-activity="about" data-version="${data.collected}">${activitySummary(data)}</section>
 ${chapters.map(([id, label, title, body]) => `<section id="${id}"><div class="chapter-year">${label}</div><div><h2>${title}</h2>${body}</div></section>`).join("")}
 </div></article>`;
}
const chapters = [
	[
		"school",
		"2014 – 2018",
		"My first computer",
		`<p>Growing up, I shared a computer with my brother and my parents. My family agreed to get me one of my own if I learned to program first. They could help me with C, so I wrote a Sudoku solver and used it to help my grandfather solve his puzzles.</p>
		<p>Once I had the computer, I played Minecraft. I wanted to host several servers for my friends, so I installed Linux on an old laptop. Keeping track of them became my first big web project. I learned HTML and CSS to <a href="https://github.com/samuelscheit/minecraft-server-admin-panel" ${outside}>display all the servers on one page</a>, then PHP and SQL so I could manage them from there.</p>
		<p>In 2018 my classmates and I wanted to work together on our tablets. I built a communication platform for our class. It became GyKi, a school app for timetables, substitutions and appointments.</p>`,
	],
	[
		"spacebar",
		"2019 – 2021",
		"Discord bots and Spacebar",
		`<p>I used Discord to talk to my friends and started writing bots, first for myself and then on commission. I built <a href="https://github.com/samuelscheit/discord-bot-client" ${outside}>Discord Bot Client</a> to manage them. Because it used Discord’s official client, Discord shut it down along with my account and my bots.</p>
		<p>I wanted to be independent of Discord and still be able to talk to my friends and use the bots I’d already written. In 2021 I founded Fosscord, now <a href="/projects/spacebar/">Spacebar</a>, an open-source chat platform you can host yourself.</p>
		<p>I worked with people from all over the world. That was where I learned to manage an open-source community. Sometimes several people were working on the same thing without knowing it. Other times we disagreed about the direction of the project or how people should treat each other.</p>`,
	],
	[
		"respond",
		"From 2021",
		"One inbox",
		`<p>For Fosscord I wanted to build a client that could connect to both Discord and Fosscord. Then I thought, why stop at those two? I also wanted to talk to friends on WhatsApp and Telegram without having to check each app separately.</p>
		<p>I started <a href="/projects/respond/">Respond</a> while I was still at school. I spent the next few years building the React Native app and working on messaging protocols. Some of that work went into <a href="https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit" ${outside}>my contributions to Baileys</a>.</p>`,
	],
	[
		"tum",
		"2022 – 2024",
		"Four semesters at TUM",
		`<p>I studied computer science at the Technical University of Munich. The most important part of those two years for me was meeting people with similar interests and making friends.</p>
		<p>Two projects stand out. In the computer architecture lab, David Lorenzini, Leonard Hintz and I compared approximations for square roots and logarithms in the <a href="/projects/birthday-problem/">birthday problem</a>. You can <a href="https://github.com/samuelscheit/birthday-problem/blob/main/geburtstagsparadoxon.pdf" ${outside}>read our paper on GitHub</a>. James Bergfeld and I investigated <a href="https://github.com/samuelscheit/fingerprinting" ${outside}>browser fingerprinting</a> for a seminar on security and privacy economics.</p>
		<p>I’ve been interested in education for a long time. In 2022 I wrote <a href="${schoolPost.path}" lang="de">${schoolPost.title}</a> for our school yearbook. It reflects my views at the time.</p>`,
	],
	[
		"work",
		"Since 2025",
		"Client work and Myrodex",
		`<p>My client work came through open source. PHONT found <a href="/projects/puppeteer-stream/">Puppeteer Stream</a> and asked for help exporting animated subtitles. An engineer at Exodus read my <a href="/blog/2024/react-native-skia-list/">article about Skia List</a> and got in touch. I worked on performance, UI and custom shaders in their React Native app.</p>
		<p>Mutual friends introduced me to <a href="https://www.linkedin.com/in/richterpascal/" ${outside}>Pascal Richter</a>. He had an idea for software to run an esports organization. We started <a href="/projects/myrodex/">Myrodex</a> together in 2025. <a href="https://jacktigges.com/" ${outside}>Jack Tigges</a> joined us in 2026. We’re working with our first beta teams.</p>`,
	],
	[
		"now",
		"Now",
		"NativeView and Tenorm",
		`<p>I spent a lot of time optimizing startup and scrolling in Respond. That led to Faster MobX and Skia List, and eventually to <a href="/projects/nativeview/">NativeView</a>, a UI engine in Rust.</p>
		<p>The idea is similar to Respond. There I wanted one API for different messengers. With NativeView I want one API for building interfaces across platforms, so I can develop an app once and still use the native controls on each platform.</p>
		<p><a href="/projects/tenorm/">Tenorm</a> goes back to a question I had in my economics and law class in 2021. We kept working through legal cases using the same steps. I wanted to know which of those steps a computer could do.</p>`,
	],
];

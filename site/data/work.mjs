import { readFileSync } from "node:fs";

const entries = JSON.parse(readFileSync(new URL("./projects.json", import.meta.url)));
const features = [
	{
		name: "NativeView",
		slug: "nativeview",
		summary: "One Rust UI engine for native apps and the web.",
		role: "Creator",
		category: "Developer tools",
		year: "2026",
		title: "Can one app feel native everywhere?",
		intro: "A messenger taught me the cost of making a single list feel right. NativeView is my attempt to solve more of that problem once, across platforms.",
		links: [
			["NativeView", "https://nativeview.org/"],
			["Source code", "https://github.com/nativeview/nativeview"],
		],
	},
	{
		name: "Tenorm",
		slug: "tenorm",
		summary: "Tracing the rules behind a legal decision.",
		role: "Creator",
		category: "Formal methods",
		year: "2026",
		title: "What can a computer actually check about a legal case?",
		intro: "It started with an exercise in economics and law class. Every time we got a new case, we worked through a familiar set of questions. I wanted to know which parts a computer could take over.",
		links: [["Visit Tenorm", "https://tenorm.legal/"]],
	},
	{
		name: "Myrodex",
		slug: "myrodex",
		summary: "One place to run an esports organization.",
		role: "Co-founder",
		category: "Esports",
		year: "2025 – present",
		title: "The work behind a single match",
		intro: "I started Myrodex with Pascal Richter to help esports organizations run their teams. A match looked like a calendar entry until we started asking who needed to know when it changed.",
		links: [["Early access", "https://myrodex.gg/"]],
	},
	{
		name: "Respond",
		slug: "respond",
		summary: "One inbox for conversations across messengers.",
		role: "Founder",
		category: "Messaging",
		year: "Started 2021",
		title: "One inbox for people on different apps",
		intro: "I knew exactly who I wanted to write to. I just couldn’t remember where we’d been talking. Respond started with that problem and took me all the way down to the rendering of a single message.",
		links: [
			["Open-source work", "https://github.com/respondchat"],
			["My Baileys contributions", "https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit"],
		],
	},
	{
		name: "Spacebar",
		slug: "spacebar",
		summary: "An open-source chat platform you can host yourself.",
		role: "Founder",
		category: "Open source",
		year: "Founded 2021",
		title: "From Discord bots to our own chat server",
		intro: "I used Discord to talk to friends and write bots. Losing them made me wonder how much of that experience we could own ourselves.",
		links: [
			["Visit Spacebar", "https://spacebar.chat/"],
			["Source code", "https://github.com/spacebarchat/spacebarchat"],
		],
	},
	{
		name: "WPlace World Archive",
		slug: "wplace",
		summary: "Archiving a collaborative canvas of four trillion pixels.",
		role: "Creator",
		category: "Data infrastructure",
		year: "2025",
		title: "How do you archive four trillion pixels?",
		intro: "People were drawing on the same enormous canvas, one pixel at a time. I wanted to preserve what they made and let people explore the result on a normal screen.",
		links: [
			["Explore the map", "https://wplace.samuelscheit.com/"],
			["Source code", "https://github.com/samuelscheit/wplace-archive"],
		],
	},
	{
		name: "pi-harness",
		slug: "pi-harness",
		summary: "Testing a coding agent on the work I do every day.",
		role: "Creator",
		category: "Developer tools",
		year: "2026",
		title: "One failure started 21 repair threads",
		intro: "The agent did exactly what I had asked. The mistake was in how I had divided up the work. Here’s what happened and how I changed the system I use to write software.",
		links: [
			["Source code", "https://github.com/samuelscheit/pi-harness"],
			["Read the fix", "https://github.com/samuelscheit/pi-harness/commit/ed35c34cd5a4463d4ece4561ab2d386cbbe3ece9"],
		],
	},
	{
		name: "Puppeteer Stream",
		slug: "puppeteer-stream",
		summary: "Capturing audio and video from a browser tab.",
		role: "Creator",
		category: "Browser tools",
		year: "Started 2020",
		title: "When a screen recording needs to become a video export",
		intro: "I wrote a library for recording a browser tab. Years later, a team building a subtitle editor found it. Their project taught me how different two ways of producing a video can be.",
		links: [
			["Source code", "https://github.com/samuelscheit/puppeteer-stream"],
			["npm package", "https://www.npmjs.com/package/puppeteer-stream"],
		],
	},
	{
		name: "The birthday problem",
		slug: "birthday-problem",
		summary: "Trading accuracy for speed in a probability calculation.",
		role: "Co-author",
		category: "Computer architecture",
		year: "2023",
		title: "How many people need to be in the room?",
		intro: "A probability puzzle led three of us at TUM into the details of logarithms, square roots and what it means to optimize the right thing.",
		links: [],
	},
];
const storyByName = new Map(features.map((s) => [s.name, s]));
const articles = new Map([
	["React Native Skia List", "/blog/2024/react-native-skia-list/"],
	["Bundestagswahl 2025", "/blog/2025/bundestagswahl/"],
	["PHONT", "/projects/puppeteer-stream/#phont"],
]);

export const catalog = entries.map((item, index) => {
	const story = storyByName.get(item.name);
	const headline = story?.summary ?? item.desc;
	const route = story ? `/projects/${story.slug}/` : (articles.get(item.name) ?? item.url);
	return { ...item, headline, route, story, order: index };
});
export const stories = features.map((s) => {
	const project = catalog.find((p) => p.name === s.name);
	if (!project) throw new Error("Missing catalog entry " + s.name);
	return project;
});
export const featured = ["tenorm", "myrodex", "nativeview", "respond", "spacebar"].map((slug) =>
	stories.find((p) => p.story.slug === slug),
);

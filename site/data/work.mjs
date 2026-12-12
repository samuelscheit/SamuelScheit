import { readFileSync } from "node:fs";
import { histories } from "./github.mjs";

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
		intro: "I’m building a Rust UI engine with a shared API for native apps and the web. A chat list shows which parts of a screen can be shared and what the platform already does well.",
		links: [
			["NativeView", "https://nativeview.org/"],
			["Source code", "https://github.com/nativeview/nativeview"],
		],
	},
	{
		name: "Tenorm",
		slug: "tenorm",
		summary: "Showing which legal claims depend on which facts.",
		role: "Creator",
		category: "Legal software",
		year: "2026",
		title: "What if a lawyer could rerun an argument?",
		intro: "In school we worked through legal cases using the same steps over and over. I wanted to know which parts a computer could do. A court case about a test drive shows how far that idea goes.",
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
		intro: "I co-founded Myrodex to help esports organizations run their teams. A single match connects the lineup, the calendar and a different way of recording results for each game.",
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
		intro: "I wanted one place to write to my friends on different messengers. Respond started as a client for Discord and Fosscord and grew into a unified inbox.",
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
		intro: "I wanted to keep talking to my friends and using the bots I’d written, with the option of running the chat service myself.",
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
		summary: "Running experiments on my own coding agent.",
		role: "Creator",
		category: "Developer tools",
		year: "2026",
		title: "I let my coding agent run experiments on itself",
		intro: "An automated experiment predicted that shorter shell output would save $1,100 a week at list prices. The next morning the harness stopped the trial. The result is in the Git history.",
		links: [
			["Source code", "https://github.com/samuelscheit/pi-harness"],
			[
				"Session analysis",
				"https://github.com/samuelscheit/pi-harness/blob/009724f432d2704f5c59a185a24f547be4e5a679/docs/research/context-engineering/07-evidence-from-our-sessions.md",
			],
		],
	},
	{
		name: "Phishing Support",
		slug: "phishing-support",
		summary: "Following a phishing report after it leaves my inbox.",
		role: "Creator",
		category: "Security",
		year: "2026",
		title: "What happens after you report a phishing email?",
		intro: "Every time I reported a phishing email, I had to work out who could act on it. If the message linked to a website, the work started again. I built Phishing Support to automate it.",
		links: [
			["Phishing.Support", "https://phishing.support/"],
			["About the project", "https://phishing.support/info"],
			["Source code", "https://github.com/samuelscheit/phishing.support"],
		],
	},
	{
		name: "Puppeteer Stream",
		slug: "puppeteer-stream",
		summary: "Capturing audio and video from a browser tab.",
		role: "Creator",
		category: "Browser tools",
		year: "Started 2020",
		title: "Why recording a browser tab wasn’t enough",
		intro: "PHONT found my library for recording Chrome tabs and asked for help exporting animated subtitles. A missed frame shows why those two jobs need different approaches.",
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
		intro: "At TUM we compared ways to approximate logarithms and square roots. In the birthday problem, a small numerical error can change the number of people you need by one.",
		links: [["Paper on GitHub · PDF, German", "https://github.com/samuelscheit/birthday-problem/blob/main/geburtstagsparadoxon.pdf"]],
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
	const contributions = histories(item);
	const route = story ? `/projects/${story.slug}/` : (articles.get(item.name) ?? contributions[0]?.href ?? item.url);
	return { ...item, headline, route, story, contributions, order: index };
});
export const stories = features.map((s) => {
	const project = catalog.find((p) => p.name === s.name);
	if (!project) throw new Error("Missing catalog entry " + s.name);
	return project;
});
export const featured = ["tenorm", "myrodex", "nativeview", "respond", "spacebar"].map((slug) =>
	stories.find((p) => p.story.slug === slug),
);

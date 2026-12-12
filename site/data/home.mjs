import { posts } from "./posts.mjs";
import { featured, stories } from "./work.mjs";

// Copy shared by the homepage, the standalone SVG and the image links in the profile.
export const intro = {
	name: "Samuel Scheit",
	lead: "I’m a software engineer and founder.",
	start: "Since school I’ve wondered",
	prefix: "how much of a",
	hook: "legal argument",
	end: "you can express in code.",
};
export const now = featured.slice(0, 3);
export const journal = stories.find((row) => row.story.slug === "pi-harness");
export const articles = [{ title: journal.story.title, type: "Engineering", shortDate: "Dec 2026", path: journal.route }, ...posts];
export const recent = articles.slice(0, 4);

// Use existing public destinations until the new writing has been reviewed.
const paper = stories.find((row) => row.story.slug === "birthday-problem");
export const published = [
	...posts.filter((post) => ["bundestagswahl", "react-native-skia-list", "react-native-rust"].includes(post.slug)),
	{ title: "The birthday problem", type: "Paper · DE", shortDate: "Jul 2023", path: paper.story.links[0][1] },
];

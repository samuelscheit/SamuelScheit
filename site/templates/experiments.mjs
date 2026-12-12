import { icon } from "./ui.mjs";
import { lab } from "./trials.mjs";

const choices = (key, values, selected = 0) => `<div class="explore-options" role="group" aria-label="${key}">
  ${values.map((name, i) => `<button type="button" aria-pressed="${i === selected}" data-choice="${i}">${name}</button>`).join("")}
</div>`;
const sequence = (steps, caption) =>
	`<figure class="sequence"><ol>${steps.map(([title, detail]) => `<li><strong>${title}</strong><span>${detail}</span></li>`).join("")}</ol><figcaption>${caption}</figcaption></figure>`;

const claims = [
	[
		"car",
		"Could the dealer get the car back?",
		"No",
		"The buyer had acquired ownership in good faith. The dealer could no longer demand the car as its owner.",
	],
	[
		"document",
		"Could the buyer get the original papers?",
		"Yes",
		'Ownership of the registration documents followed ownership of the car. The court applied <a href="https://www.gesetze-im-internet.de/bgb/__952.html">§ 952</a> by analogy.',
	],
	[
		"key",
		"Could the buyer get the spare key?",
		"No",
		"The spare key was a separate accessory. It had never been handed over to her, so she hadn’t acquired ownership of it.",
	],
];
const frames = [44, 45, 46, 47];
function filmstrip(label, live) {
	return `<div class="strip-label">${label}</div><div class="filmstrip" aria-hidden="true">${frames
		.map((n) => `<div class="still ${n === 44 ? "before" : live && n < 47 ? "missed" : ""}"><span>Get</span><span>ready</span></div>`)
		.join("")}</div>`;
}

const replays = [
	{ files: 1, before: 1, after: 1 },
	{ files: 4, before: 4, after: 1 },
	{ files: 40, before: 40, after: 1 },
];
function dispatchRow(label, starts) {
	return `<div class="dispatch-row"><span>${label}</span>
      <strong>${starts} ${starts === 1 ? "request" : "requests"}</strong>
      <div class="bubbles" aria-hidden="true">${icon("bubble", 26).repeat(starts)}</div>
   </div>`;
}

export const demos = {
	...lab,
	birthday: `<figure class="experiment demo-birthday" data-demo="birthday">
   <div class="experiment-title">A shared birthday in the room</div>
   <label class="range-label">People <output>23</output><input type="range" min="1" max="90" value="23" step="1" aria-label="Number of people"></label>
   <div class="birthday-lines" aria-live="polite">
    <div><span>Exact</span><strong>50.73%</strong><i></i></div>
    <div><span>Approximation</span><strong>50.00%</strong><i></i></div>
   </div>
   <p class="experiment-note">253 possible pairs. The two calculations differ by 0.730 percentage points.</p>
   <figcaption>365 equally likely days, ignoring leap years. The two bars use the same scale from zero to one hundred percent.</figcaption>
 </figure>`,
	tenorm: `<figure class="judgment">
   <figcaption>German Federal Court of Justice <span>V ZR 8/19 · 18 September 2020</span></figcaption>
   <dl>${claims
		.map(
			([glyph, request, answer, reason]) =>
				`<div><dt>${icon(glyph, 23)}${request}</dt><dd><strong>${answer}.</strong> ${reason}</dd></div>`,
		)
		.join("")}</dl>
 </figure>`,
	myrodex: `<figure class="experiment demo-match" data-demo="match">
   <div class="experiment-title">One result form, three formats</div>
   ${choices("Competition format", ["Head-to-head", "Lobby", "Race"])}
   <div class="example-score" aria-live="polite">
    <div><small>Team A</small><strong>2</strong></div><div><small>Team B</small><strong>1</strong></div><div><small>Format</small><strong>Best of 3</strong></div>
   </div>
   <p class="experiment-note">A series has two sides. Each map can also have its own score.</p>
   <figcaption>Illustrative results. Select a format to see which information the team needs.</figcaption>
 </figure>`,
	skia: `<figure class="experiment demo-bench" data-demo="bench">
    <div class="experiment-title">Rendering 1,000 items</div>
    ${choices("Benchmark metric", ["Render time", "Dropped frames"])}
    <div class="bench-chart" aria-live="polite">${[
		["Skia List", 442],
		["FlatList", 4417],
		["FlashList", 4165],
	]
		.map(
			([label, val]) =>
				`<div><span>${label}</span><i style="--pct:${(val / 4417) * 100}%"></i><b>${val.toLocaleString("en-US")} ms</b></div>`,
		)
		.join("")}</div>
    <figcaption>My October 2024 test on an iPhone 13 Pro Max with React Native 0.75 and the New Architecture enabled. Lower is better for both measures.</figcaption>
 </figure>`,
	lookahead: `<figure class="experiment demo-motion" data-demo="motion">
   <div class="experiment-title">What should the list prepare?</div>
   <label class="range-label">Predicted scroll distance <output id="scroll-value">1.5 screens</output>
   <input aria-label="Predicted scroll distance in screens" type="range" min="0" max="4" step="0.25" value="1.5"></label>
   <div class="track" aria-hidden="true"><div class="visible-screen"></div><div class="prepared-screens"></div><div class="destination"></div></div>
   <div class="key"><span>Visible</span><span>Prepare next</span><span>Predicted stop</span></div>
   <p class="experiment-note" aria-live="polite">The list prepares 1.5 extra screens.</p>
   <figcaption>Try a stop beyond two screens. The orange marker keeps moving while the prepared area stops growing. The phone still controls the scroll.</figcaption>
 </figure>`,
	spacebar: sequence(
		[
			["Send", "A client submits a message."],
			["Confirm", "The sender receives a response."],
			["Notify", "Other clients receive a matching event."],
		],
		"Two views of a message. A successful response to the sender alone doesn’t tell you what another client saw.",
	),
	respond: sequence(
		[
			["Message", "Show a pending message with a local ID."],
			["Outbox", "Remember which operation to send."],
			["Change log", "Record what changed for the next reader."],
		],
		"The three records are committed together, before waiting for a network response.",
	),
	wplace: `<figure class="experiment demo-tiles" data-demo="tiles">
    <div class="experiment-title">How much of the map fits in a tile?</div>
    <label class="range-label">Zoom level <output>11</output><input type="range" min="0" max="11" step="1" value="11" aria-label="Map zoom level"></label>
    <div class="pyramid"><div class="tile-figure" aria-hidden="true"></div>
    <div><p><strong id="tile-dimension">2,048 × 2,048</strong>tiles across the world</p>
    <p><strong id="tile-count">4,194,304</strong>possible tiles at this level</p>
    <p><strong id="pixel-count">4,194,304,000,000</strong>pixels in a full grid</p></div></div>
    <p class="experiment-note" aria-live="polite">At full resolution, each tile contains one million original pixels. Zoom out one step to combine four neighboring tiles.</p>
    <figcaption>Each level covers the same world. The diagram shows at most 24 tiles across.</figcaption>
 </figure>`,
	dispatch: `<figure class="experiment dispatch" data-demo="dispatch">
   <div class="experiment-title">One error, how many repair threads?</div>
   ${choices(
		"Number of files with the same error",
		replays.map((r) => r.files + (r.files === 1 ? " file" : " files")),
		replays.length - 1,
   )}
   <div aria-live="polite">${replays
		.map(
			({ files, before, after }, i) => `<div class="dispatch-result"${i === replays.length - 1 ? "" : " hidden"}>
    ${dispatchRow("Before the fix", before)}
    ${dispatchRow("After the fix", after)}
    <p class="experiment-note">Both versions kept ${files === 1 ? "the failure record" : "all " + files + " failure records"}.</p>
   </div>`,
		)
		.join("")}</div>
   <figcaption>Controlled replay. Each bubble represents one request to start a conversation.</figcaption>
 </figure>`,
	frames: `<figure class="experiment demo-frames" data-demo="frames" data-stalled>
   <div class="experiment-title">Which word lights up at 1.500 s?</div>
   ${choices("Browser playback", ["Two missed updates", "Smooth playback"])}
   <div class="filmstrip timestamps" aria-hidden="true">${frames.map((n) => `<div><small>Frame ${n}</small>${(n / 30).toFixed(3)} s</div>`).join("")}</div>
   ${filmstrip("Live tab recording", true)}
   ${filmstrip("Frame-by-frame export", false)}
   <figcaption aria-live="polite">
     <span class="stall-result">The recording still highlights “Get” on frames 45 and 46. It switches to “ready” on frame 47, about 67 ms late. The export switches on frame 45.</span>
     <span class="smooth-result">Both versions switch to “ready” on frame 45, as the editor intended. The tab drew every update on time.</span>
     <small>Illustrative example at 30 frames per second.</small>
   </figcaption>
 </figure>`,
};

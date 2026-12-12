import { icon } from "./ui.mjs";

const choices = (key, values, selected = 0) => `<div class="explore-options" role="group" aria-label="${key}">
  ${values.map((name, i) => `<button type="button" aria-pressed="${i === selected}" data-choice="${i}">${name}</button>`).join("")}
</div>`;
const sequence = (steps, caption) =>
	`<figure class="sequence"><ol>${steps.map(([title, detail]) => `<li><strong>${title}</strong><span>${detail}</span></li>`).join("")}</ol><figcaption>${caption}</figcaption></figure>`;

export const demos = {
	birthday: `<figure class="experiment demo-birthday" data-demo="birthday">
   <div class="experiment-title">A shared birthday in the room</div>
   <label class="range-label">People <output>23</output><input type="range" min="1" max="90" value="23" step="1" aria-label="Number of people"></label>
   <div class="birthday-lines" aria-live="polite">
    <div><span>Exact</span><strong>50.73%</strong><i></i></div>
    <div><span>Approximation</span><strong>50.00%</strong><i></i></div>
   </div>
   <p class="experiment-note"></p>
   <figcaption>365 equally likely days, ignoring leap years. The two bars use the same scale from zero to one hundred percent.</figcaption>
 </figure>`,
	tenorm: `<figure class="experiment demo-rule" data-demo="rule">
   <div class="experiment-title">Workshop admission</div>
   <div class="requirement"><span>Valid ticket</span><strong>${icon("check", 15)} Confirmed</strong></div>
   <div class="requirement"><span>Waiver signed</span>${choices("Waiver status", ["Unknown", "Yes", "No"])}</div>
   <output aria-live="polite"><strong>Open question</strong><span>Check whether the waiver was signed before deciding.</span></output>
   <figcaption>A simplified rule for an imaginary workshop. Change the waiver status to see how the conclusion depends on the evidence.</figcaption>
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
   <figcaption>A one-dimensional illustration of the lookahead bound. The system controls the distance and deceleration of the actual scroll.</figcaption>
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
    <div class="experiment-title">Explore the tile pyramid</div>
    <label class="range-label">Zoom level <output>11</output><input type="range" min="0" max="11" step="1" value="11" aria-label="Map zoom level"></label>
    <div class="pyramid"><div class="tile-figure" aria-hidden="true"></div>
    <div><p><strong id="tile-dimension">2,048 × 2,048</strong>tiles across the world</p>
    <p><strong id="tile-count">4,194,304</strong>possible tiles at this level</p>
    <p><strong id="pixel-count">4,194,304,000,000</strong>pixels in a full grid</p></div></div>
    <figcaption>Move down a level and four child tiles become one parent. The diagram shows a small sample at high zoom.</figcaption>
 </figure>`,
	agent: `<figure class="experiment incident"><div class="experiment-title">How far did one change travel?</div><div class="counts"><div><strong>117</strong>file failures</div>${icon("arrow", 18)}<div><strong>109</strong>requests</div>${icon("arrow", 18)}<div><strong>21</strong>threads started</div></div><figcaption>Observed on December 6, 2026. All three counts describe different stages of the same incident.</figcaption></figure>`,
	frames: `<figure class="experiment demo-frames" data-demo="frames">
   <div class="experiment-title">The timestamp belongs to the frame</div>
   ${choices("Frames per second", ["24 fps", "30 fps", "60 fps"], 1)}
   <label class="range-label">Frame <output>45</output><input type="range" min="0" max="120" value="45" aria-label="Frame number"></label>
   <div class="time-result" aria-live="polite"><span>Frame 45 ÷ 30 fps</span><strong>1.500 s</strong></div>
   <figcaption>Frame numbering starts at zero. Change the frame rate and the same frame number lands at a different point in the video.</figcaption>
 </figure>`,
};

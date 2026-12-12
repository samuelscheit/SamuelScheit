## Recording a browser tab

Puppeteer can open a page in Chrome, press Play and interact with the page. I built [Puppeteer Stream](https://github.com/samuelscheit/puppeteer-stream) in 2020 to get the audio and video from that tab into a Node.js program.

A few years later, [PHONT](https://phont.ai/) found the library and contacted me about their subtitle editor. They needed to turn a video with animated subtitles in a web app into a video file.

There’s one question that separates those two jobs. **If the browser freezes for a moment, should the freeze be in the video?**

## How the recording gets to Node

With a page opened by the library’s browser launcher, the recording can be piped straight into a WebM file.

```js
import { createWriteStream } from "node:fs";
import { pipeline } from "node:stream/promises";
import { getStream } from "puppeteer-stream";

const recording = await getStream(page, { audio: true, video: true });
const saved = pipeline(recording, createWriteStream("tab.webm"));

// Run the part of the session you want to record.
await playScene(page);

await recording.stop();
await saved;
```

Here, `playScene` stands for the actions you want Puppeteer to perform. The [full example](https://github.com/samuelscheit/puppeteer-stream#example) includes the browser setup.

Chrome’s [tab capture API](https://developer.chrome.com/docs/extensions/reference/api/tabCapture) gives a browser extension a live media stream. Inside the extension, a `MediaRecorder` encodes that stream and produces chunks of data. The extension queues the chunks and sends them over a local WebSocket. On the other side, Node writes the bytes into the stream the caller reads.

Calling `stop()` can cause the recorder to produce a [final chunk](https://developer.mozilla.org/en-US/docs/Web/API/MediaRecorder/dataavailable_event). Closing the connection immediately risks losing the end of the file. The [extension waits for the send queue to drain](https://github.com/samuelscheit/puppeteer-stream/blob/f28ac1fef3e93d21216119bfe480bf42118d30e0/extension/options.ts#L139-L185). On the Node side, awaiting the pipeline lets the file finish writing.

If the tab freezes during the session, the freeze is part of the recording.

## PHONT

In a subtitle editor, someone has already decided when each word should appear. They’ve chosen the font, position and animation. They want that decision to survive the export, including on a machine that struggles to play the preview smoothly.

Imagine the speaker says “Get ready.” The editor highlights each word as it’s spoken. At exactly **1.500 seconds**, the highlight should move from “Get” to “ready.” Now suppose the tab misses the next two updates.

<!-- demo:frames -->

The recorder can only capture what the tab has drawn. If “Get” is still highlighted when the speaker says “ready,” a faithful recording preserves the mistake. Increasing the recording frame rate would just give us more opportunities to see the old word.

## Letting the video set the pace

For PHONT, I worked on rendering the subtitles one frame at a time with WebGL and combining them with the video using FFmpeg.

At 30 frames per second, frame 45 belongs at 1.500 seconds, counting from zero. The exporter asks the renderer for the subtitle at that exact point. If drawing it takes 80 milliseconds, the exporter waits. The next request is still for frame 46 at 1.533 seconds.

That changes what a slow machine costs you. The export can take longer. The words still land on the frames the editor chose.

This also makes a visual mismatch easier to investigate. If a word appears a few pixels too high, the renderer can draw the same frame repeatedly for comparison with the editor.

## Which clock matters?

For a recording, the clock is the time that actually passed in the browser. The file should show the session as it happened, including any pauses.

For an export, the clock is the editor’s timeline. In the example above, a slow computer can take as long as it needs to draw frame 45. The finished file still highlights “ready” at 1.500 seconds.

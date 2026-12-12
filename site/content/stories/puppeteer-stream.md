## Getting a stream out of a tab

I started Puppeteer Stream in 2020 because I wanted audio and video from a web page to be available to a Node.js program. Puppeteer could already control what the browser did. I wanted the output of the tab to be something I could pipe into a file or another process.

The library uses a browser extension to start the capture. The Node side exposes a readable stream. That boundary keeps the application relatively simple. Open a page, ask for a stream and decide what to do with its bytes.

<figure class="wide-shot"><img src="/media/social/puppeteer-stream.webp" loading="lazy" alt="Puppeteer Stream project banner"></figure>

The awkward details live on either side of that boundary. The extension has to be loaded when capture starts. The stream has to belong to the right tab. When the caller stops recording, the browser and the Node process both need to let go of their resources.

## The keyboard shortcut

For a long time the library started a recording by sending a keyboard shortcut to Chrome. That meant something meant to be triggered from code still depended on a key combination reaching the right extension.

More recent versions of Puppeteer let me request the extension action for a specific page directly. In the [maintenance release](https://github.com/samuelscheit/puppeteer-stream/commit/f28ac1fef3e93d21216119bfe480bf42118d30e0) I replaced the shortcut and added end-to-end coverage. For this kind of library, a test that actually gets a playable recording out of a browser is particularly valuable. A mocked stream can’t tell you the browser changed how extensions start.

## PHONT

Years after I’d published the library, the team at [PHONT](https://phont.ai/) got in touch. They had a subtitle editor in the browser. People could already see their subtitles positioned and animated over a video. The hard part was getting that same result into an exported file.

Recording the page is an attractive first idea. The visual implementation already exists. If you could just play the video and record the result, you’d avoid having to implement the editor’s rendering logic somewhere else.

But a real-time recording inherits real-time problems. What if the machine takes too long to render one frame? What if you want to produce a minute of output in less than a minute?

## Giving the renderer a clock

In the export pipeline I worked on, we could ask the renderer to draw an individual frame at a specific point on the timeline. I built the WebGL export path for the subtitles and worked on combining that output with the video using FFmpeg.

At 30 frames per second, the output frame numbered 45 belongs at 1.5 seconds, counting from frame zero. Whether the computer takes five milliseconds or fifty to draw it doesn’t change where that subtitle should be.

<!-- demo:frames -->

This also gives you a better way to investigate a mismatch. Pick the frame where a word appears a few pixels out of place and compare the editor with the exported result at that same instant. You can repeat the comparison after each change.

## Two useful tools

I still want a browser recording when the thing I’m trying to preserve is what actually happened in the tab. For an authored video, I want the timeline to decide what happened at every instant.

I like how that project came about. I published a small library to solve a problem of my own. Someone else recognized part of their problem in it. The most useful work we did together came from understanding where the two problems diverged.

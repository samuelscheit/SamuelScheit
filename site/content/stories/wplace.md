## A drawing the size of a city

One of the things I like about WPlace is that the meaning of the image changes as you zoom. From far away you see dense areas of color. A few steps closer, neighborhoods turn into collections of drawings. At the bottom you can see individual choices someone made one pixel at a time.

I wanted to archive that canvas while keeping the ability to explore it. A folder of images would preserve a lot of information, but someone who remembered a drawing near their town would have no good way to find it.

<figure class="wide-shot"><img src="/media/social/wplace-archive.webp" alt="WPlace Archive and a section of the collaborative pixel map" loading="lazy"><figcaption>A small part of the canvas. The interactive archive lets you move between scales.</figcaption></figure>

## Count the pixels first

At full resolution, the grid is 2,048 tiles across and 2,048 tiles down. A tile measures 1,000 by 1,000 pixels. That gives the world a little over four million possible tile positions and 4,194,304,000,000 pixels.

A flat, uncompressed image with four bytes per pixel would take about 16.8 terabytes. That number is useful for understanding the scale. It isn’t a measurement of the actual archive. PNG compression, transparency and the many empty areas change the storage cost considerably.

<!-- demo:wplace -->

## Work backwards from the viewport

Suppose you’re looking at the whole world on a laptop. The display has room for only a tiny fraction of the canvas. Loading every full-resolution tile just to throw almost all its pixels away would be an extraordinary amount of work.

The archive builds a pyramid. Four neighboring tiles form a square. Join them, reduce each dimension by half and you have one tile at the next level. Repeat until a single tile can represent the world. The viewer can now ask for the handful of tiles that cover the part of the map on screen at an appropriate level of detail.

That moves most of the resizing into an offline job. It also gives every piece of the world a convenient address consisting of a zoom level and two coordinates.

## Empty space is useful information

When the [image processing script](https://github.com/samuelscheit/wplace-archive/blob/main/scripts/vips.py) visits a group of four children, it needs to know what to do if a tile is missing. In the generated views, an empty area can be represented by a shared blank. If the whole group is empty there’s no need to write another identical file.

The distinction between an empty tile and a failed acquisition still matters when judging how complete an archive is. A map that displays without gaps can’t prove that every source tile was successfully collected. I keep the capture problem and the viewing problem separate for that reason.

## The cost of doing something millions of times

An image pipeline that retains a few intermediate objects can seem harmless when you try it on one drawing. It becomes a problem when you repeat the same operation across a whole world. The generator disables the libvips operation cache and limits its internal concurrency while processing independent tiles in parallel.

The most satisfying result is easy to miss. When you zoom from a continent down to a tiny drawing, the browser never needs to know how large the full image would be in memory.

[Open the world archive](https://wplace.samuelscheit.com/) · [Browse the source](https://github.com/samuelscheit/wplace-archive)

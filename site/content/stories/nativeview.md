## The missing row

One of the hardest problems in my messenger was mundane. Flick a chat quickly enough and you could see a blank space where the next messages should be.

A message can contain a photo, a reply, reactions, a timestamp and a context menu. The list needs to know how much room each one takes, place the right rows on screen and keep responding to your finger. Everything gets harder when a few hundred old messages arrive at once.

I spent years trying to make this work well in [Respond](/projects/respond/). Eventually I started wondering how much of that work I would have to repeat for the next app.

## What Skia taught me

In 2024 I built a list renderer for React Native using Skia. I tried drawing directly from JavaScript, rendering offscreen images, recording pictures and finally updating the drawing tree directly. Each approach moved the cost somewhere else.

An offscreen image took pressure off the JavaScript thread, but moving images around every frame used a lot of memory. Recording pictures helped with memory. In my test it left me with a CPU problem.

<!-- demo:skia -->

That experiment answered a narrow question about a particular list on one phone. The [full benchmark and video](/blog/2024/react-native-skia-list/) explain the workload. I wouldn’t use those numbers to rank frameworks today. What stayed useful was the habit of asking which work a frame actually needed.

## Sharing the description of a screen

I started NativeView in November 2026. I wanted to describe the interface once in Rust, then use the parts of each platform that make sense for that screen.

There are three jobs in that sentence. The application describes what should appear. A store records what changed. A renderer translates the changes into something the platform can display.

For example, pressing a counter button changes a number. The view hierarchy can stay in place. In NativeView, a signal can update the text associated with a node, and the renderer can use that change to update an existing view.

```rust
use nativeview::prelude::*;

#[component]
fn Counter() -> impl View {
    let count = Signal::new(0i32);
    view! {
        Button(on_press: move |()| count.set(count.get() + 1)) {
            Text(move || format!("Count: {}", count.get()))
        }
    }
}
```

The same idea can drive a native control, a browser element or a drawing surface. Each has different strengths. A native scroll view already knows how to decelerate on its platform. A canvas gives you precise control over what gets drawn. On the web I want text, headings and links to have their usual meaning, even before the interactive code starts.

## Let the phone predict the scroll

Here’s a recent example of what I mean by sharing the work selectively. Near the end of a drag, UIKit gives the application a predicted stopping point. That’s useful information even if you have no intention of changing where the scroll will stop.

I use the prediction to prepare rows along the route. Preparing a whole long fling in advance could create exactly the burst of work I’m trying to avoid, so the iOS implementation bounds the extra distance to two viewport lengths. It also clips the region to the actual content.

<!-- demo:lookahead -->

The preparation step leaves the scroll offset and destination alone. That separates a speculative optimization from an interaction the phone already handles well. The [implementation and tests](https://github.com/nativeview/nativeview/commit/7fc5f11e3effece7decf4c04fde0a670f91f1af3) show how the handoff works.

## What I’m still figuring out

A shared interface is easy to demonstrate with a counter. The test I care about is what happens when you scroll a complicated list, change the text size, switch input methods or navigate with a keyboard.

Each time one platform needs an exception, I have to decide whether I’ve found a genuinely different interaction or an assumption that leaked into the shared model. That was also the hardest part of building a messenger for multiple networks. It’s why I’m still working on both problems.

[Read the architecture notes](https://github.com/nativeview/nativeview/blob/main/docs/architecture.md) · [Explore NativeView](https://nativeview.org/)

## The missing row

Flick through a long chat quickly enough and you can see a blank space where the next messages should be.

A message can contain a photo, a reply, reactions, a timestamp and a context menu. The list needs to know how much room each one takes, place the right rows on screen and keep responding to your finger. Everything gets harder when a few hundred old messages arrive at once.

I worked on startup and scrolling performance in the React Native app for [Respond](/projects/respond/). I wanted to share more of that work across platforms without giving up native behavior.

## Rendering messages with Skia

In 2024 I built a list renderer for React Native using Skia. I tried drawing directly from JavaScript, rendering offscreen images, recording pictures and finally updating the drawing tree directly. Each approach moved the cost somewhere else.

An offscreen image took pressure off the JavaScript thread, but moving images around every frame used a lot of memory. Recording pictures helped with memory. In my test it left me with a CPU problem.

<!-- demo:skia -->

The [full benchmark and video](/blog/2024/react-native-skia-list/) show the workload. These measurements describe a specific list on one phone in 2024. The useful comparison is how much work each approach required to draw the next frame.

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

The same idea can drive a native control, a browser element or a drawing surface. Each has different strengths. A native scroll view already knows how to decelerate on its platform. A canvas gives you precise control over what gets drawn. On the web a heading can be an actual HTML heading and a link can work before any interactive code runs.

## Let the phone predict the scroll

Near the end of a drag, UIKit gives the application a predicted stopping point. That’s useful information even if you have no intention of changing where the scroll will stop.

The iOS implementation uses the prediction to prepare rows along the route. Preparing a whole long fling in advance could create a large burst of work on the main thread, so it bounds the extra distance to two viewport lengths. It also clips the region to the actual content.

<!-- demo:lookahead -->

The preparation step leaves the scroll offset and destination alone. That separates a speculative optimization from an interaction the phone already handles well. The [implementation and tests](https://github.com/nativeview/nativeview/commit/7fc5f11e3effece7decf4c04fde0a670f91f1af3) show how the handoff works.

## What the shared API needs to cover

A counter needs very little from the platform. A chat screen has to handle changing text sizes, keyboard input, context menus and lists that keep moving after the user lifts a finger.

That’s where the distinction matters. I want to write the screen once. On iOS the list can use the predicted stopping point. Another renderer can prepare rows differently, without requiring a second implementation of the chat screen.

[Read the architecture notes](https://github.com/nativeview/nativeview/blob/main/docs/architecture.md) · [Explore NativeView](https://nativeview.org/)

## Picking the person first

My original plan was to make a client for [Fosscord and Discord](/projects/spacebar/). I was still at school when I started the repository in December 2021. The project was called Trant at first. Later it became Respond.

I wanted one place to write to all my friends without checking each messenger separately. Connecting the same client to WhatsApp and Telegram as well as Discord and Fosscord was the next step.

## The difference between a contact and an account

A name is a terrible identifier. Two unrelated people can have the same display name, and a single friend can have several. Even a message ID that looks unique might only be meaningful inside one service or account.

The common model needs to retain those boundaries. A conversation has a local identity, and the records that came from a provider keep the account they belong to. A provider is the part of the system that knows how to translate between a particular network and the objects the app uses.

That makes it possible to give two conversations a similar appearance while preserving their differences. If a service doesn’t support an operation, the interface needs to know that before it offers the action.

I spent a lot of time learning how WhatsApp handled devices, encryption, messages and calls. Some of that work went back into [my contributions to Baileys](https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit). I also [wrote about using Rust from React Native](/blog/2023/react-native-rust/) while working on the client.

## What if I close the app immediately after sending?

Tap Send and close the app before the network responds. On the next launch, should the message be there? Does the app still know it needs to send it?

Respond’s Rust runtime design assigns a local ID to the message before making an outgoing request. The visible message, the record of pending work and the first entries in the change log go into one database transaction.

<!-- demo:respond -->

The transaction ties together two promises. If the interface shows a pending message after a restart, the runtime also has a record of what to do with it. If that first write fails, there’s no half-created message to recover.

Delivery is still a separate problem. A remote service might have received the message just before the connection dropped. The app has to reconcile what comes back with what it already knows. An incoming event can be a new fact or another description of a message we’ve already seen.

## Two different kinds of slow

A correct inbox can still feel awful to use. I ran into two different delays in the React Native client.

During startup, making large collections of objects observable took time. That led to [Faster MobX](https://github.com/respondchat/faster-mobx). While scrolling, the cost came from laying out and drawing complex rows. A single message might include a photo, reactions, a reply and several gestures. That turned into [Skia List](/blog/2024/react-native-skia-list/).

One delay happened before the first useful screen appeared. The other showed up while scrolling. Improving startup time wouldn’t fix the missing rows.

## What I carried into NativeView

With Respond I wanted a common API for different messaging services. With [NativeView](/projects/nativeview/) I’m trying to do something similar for application interfaces on different platforms.

For a chat screen, the shared part might be which messages to display and how to lay out a reply. The phone’s own scroll view can handle the gesture and the way the list slows down after you lift your finger.

## Picking the person first

My original plan was to make a client for [Fosscord and Discord](/projects/spacebar/). I was still at school when I started the repository in December 2021. The project was called Trant at first. Later it became Respond.

I kept coming back to a small annoyance. If I wanted to write to someone, the first decision I had to make was which app to open. Sometimes I’d open two or three before finding our conversation. I wanted the first thing I picked to be the person.

## The difference between a contact and an account

A name is a terrible identifier. Two unrelated people can have the same display name, and a single friend can have several. Even a message ID that looks unique might only be meaningful inside one service or account.

The common model needs to retain those boundaries. A conversation has a local identity, and the records that came from a provider keep the account they belong to. A provider is the part of the system that knows how to translate between a particular network and the objects the app uses.

That makes it possible to give two conversations a similar appearance while preserving their differences. If a service doesn’t support an operation, the interface needs to know that before it offers the action.

I spent a lot of time learning how WhatsApp handled devices, encryption, messages and calls. Some of that work went back into [my contributions to Baileys](https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit). I also [wrote about using Rust from React Native](/blog/2023/react-native-rust/) while working on the client.

## What if I close the app immediately after sending?

This is my favorite way to examine the design of an inbox. Tap Send and close the app before the network responds. On the next launch, should the message be there? Does the app still know it needs to send it?

In the Rust runtime design, I give the message a local ID before making an outgoing request. The visible message, the record of pending work and the first entries in the change log go into one database transaction.

<!-- demo:respond -->

The transaction ties together two promises. If the interface shows a pending message after a restart, the runtime also has a record of what to do with it. If that first write fails, there’s no half-created message to recover.

Delivery is still a separate problem. A remote service might have received the message just before the connection dropped. The app has to reconcile what comes back with what it already knows. An incoming event can be a new fact or another description of a message we’ve already seen.

## Two different kinds of slow

A correct inbox can still feel awful to use. I ran into two different delays in the React Native client.

During startup, making large collections of objects observable took time. That led to [Faster MobX](https://github.com/respondchat/faster-mobx). While scrolling, the cost came from laying out and drawing complex rows. A single message might include a photo, reactions, a reply and several gestures. That turned into [Skia List](/blog/2024/react-native-skia-list/).

It would have been easy to call both problems “React Native is slow.” That diagnosis wouldn’t have told me what to change. One problem existed before the first useful screen appeared. The other showed up long after it was visible.

## What I carried into NativeView

I started Respond to give different messaging services a common interface. Along the way I’d spent years figuring out which parts of an app could be shared and which details had to stay specific to each platform.

In [NativeView](/projects/nativeview/) I’m asking the same question about the interface itself. A messaging app is still a good test. If the abstraction works for a button but falls apart on a chat screen, I have more work to do.

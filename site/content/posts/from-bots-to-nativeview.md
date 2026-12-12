## I wanted to talk to my friends

I don’t think I could have planned my way to a UI engine. In 2019 I was talking to my friends on Discord and writing bots. A bot was a satisfying thing to build. I could change a few lines of code, try a command in a channel and see someone else use it a minute later.

When I had more bots to look after, I built a client to manage them. It used Discord’s own client. Eventually Discord shut the project down, and I lost access to my account and my bots.

I wanted to keep talking to the same people and using the tools I already knew. I also wanted the option of running the service myself.

## First the server

In late 2020 I started writing a server. It became Fosscord, now [Spacebar](/projects/spacebar/). The idea was that people could run their own chat platform while keeping familiar clients and libraries.

That was my first experience of an open-source community on that scale. I worked with people from all over the world. We had different ideas of what the project should be. I remember how easy it was for two people to start working on the same thing independently. Only finding out when both were ready to merge is a particularly expensive way to discover you should have talked earlier.

At some point we needed an independent client that could connect to both Discord and Fosscord. That sounded like an interesting thing to build.

## Then all the other messengers

If a client could talk to two services, why stop there? I was still checking WhatsApp and Telegram to find conversations. The thing I actually wanted was to type a friend’s name, write a message and get on with my day.

I started the project that became [Respond](/projects/respond/) in December 2021, while I was still at school. I spent years learning how different networks represent accounts, conversations, devices and messages. I wrote a React Native app and contributed some of what I learned back to [Baileys](https://github.com/WhiskeySockets/Baileys/pulls?q=is%3Apr+author%3Asamuelscheit).

The closer I got to the inbox I’d imagined, the less interested I became in how many services I could put in it. If you have to wait for the app to open and then watch messages pop into existence as you scroll, the convenience disappears pretty quickly.

## What was making the app slow?

First there was the cost of making a large number of objects observable. I wrote [Faster MobX](https://github.com/respondchat/faster-mobx) in 2023 to work on that.

Then there was the cost of what you could actually see. A message is a surprisingly complicated list item. It might have an image, a quoted reply, reactions, a context menu and a swipe gesture. Now draw a screenful of those, throw most of them away and replace them while someone flicks through the list.

I tried several ways of doing that with Skia. In October 2024 I [published the experiments and the code](/blog/2024/react-native-skia-list/). An engineer at Exodus read the article and got in touch. I ended up working on gestures, transitions and shaders in their mobile apps.

That’s one of my favorite things about publishing a piece of a project. Someone else can recognize their own problem in it.

## Back to the same question

When I started [NativeView](/projects/nativeview/) in November 2026, I recognized the shape of the problem.

In Respond I wanted to describe a conversation once, then leave each provider to deal with the details of its network. In NativeView I want to describe an interface once, then let each platform handle the things it already does well.

The hard part in both projects is deciding which differences matter. A friend shouldn’t need to know about network identifiers. A developer shouldn’t need five implementations of a counter. But when you send a message or flick a list, the small details of how a system behaves become the whole experience.

I still like starting with something I don’t know how to build. It gives me a reason to learn whatever comes next.

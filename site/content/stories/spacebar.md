## A client for my bots

I used Discord to talk to friends. In 2019 I started writing bots, first for my own use and later for people who commissioned them. The more bots I had, the more I wanted a familiar way to see what they could see and manage what they were doing.

I built [Discord Bot Client](https://github.com/samuelscheit/discord-bot-client) around Discord’s own client. That choice meant I depended on software I didn’t control. When Discord shut the project down, I lost my account and my bots too.

<figure class="wide-shot">
  <img src="/media/social/discord-bot-client.webp" alt="The original Discord Bot Client project banner" loading="lazy">
  <figcaption>Discord Bot Client, the project that led me to start working on a server.</figcaption>
</figure>

I wanted to be independent of Discord. I also wanted to keep talking to my friends and using the bots and libraries that already worked with it.

## What should stay familiar?

I started writing a server in November 2020. In early 2021, I founded the open-source project that became Fosscord. Today it’s called Spacebar.

The idea was that someone should be able to host the service themselves and still use tools they already understood. Compatibility made that a much more specific engineering problem than building a chat window and putting a text box at the bottom.

Consider what happens when you send a message. The client makes a request and gets a response. Other people in the channel need to see the message arrive. A bot listening in the background might act on it. If there’s an attachment, everyone who has permission needs a way to load it.

<!-- demo:spacebar -->

A server that accepts the request but sends an unexpected event can look fine to the sender and broken to everyone else. An existing library also brings years of assumptions about which fields are present and what order events arrive in. That makes a working client a valuable test, and a single happy-path screenshot very weak evidence.

## When two people solve the same problem

I worked with contributors from all over the world. Coordinating that work was one of the biggest things I learned on Spacebar. Sometimes two people worked on the same feature independently. Other times people had different ideas of what the feature should do.

Compatibility added another constraint. A change to the format of a message could affect a client, a bot and a library maintained by three different groups of people.

There were also disagreements about conduct and the direction of the project. Managing an open-source community meant dealing with all of that alongside the code.

## The next question was about the client

I wanted an independent client that could connect to both Discord and Fosscord. If it could handle two networks, why limit it to those two?

In December 2021 I started [Respond](/projects/respond/) with the goal of bringing conversations from different messengers, including WhatsApp and Telegram, into a single inbox.

[Explore Spacebar](https://spacebar.chat/) · [First server commit](https://github.com/spacebarchat/server/commit/38d66df4e2a2848c883cf982e5aa9259a165d770) · [Read the documentation](https://docs.spacebar.chat/)

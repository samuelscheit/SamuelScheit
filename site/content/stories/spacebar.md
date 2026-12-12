## A client for my bots

I used Discord to talk to friends. In 2019 I started writing bots, first for my own use and later for people who commissioned them. The more bots I had, the more I wanted a familiar way to see what they could see and manage what they were doing.

I built [Discord Bot Client](https://github.com/samuelscheit/discord-bot-client) around Discord’s own client. That choice meant I depended on software I didn’t control. When Discord shut the project down, I lost my account and my bots too.

<figure class="wide-shot">
  <img src="/media/social/discord-bot-client.webp" alt="The original Discord Bot Client project banner" loading="lazy">
  <figcaption>Discord Bot Client, the project that led me to start working on a server.</figcaption>
</figure>

Starting over with a completely different chat service had a catch. All my friends were still on Discord. So were the communities, bots and libraries that had made me want to build things in the first place.

## What should stay familiar?

I started writing a server in November 2020. In early 2021, I founded the open-source project that became Fosscord. Today it’s called Spacebar.

The idea was that someone should be able to host the service themselves and still use tools they already understood. Compatibility made that a much more specific engineering problem than building a chat window and putting a text box at the bottom.

Consider what happens when you send a message. The client makes a request and gets a response. Other people in the channel need to see the message arrive. A bot listening in the background might act on it. If there’s an attachment, everyone who has permission needs a way to load it.

<!-- demo:spacebar -->

A server that accepts the request but sends an unexpected event can look fine to the sender and broken to everyone else. An existing library also brings years of assumptions about which fields are present and what order events arrive in. That makes a working client a valuable test, and a single happy-path screenshot very weak evidence.

## When two people solve the same problem

As people from around the world joined the project, another kind of compatibility started to matter. Someone could spend days implementing a feature while another person was doing the same thing on a different branch. Sometimes they disagreed about what the feature should do.

I learned to ask different questions before starting work. Has anyone picked this up? Which behavior are we trying to preserve? Which decision is still open? A short conversation early on could save two people a week of work and a painful choice about which implementation to keep.

There were also disagreements about conduct and direction. An open-source project needs someone willing to make those conversations happen. That part of the job was new to me. It’s one of the things I remember most from Fosscord.

## The next question was about the client

A server we controlled gave us the opportunity to build an independent client. I wanted it to connect to both Discord and Fosscord. Once I started thinking about that boundary, two networks seemed like an arbitrary place to stop.

Some of the people I wanted to talk to used Telegram. Others used WhatsApp. In December 2021 I started [Respond](/projects/respond/), with a different idea of what the first screen of a messenger ought to show.

[Explore Spacebar](https://spacebar.chat/) · [First server commit](https://github.com/spacebarchat/server/commit/38d66df4e2a2848c883cf982e5aa9259a165d770) · [Read the documentation](https://docs.spacebar.chat/)

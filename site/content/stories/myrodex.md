## How we got started

Mutual friends introduced me to Pascal Richter. He had an idea for software to run an esports organization. I said yes, and on March 16, 2025 I made the first commit in the repository that became Myrodex. Jack Tigges joined us the following year.

I’ve been responsible for building the product across the stack, from the data model and the interface to the background jobs and the tools we use to operate it. We’re now working with our first beta testers. One of the best ways to explain the product is to follow a match through it.

## What counts as a result?

Picture a team manager opening the app on Monday. Last weekend’s match is still missing a result. The next one is coming up, and the lineup might need work. Those two questions belong next to each other even though they need different actions.

Now try designing the form for entering that result. The obvious version has two team names and a score. It works beautifully until someone plays a game without a single opposing team.

<!-- demo:myrodex -->

A head-to-head series can have maps, picks, bans and starting sides. A lobby can have placements, points and eliminations. A race can have a track, a grid position, a fastest lap and a penalty. A single “opponent” field is already asking the wrong question for two of those formats.

That changed where I drew the boundary between the shared product and the individual game.

## Share the work around the game

Across formats, a manager still needs to know when something starts, who is playing, what is missing and whether the result has been recorded. Those are useful questions at the level of the organization.

Myrodex puts the next match, results that still need attention and recent form together. The detailed result belongs to the format. A racing team can record a finishing position without pretending the race was a win or a loss against one opponent.

<figure class="product-shot">
  <img src="/media/art/myrodex-matches.webp" width="1500" alt="Myrodex matches overview with the next match, results to enter, and recent form" loading="lazy">
  <figcaption>The match overview. A missing result and an upcoming match both need attention, for different reasons.</figcaption>
</figure>

There’s a similar distinction when creating a match. Selecting a team gives the form useful context. It can suggest previous opponents, bring up the right competition and populate a likely lineup. If you’re planning a season, keeping those choices around for the next entry saves a surprising amount of repetition.

## Four days in April

A calendar forced a different version of the same decision. Take a bootcamp from April 1 through April 4. A player looking at the event from another time zone still needs to see those four dates. A match scheduled for a particular moment, on the other hand, should show up at the correct local time.

<figure class="product-shot">
  <img src="/media/art/myrodex-calendar.webp" width="1250" alt="An all-day bootcamp spanning four calendar dates in Myrodex" loading="lazy">
  <figcaption>One bootcamp spanning four dates. In this example, moving the start preserves the length.</figcaption>
</figure>

Treating both as timestamps at midnight produces strange results. A one-day event can spill into another day, or a trip can appear to begin the evening before. I think about all-day events as a range of dates, and timed events as moments with a duration. The distinction has to survive a move, an edit and a round trip through another calendar.

## What the beta is for

We can test whether an event moves correctly and whether a role is allowed to edit it. There’s another question I need real teams to answer. When someone sits down after a weekend of matches, can they find the three things that still need doing without reconstructing the weekend from chat messages?

That’s the standard I’d like the product to meet. The next thing a team needs to do should be obvious, even when the games they play have almost nothing in common.

[Visit Myrodex](https://myrodex.gg/)

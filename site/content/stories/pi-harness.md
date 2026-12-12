## Twenty seconds

On December 6, 2026, my verifier started 21 repair threads in twenty seconds. They all traced back to the same change.

I’d deleted a script. Comments in 117 files still referred to it. A new lint rule checked whether referenced paths existed and reported a failure for each file.

Every individual report was useful. If I wanted to repair the references, I needed to know where they were. The trouble started when the system decided how many people, or in this case how many agents, it should ask to do the work.

## How one problem became 109 requests

The dispatcher tried to group failures by the change that caused them. When it couldn’t identify that change, it used the error signature.

A signature included the file name.

There was no identified culprit for these failures. That meant two comments referring to the same missing script could look like two different incidents just because they lived in different files. The 117 failures produced 109 requests. The first dispatch started 21 separate threads before it ran out of pending failures in that batch.

<!-- demo:agent -->

There’s an important distinction in those numbers. I saw 21 threads start. I didn’t observe 109 running agents. The larger number counts the requests the system had managed to create from one underlying problem.

## Choosing a smaller unit of coordination

I could have stripped the filename out of the signature. That would have grouped this particular set more neatly. It also would have made it harder to distinguish two genuinely unrelated problems with the same error text.

I changed the rule for dispatching work instead. The verifier sends all pending failures to one repair thread. While there are unresolved failures, later reports join that same thread. Once the set is closed, the next problem can start a fresh one.

The existing record of where each failure was dispatched is enough to find that thread. There’s no second piece of state tracking which thread is current. You can [read the change here](https://github.com/samuelscheit/pi-harness/commit/ed35c34cd5a4463d4ece4561ab2d386cbbe3ece9).

## What I gave up

I traded away some possible parallelism. Two unrelated errors might now arrive in one conversation. For this part of the system I’m comfortable with that. A single thread can see the full set of symptoms before deciding how to break up the work. Independent agents beginning with one symptom each don’t have that view.

The incident is a useful reminder when I’m evaluating a coding agent. A faster model would have started working on the wrong division of labor sooner.

## Why I keep measuring the harness

[pi-harness](https://github.com/samuelscheit/pi-harness) is the setup I use for my own coding sessions. I can try different versions of prompts and tools, assign sessions to different variants and compare the results. I also keep individual changes small enough to revert.

There’s a limit to what the charts can tell me. A busy session might be doing a lot of useful work, or it might be correcting the same mistake repeatedly. I want to be able to go from the unusual number on a dashboard back to the sequence of events that produced it.

In this case, the sequence led all the way back to a filename in an error signature.

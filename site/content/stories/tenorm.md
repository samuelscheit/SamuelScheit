## A question from school

In 2021, in a school subject called *Wirtschaft und Recht*, we worked through legal cases. Who could demand what from whom? On what grounds? Which conditions had to be met, and was there an exception?

The facts changed with each case, but we kept working through the same steps. I remember thinking that it should be possible to automate some of them.

That’s something I like about programming. Once I’ve worked out how to solve a problem, I can write it down in a way that lets a computer repeat the work.

With [Tenorm](https://tenorm.legal/), I’m trying to do that for legal reasoning.

A lawyer can already reuse an argument from a previous brief. The harder part is keeping track of **what the argument depended on**. Which fact made the difference? Whose account of it did the lawyer accept? Which version of the statute applied? Which paragraphs of the brief still hold up if a witness changes their account?

## A car, its papers and a spare key

One of my test cases comes from a [German Federal Court of Justice judgment from 2020](https://www.bundesgerichtshof.de/SharedDocs/Entscheidungen/DE/Zivilsenate/V_ZS/2019/V_ZR___8-19.pdf?__blob=publicationFile). It’s a particularly good case for seeing how much information gets lost in a one-line summary.

A man went to a dealership and asked to take a car for a test drive. He showed convincing false identification. The dealer gave him a key and let him drive away on his own for an hour. He never came back.

A woman later paid €46,500 for the car. The seller showed her both parts of the registration certificate. They were forgeries made on genuine forms stolen from a registration office. She discovered a problem when she tried to register the car. It had been reported stolen.

Imagine the first line of the file reads *stolen car resold to an unsuspecting buyer*. A reader could easily take the most important question in the case as already answered.

Under [§ 935 of the German Civil Code](https://www.gesetze-im-internet.de/bgb/__935.html), an involuntary loss of possession can prevent a later buyer from acquiring ownership in good faith. So the court had to look back at the moment the driver left the dealership. Who had actual control of the car then?

The dealer had been deceived. Even so, the court found that the dealer had voluntarily given up direct possession for this unaccompanied, unmonitored drive. The later failure to bring the car back didn’t undo that handover.

There was a separate question about the buyer. Under [§§ 929](https://www.gesetze-im-internet.de/bgb/__929.html) and [932](https://www.gesetze-im-internet.de/bgb/__932.html), the seller’s lack of ownership needn’t defeat the transfer. It mattered whether the buyer knew, or was grossly negligent in failing to recognize, that the car didn’t belong to the seller. The court accepted the findings that she couldn’t recognize the forgeries and that the circumstances didn’t require her to investigate further.

Now look at what each side could actually demand.

<!-- demo:tenorm -->

A brief arguing that the buyer owned the car would have covered only part of her counterclaim. It would still need a separate argument for handing over the spare key.

## How Tenorm represents the case

I started experimenting with legal software in 2024. The current formalization project took shape in October 2026.

A special case in the application for cars taken on a test drive could reproduce this judgment. But what happens when the next case concerns a borrowed bicycle or a rented machine? The rules for possession and transfer apply to more than cars.

In Tenorm, the legal rules and the relationships between them are written in a language of their own. The Rust evaluator understands how to combine premises, follow dependencies and deal with competing arguments. The legal definitions describe possession, transfer, good faith and the specific findings about test drives. A rule drawn from a judgment can point back to the paragraph that supports it.

The test case records who had the car, when it changed hands, what documents the seller presented and which facts the court accepted. The evaluator answers three separate questions about the claims in the judgment. It reproduced all three outcomes above.

That’s a regression test. The judgment was already known when the rules were written. Changing the facts tells us more about the model’s limits.

## The test that exposes a gap

What if the seller had shown only Part I of the registration certificate?

The second test removes the line recording that the seller presented Part II. Two answers flipped. The model now supported the dealer’s claim for the car and rejected the buyer’s claim for the papers. Its assessment of the earlier test drive stayed the same. The buyer still had no claim to the spare key.

**Both changed answers are marked as known gaps in the test suite.** The court described seeing Part II as ordinarily a minimum precaution when buying a used car. It didn’t decide this hypothetical. Assessing gross negligence depends on the circumstances. The model settles on one interpretation. The test asks it to keep both interpretations open.

There’s an additional problem with how this variation is represented. A missing line in a case file could mean two different things. Consider these two possible notes from a lawyer.

> “I’ve checked the file. It doesn’t say whether she saw Part II.”
>
> “I’ve spoken to her. She says the seller only showed her Part I.”

The first is a gap in our information. The second is an account of what happened, which the other side might dispute. A system that quietly turns the first sentence into the second can produce a very tidy argument about the wrong case.

In a [different case in 2022](https://www.bundesgerichtshof.de/SharedDocs/Entscheidungen/DE/Zivilsenate/V_ZS/2021/V_ZR_148-21.pdf?__blob=publicationFile), the same court explained the evidentiary issue. The party challenging good faith had to prove that Part II hadn’t been presented. The buyer generally still had to give a detailed account of when, where and how the document was shown and checked. Those are different responsibilities.

For a lawyer preparing a call with the client, the useful output at this point could be a question. Who can describe exactly which documents changed hands?

## What could change for a lawyer

Imagine a lawyer taking over the buyer’s file. The handover note says the client checked “the papers.” A draft already asks for the originals and both keys. Here’s how a tool that traces each claim back to the evidence could help.

**Before the next call**, the software could flag missing details that affect specific claims. Which documents did the seller show? Who saw them? Did the buyer receive a second key, and did it actually fit this car? That last question comes directly from the facts of the judgment. She’d been handed two keys, but one belonged to something else.

**After the call**, the lawyer could attach the client’s account to the relevant fact and compare the reasoning before and after the correction. The review should lead straight to the good-faith argument and the claims that rely on it. There’s no reason for the client’s memory of the purchase to rewrite what the dealer did weeks earlier.

**Before filing**, a colleague could work backwards from each request in the draft. What supports it? Where in the file is that fact recorded? What could the other side argue? If the lawyer disagrees with a step, they should be able to identify it precisely and see what changes under the other reading.

Language models could propose a chronology from documents and turn a checked argument into prose. A proposal still needs review. Even an exact quotation of “the papers” doesn’t establish that somebody saw Part II.

## What changes when the work accumulates

The bigger opportunity is what happens on the hundredth file.

Suppose a firm has reviewed the same contract clause for dozens of clients. A court issues a new ruling about an exception. Searching for the wording finds documents that mention it. A more useful search could answer a harder question. **Which conclusions depended on the old reading, and for which clients would the answer actually change?**

That requires more work up front. Someone has to express the rule, record the source, make disagreements explicit and keep examples that would catch a bad change. A poorly modeled rule can repeat the same mistake across every file that uses it. Reviewing the rule change would have to include reviewing the cases it affects.

If that works, a few hours of careful analysis by one lawyer could improve the starting point for the next person handling a similar case. It could also reduce the cost of an initial review, which matters when the amount in dispute is small.

## How to tell whether it helps

The current engine can follow a modeled chain of reasoning and show how a change travels through it. Deciding whether a witness is credible, whether an interpretation is persuasive or whether a settlement makes sense still takes judgment. Much of the law has yet to be modeled at all.

One way to test the idea would be to give a lawyer an unfamiliar file, then correct one consequential fact. How long does it take to find every affected claim? Does the lawyer catch a sentence in the draft that’s no longer supported? Can a colleague check the change without starting over?

Back in the test-drive case, a correction about the registration papers could affect the buyer’s good faith. It shouldn’t change the analysis of how the dealer handed over the car. A lawyer reviewing the new draft should be able to see both of those things.

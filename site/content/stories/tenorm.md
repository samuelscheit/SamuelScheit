## The exercise that stuck with me

In school, we would read a short case, find a rule and go through its conditions one by one. The names changed. The facts changed. But we kept drawing the same little tree of questions in our heads.

At the time, around 2021, I thought the interesting bit was automation. If we knew the questions in advance, why did we keep doing the same work by hand?

The more interesting bit turned out to be the blank spaces on the page. A case might tell you when someone sent a letter, but say nothing about when it arrived. A person reading it can stop there and ask for more information. A program needs a way to express that pause.

## What does an empty field mean?

Take a deliberately simple example outside the law. Imagine a workshop that admits people with a valid ticket and a signed waiver. I have the ticket record in front of me. I haven’t seen the waiver.

A form with an unchecked box can lose an important distinction. Did somebody check the records and establish that the waiver was never signed? Or has nobody looked yet? Those lead to different next steps.

<!-- demo:tenorm -->

This is a small example of the problem I want Tenorm to handle. It’s tempting to let every unanswered question default to false. That works until you need to explain *why* an answer was false. A missing record says something about the information available to you. It might tell you nothing about what actually happened.

## A case is a set of claims

I started experimenting with legal software in 2024. The current formalization project took shape in October 2026. One design choice has made it much easier to think about the system. Keep separate records of what a rule says, what the case supplies and what follows when the two meet.

In the workshop example those pieces are small enough to fit on a page.

- **Rule.** Admission requires a valid ticket and a signed waiver.
- **Facts.** I have evidence for a valid ticket. The status of the waiver is open.
- **Result.** I can show which condition has been met, which question is unresolved and what information would settle it.

It gets trickier when an exception changes a conclusion you could reasonably reach earlier. Suppose the organizer exempts staff from the waiver. Now learning that a person is on staff could change the result without changing a single detail about their ticket.

I want to retain the path to the decision. If it changes tomorrow, I should be able to point to a fact or a rule that changed along the way.

## Where the logic lives

Tenorm has a small evaluator written in Rust. Much of the domain knowledge lives in definitions that the evaluator reads. That includes roles, relationships between rules and the way time enters a case. The distinction matters when the same type of question comes up in a hundred places.

Consider a deadline. An application can scatter date calculations through forms, database queries and generated documents. It can also represent the start, the period and the relevant events explicitly. The second version gives me something I can inspect, reuse and test against another case.

The model is only useful if I can tell when it’s wrong. I compare answers with the expected outcomes of worked cases and with an independent reference. Matching a final answer is one check. I also care about which assumptions were needed to reach it.

## What I want a reader to see

When a result depends on a date, I want the person reading it to be able to change that date and see exactly which parts of the reasoning move. When information is missing, I want the interface to ask the smallest useful follow-up question.

That’s a long way from my original idea of automating a classroom exercise. The part worth building is a system that lets someone disagree with an answer at a specific step.

[Explore the worked examples in Tenorm](https://tenorm.legal/)

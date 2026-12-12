## 12 Nov · The cost of a long session

Suppose a coding agent prints a 500-line build log. How many times does the model read it?

The command runs once. Its output can stay in the conversation for hundreds of turns. Each time the agent asks the model what to do next, that log is part of the input again.

I built [pi-harness](https://github.com/samuelscheit/pi-harness) around Pi, the coding agent I use for my own work. It lets me test changes to prompts and tools on real programming tasks. The agent can even propose an experiment based on its own sessions.

The [first version of the metrics code](https://github.com/samuelscheit/pi-harness/commit/bef5c28a6c45f72feca2f37b84f7872e25f1d993) went into the repository on November 12. It breaks down each request by what the model was reading, including instructions, tool definitions and results. That makes it possible to follow one shell command’s output through the rest of the session.

The [initial analysis covered 1,616 sessions](https://github.com/samuelscheit/pi-harness/blob/e340f67b0549ba0ae5117ddfa3beb83b46e70da2/docs/research/context-engineering/07-evidence-from-our-sessions.md), almost all from Claude Code. Just 44 were from Pi. The older sessions covered the same projects and models, so they provided a starting point for deciding what to test.

<!-- demo:context -->

A long conversation might be expensive because the job is difficult. Shortening it might make the job harder still. How do you find out whether changing the instructions actually helps?

## 20 Nov · Testing a prompt change

Each experiment has a name and a file in Git. For each new session, the harness hashes the experiment name together with the session ID. Roughly half the sessions get the proposed change. The rest keep the usual setup. Reopening a session keeps it in the same group.

A nightly process called *dreaming* looks at what happened during the day. What did I have to correct? Where did the money go? It can propose a change, write down how much it expects to save and [start an experiment](https://github.com/samuelscheit/pi-harness/commit/dd563aff1799a83b55c0ddc4512e88201178e04d).

That first commit matters because it locks in the forecast before the results come in.

A model proposes the change. A [separate program](https://github.com/samuelscheit/pi-harness/blob/0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7/scripts/dream/judge.ts) decides whether to keep it. The next two commits show how those decisions can diverge.

## 21 Nov · A $1,100 forecast

Even when the model provider caches the conversation, reading the cached text costs money. How much could shorter command output save?

That morning the analysis counted **21,595 shell calls**. The average result stuck around for about **152 more requests**. Shell output accounted for roughly a third of the estimated cost in the sample.

The [proposal](https://github.com/samuelscheit/pi-harness/commit/1b290380e6bf9f3de64fbc871fa43cbeb946331a) added a rule to the prompt. Save the full build log to disk and show the agent the last 60 lines plus any matches for common error messages. If it needs more information, it can read the relevant part of the file.

<!-- demo:prediction -->

The last line of [the actual prompt](https://github.com/samuelscheit/pi-harness/blob/1b290380e6bf9f3de64fbc871fa43cbeb946331a/prompt/experiments/bash-output-budget.md) makes the trade-off explicit. The agent still has to run all the checks and read each failure. Only the way it reads the output should change.

## 22 Nov · The next morning

At 10:09 the harness [stopped its own experiment](https://github.com/samuelscheit/pi-harness/commit/0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7).

<!-- demo:budget -->

The cost of a single model turn barely moved, from $0.094 to $0.101. But answering one user request took about eight turns in the usual group and forty in the group with the new rule.

One possible explanation is extra trips back to the log. You ask for the last 60 lines. The compiler printed the useful error on line 61 from the end. Now you spend another turn asking for it. In a long session that means paying for the whole conversation again to recover one line you just went to some trouble to leave out.

There’s a second explanation in the same results table.

The usual group averaged **12.11 follow-up requests per session**. The group with the new instructions averaged **2.82**. A long session with lots of small follow-ups spreads its cost over more requests. One big task left running on its own may count as a single request.

<details class="method-note">
<summary>What counted as a request?</summary>

The [metrics query](https://github.com/samuelscheit/pi-harness/blob/0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7/extensions/metrics/queries/experiments.ts) calls this a *package*. Each user request, including a follow-up, counts once. Mid-turn steering messages are excluded. The comparison divides total cost by total requests in each group. A model turn is one call in the agent’s loop. It can take many turns to answer a single request.

There were 45 sessions with the usual instructions and 34 with the added rule. The comparison included three projects represented in both groups. Another 16 sessions belonged to projects that only appeared on one side. The judge resampled whole sessions and estimated a 99% interval of **+$1.19 to +$5.52** for the difference in cost per request. Prices throughout are model list prices.

</details>

Under the stopping rule, that was enough to end the experiment. Figuring out why the groups differed would require a closer comparison of what the agents were asked to do.

## 24 Nov · Two cheaper failures

In two other experiments the proposed settings had a lower average cost per request. The harness stopped both on quality grounds.

<!-- demo:quality -->

For the second experiment, a model reviewer read a selection of sessions without being told which settings produced them. It saw the user’s request, the answer, the tools the agent called and what failed. The [reviewer](https://github.com/samuelscheit/pi-harness/blob/14c4860f0c065ccf9d5530b15fe34e0c5db5c322/scripts/dream/review.ts) scored 40 sessions from one group and 54 from the other.

The two experiments failed different checks. In one, a larger share of tool calls returned an error. In the other, the agents’ answers scored lower in review. Those checks stop a cheaper setting from becoming the default when it leaves more work for the person who has to verify the result.

## 28 Nov · Did it even see the rule?

The harness also tries to learn from the corrections I make while working. If I have to repeat a rule the agent already has, the nightly report flags it. Sometimes the right fix is to enforce the rule in code.

On November 28 the report flagged six corrections across two sessions in one project. They all matched an existing rule. There was just one problem with the dates.

**All six corrections came before the matching instructions.** In some cases, the correction was the reason the instruction existed in the first place.

The report had compared yesterday’s conversations with today’s instructions.

The [corrected comparison](https://github.com/samuelscheit/pi-harness/commit/fbe55682fe72ac67280b4454baf12222764676c0) reconstructs the prompt in effect at the time of each correction. Pi records the initial prompt and subsequent changes. A rule can arrive halfway through a conversation. Even knowing which version of the repository the agent started with can give you the wrong answer.

## 6 Dec · Twenty-one new threads

At 22:53, a verifier in another project started 21 repair threads in twenty seconds.

A new check found comments in 117 files that still referred to a deleted script. The dispatcher tried to group the failures by the change that caused them. When it couldn’t find one, it fell back to the error signature.

The signature included the filename.

Those 117 failures produced 109 requests for repairs. The first batch started 21 conversations before it ran out of pending failures.

Keeping the filenames helps identify which references need a fix. Using them to decide how many agents to start turns a single missing script into dozens of independent jobs.

The [fix](https://github.com/samuelscheit/pi-harness/commit/ed35c34cd5a4463d4ece4561ab2d386cbbe3ece9) sends all outstanding failures to one repair thread. New reports join it until the last open failure is resolved. If we lose the thread, the replacement gets the whole outstanding set.

This bug is easier to isolate than the effect of a prompt change. Both versions of the dispatcher can be given exactly the same input.

A controlled replay compared the [old verifier](https://github.com/samuelscheit/pi-harness/blob/00057ddf8517319f4822d3b0e774c9431680e0e9/extensions/land/verifier.ts) with the fixed version. A temporary repository contained the same bad reference in 40 files before either verifier started watching. A new commit changed all 40 files and left the errors in place. Neither verifier could blame the new change. Each had to decide what to do with 40 filenames.

<!-- demo:dispatch -->

The [test setup](https://github.com/samuelscheit/pi-harness/blob/ed35c34cd5a4463d4ece4561ab2d386cbbe3ece9/test/land-verifier.test.ts#L36-L125) intercepted the requests to start conversations. No agents ran in the replay. With one file, both versions passed the same test. Four files were enough to expose the difference.

## What the log experiment leaves open

The build-log result needs the equivalent of that four-file test. Take the same failing build, the same starting files and the same tests. Give one agent the full output and the other the shorter version. Check whether each patch fixes the failure and count how often the agent has to look up a missing line.

That would separate two explanations for the extra turns. Did the agent have to keep going back for more information, or did the two groups happen to get very different jobs?

The 79 sessions were enough to reject a proposed default. The reason it cost more is still an open question.

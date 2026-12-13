# pi-harness article sources

The [initial analysis](https://github.com/samuelscheit/pi-harness/blob/e340f67b0549ba0ae5117ddfa3beb83b46e70da2/docs/research/context-engineering/07-evidence-from-our-sessions.md) covered 1,572 Claude Code sessions and 44 Pi sessions. The article reports the share of requests and spend in the 400k+ bucket. Prices use the model catalog. These are observational figures.

## Experiments

- [Output budget forecast](https://github.com/samuelscheit/pi-harness/commit/1b290380e6bf9f3de64fbc871fa43cbeb946331a) and [stop decision](https://github.com/samuelscheit/pi-harness/commit/0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7). The forecast estimates weekly savings. The stopping metric is estimated cost per user request. The turn count and follow-up mix differ between groups, so the data cannot explain the cause.
- [Cheaper delegated model](https://github.com/samuelscheit/pi-harness/commit/140d1021da8ba8cca56fa56d0ff97b4dcec4fc91) and [lower thinking level](https://github.com/samuelscheit/pi-harness/commit/14c4860f0c065ccf9d5530b15fe34e0c5db5c322). These use tool error rate and blind review score respectively.
- The [query](https://github.com/samuelscheit/pi-harness/blob/0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7/extensions/metrics/queries/experiments.ts) excludes mid-turn steering from the denominator. The generic table header in the commit still says 95%. The [judge](https://github.com/samuelscheit/pi-harness/blob/0db860f93ba0e0d6bdf4b56b22779e4da5fa8ae7/scripts/dream/judge.ts) passes its own 99% level to the comparison. The article uses the interval in the stop decision.
- [Corrections that preceded their own rules](https://github.com/samuelscheit/pi-harness/commit/fbe55682fe72ac67280b4454baf12222764676c0) documents the six corrections and the prompt reconstruction fix.

## Dispatch replay

The [incident report](https://github.com/samuelscheit/pi-harness/commit/ed35c34cd5a4463d4ece4561ab2d386cbbe3ece9) records 117 failed checks, 109 requests and 21 threads started in twenty seconds. The chart shows a separate controlled test. It uses no private sessions, API calls or live agents.

The test used the existing verifier test harness at the parent revision `00057ddf8517319f4822d3b0e774c9431680e0e9` and the fix `ed35c34cd5a4463d4ece4561ab2d386cbbe3ece9`. Each version uses its own fixture, real Git operations and a fake dispatcher. Each file already contains the same error at baseline, then changes without removing the error. This forces the old dispatcher to group by signature because neither version can attribute the failure to the latest change.

| Affected files | Open records in each version | Attributed to a change | Start requests before | Start requests after |
| --- | --- | --- | --- | --- |
| 1 | 1 | 0 | 1 | 1 |
| 4 | 4 | 0 | 4 | 1 |
| 40 | 40 | 0 | 40 | 1 |

To reproduce, use a temporary copy of each revision and the helpers preceding the first test suite in `test/land-verifier.test.ts`. Add this case after those helpers and run it with Node’s test runner.

```ts
for (const n of [1, 4, 40]) {
	test("replay " + n, async () => {
		const files = (value: string) => Object.fromEntries(
			Array.from({ length: n }, (_, i) => ["c/example-" + String(i).padStart(3, "0") + ".lf", value])
		);
		const lint = 'for f; do grep -q bad "$f" && { echo "$f:1: error [path_exists] names a deleted file"; exit 1; }; done; exit 0\n';
		const h = harness(
			{ rules: [{ match: ["c/**"], run: "sh lint.sh {files}", items: true }] },
			{ files: { "lint.sh": lint, ...files("bad") } }
		);
		const v = await h.verifier();
		await v.tick();
		await h.landAs("T1", files("still bad"));
		await v.tick();
		const open = readReds(common(h)).open;
		assert.equal(open.length, n);
		assert.equal(open.filter(r => r.culprit).length, 0);
		assert.equal(h.sends.length, 0);
		console.log({ n, starts: h.starts.length });
	});
}
```

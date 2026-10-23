# Diary — TypeScript arm, calibration trial

Append entries as you work, each starting with a UTC timestamp from `date -u +%H:%M:%S`
and one of these kinds:

- **friction**: what you tried, what happened, what you expected, what you did instead,
  and roughly how long it cost. Every diagnostic you hit is a friction entry; quote it.
- **lookup**: something you had to find out, where you looked, whether you found it.
- **surprise**: behavior that differed from what the code appeared to say, for good or ill.
- **pleasure**: something that was easier than you expected.
- **checkpoint**: `green` (all tests pass and the benchmark prints) or `done` (after the
  idiomatic/fast pass), with the exact commands that proved it.

Specificity is the only thing that matters here. The people who build this language
read every entry. Do not propose language changes; describe what happened.

---

15:06:36 **lookup**: Read REQUEST.md (T2), src/client.ts, src/harness.ts, test/client.test.ts. The staleness check is in `applyUpdate` at src/client.ts:297: `if (generation !== watch.generation || update.seq < watch.lastSeq) return false;`. The spec text quoted in REQUEST.md says "not greater than the last delivered seq is discarded", i.e. `seq <= lastSeq`; the code uses strict `<`, so an equal seq passes the fence, overwrites lastSeq with the same value, and calls every listener again. Found by reading; no search needed beyond the one function. The header comment points at ../../SPEC.md, which is outside this directory, so I did not open it and relied on the spec sentence quoted in REQUEST.md.

15:07:08 **pleasure**: Baseline before any edit: `bun test` → "17 pass, 0 fail, 69 expect() calls" in 606ms; `bunx tsc --noEmit` exit 0 with no output. No setup or install needed.

15:07:18 **friction**: Wrote two regressions first (test/client.test.ts, "T2. a duplicate or older seq is discarded" driving responses through FakeNet + the real runWatch loop, and "T2. applyUpdate reports a duplicate seq as not delivered" calling applyUpdate directly). Ran `bun test`; both failed as intended, confirming the diagnosis: the first with "error: expect(received).toEqual(expected) ... + \"update\", Expected - 0 Received + 1" at client.test.ts:229 (the second seq=5 delivery printed), the second with "Expected: false Received: true" at client.test.ts:246. Expected exactly this; cost ~10s.

15:07:40 **surprise**: The fix is one character (`<` → `<=`) and nothing else depended on equal-seq redelivery: all 17 pre-existing tests still pass, including the `drain` helper which answers every leftover request with "seq=99" repeatedly (those land after unsubscribe, so the watch is already gone and the fence is never consulted). Initial `lastSeq = -1` and the decoder rejects negative seqs, so a first update with seq=0 is still delivered under `<=`.

15:07:55 **checkpoint**: green. Commands, run from ./ts: `bun test` → "19 pass, 0 fail, 80 expect() calls, Ran 19 tests across 1 file"; `bunx tsc --noEmit` → exit 0, no output. (The checkpoint definition mentions "the benchmark prints"; this project has no benchmark script in package.json or src/, so there was nothing to run for that part.)

15:08:19 **pleasure**: Idiomatic pass, kept small on purpose. `update.seq <= watch.lastSeq` already reads like the spec's "not greater than", so I left it alone instead of rewriting it as `!(update.seq > watch.lastSeq)`. The only edit: `applyUpdate`'s doc comment used to say "Returns whether it was delivered (not discarded as stale)", and that wording had arguably encouraged the strict `<`. It now spells out both discard rules (older generation; seq not greater than the last delivered). I kept both regressions: one goes end to end through FakeNet and runWatch, with the generation held fixed and asserted, and one checks `applyUpdate`'s boolean return directly. They follow the existing tests' setup()/drain() pattern, so they needed no new harness code.

15:08:26 **checkpoint**: done. Commands, run from ./ts: `bun test` → "19 pass, 0 fail, 80 expect() calls, Ran 19 tests across 1 file"; `bunx tsc --noEmit` → exit 0, no output. Net diff: one operator in src/client.ts:298 (`<` → `<=`), a two-line doc comment in src/client.ts, and two new tests in test/client.test.ts.

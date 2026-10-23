# Diary — TypeScript arm, rung 1 change task t2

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

13:31:49 **lookup**: Read REQUEST.md, then ts/src/client.ts, ts/src/harness.ts and ts/test/client.test.ts in full (one `cat -n` each). The header comments of client.ts and harness.ts point at `../../SPEC.md`, which is outside this directory, so I did not open it; REQUEST.md quotes the rule that matters ("a response whose `seq` is not greater than the last delivered `seq` is discarded"), so the spec was not needed. Found it in under a minute.

13:31:49 **surprise**: The defect is a single comparison in `applyUpdate`, client.ts:297: `if (generation !== watch.generation || update.seq < watch.lastSeq) return false;`. `<` lets an update with `seq === lastSeq` through, so a resent duplicate is delivered again. The code reads as if it implements the spec until you compare the operator against "not greater than". `WatchState.lastSeq` starts at `-1` and `decodeUpdate` only accepts `\d+`, so changing to `<=` still delivers a first update with `seq=0`.

13:32:00 **pleasure**: Baseline before touching anything: `bun test` → 17 pass, 0 fail, 69 expect() calls, 36ms; `bunx tsc --noEmit` exit 0, no output. No setup or install needed.

13:32:15 **friction**: (intended) Added two regression tests in the `subscriptions` describe block before fixing: one drives `applyUpdate` directly with gen g and seq 5, 5, 4, 6 exactly as the acceptance text says; one sends the same sequence through `FakeNet.respond` so the watch loop's decode path is covered. `bun test` failed as expected: `error: expect(received).toBe(expected) Expected: false Received: true` for the second seq=5 call, and `- Expected - 0 / + Received + 1` (an extra "A") on the network-level test. 17 pass, 2 fail. Cost: ~15s, it was the result I wanted.

13:32:15 **pleasure**: The existing `setup()`, `watchOf()` and `drain()` helpers in the test file covered everything the new tests needed; test 5 already showed how to get the generation and call `applyUpdate` by hand. The network-level test worked first time by alternating `await scheduler.yield()` and `net.respond(...)`, the same rhythm test 2 uses.

13:32:29 **surprise**: DIARY.md defines checkpoint `green` as "all tests pass and the benchmark prints", but there is no benchmark in ts/: package.json has only `test` and `typecheck` scripts and no file under src/ or test/ prints a benchmark. I took green to mean tests plus type check, as the task instructions say.

13:32:29 **checkpoint**: green. Fix: client.ts:297 `update.seq < watch.lastSeq` → `update.seq <= watch.lastSeq`. Proved by `cd ts && bun test` → 19 pass, 0 fail, 80 expect() calls (17 original + 2 new); `cd ts && bunx tsc --noEmit` → exit 0, no diagnostics.

13:32:56 **lookup**: Idiomatic pass, bounded to the diff. The fix is one operator and already matches the surrounding style, so I left the code alone. The one gap was the `applyUpdate` doc comment, which said "not discarded as stale" without defining stale, and that undefined rule is where the bug was. I reworded it to "fetched at an older generation, or with a `seq` not greater than the last delivered", using the spec's wording. I kept the tests as written: they use the file's existing helpers and the `expect(...).toEqual([...])` output checks of tests 1–9.

13:32:56 **checkpoint**: done. `cd ts && bun test` → 19 pass, 0 fail, 80 expect() calls, 35ms; `cd ts && bunx tsc --noEmit` → exit 0, no diagnostics.

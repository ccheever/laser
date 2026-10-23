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

15:07:58 **lookup**: Read REQUEST.md, src/client.ts, src/harness.ts and test/client.test.ts in full (about 1 minute). Both source files point to "../../SPEC.md" for the spec, but that is outside this directory so I didn't open it. The request text quotes the rule I needed ("seq not greater than the last delivered seq is discarded"), so the missing spec didn't block anything. Baseline before any edits: `bun test` gave 17 pass / 0 fail / 69 expect() calls; `bunx tsc --noEmit` exited 0 with no output.

15:07:58 **lookup**: Found the defect by searching for `lastSeq`. In `applyUpdate` (src/client.ts:297) the fence was `update.seq < watch.lastSeq`. That only drops strictly older seqs, so an equal seq passed, set `lastSeq` to the same value and called every listener again. The fix is one character: `<` becomes `<=`. `WatchState.lastSeq` starts at -1 and `decodeUpdate` only accepts `seq=(\d+)`, so seq 0 still gets through as the first delivery after the change.

15:07:58 **pleasure**: The harness made the regression easy to write. `FakeNet.respond` answers the oldest in-flight GET, and two `scheduler.yield()` calls around it fully drive one iteration of the `runWatch` loop. The acceptance sequence 5, 5, 4, 6 became a four-line `deliver(seq)` helper inside the test that goes through the real decode/fence/deliver path, not `applyUpdate` directly. All four deliveries use the same generation (g = 1) because there is a single `observe`.

15:07:58 **surprise**: The existing `drain` helper answers every leftover fetch with `seq=99` and could have collided with the stricter fence. It doesn't, because every test unsubscribes before draining, so `watch.removed` is set and `runWatch` skips `applyUpdate`. No existing test depended on the old `<`.

15:07:58 **checkpoint**: green. I confirmed the regression test is real by reverting to `<` (sed), which made `bun test` report "(fail) subscriptions > T2. a resent or older seq is discarded" with "Expected - 0 / Received + 1", i.e. an extra "update" print. Then I restored `<=`. Commands, run in ./ts: `bun test` gives 18 pass / 0 fail / 74 expect() calls; `bunx tsc --noEmit` exits 0 with no output. The checkpoint definition mentions "the benchmark prints", but this project has no benchmark script (package.json only has `test` and `typecheck`), so there was nothing to run for that part.

15:08:26 **checkpoint**: done. The idiomatic pass was bounded to one edit. The `applyUpdate` doc comment used to say only "not discarded as stale"; it now states both discard rules (older generation, and `seq` not greater than the last delivered `seq`), so the `<=` explains itself. I left the fix as a one-character operator change. The test mirrors the loop style of existing test "2." and uses the same setup/unsubscribe/drain teardown as its neighbours. Commands, run in ./ts: `bun test` gives 18 pass / 0 fail / 74 expect() calls; `bunx tsc --noEmit` exits 0 with no output. There was no performance work to do: the change adds no allocations or branches.

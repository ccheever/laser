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

15:07:12 lookup: read REQUEST.md (T2: duplicate seq redelivered) and src/client.ts. The fence is in `applyUpdate` at src/client.ts:297: `update.seq < watch.lastSeq`. Spec says "not greater than" is discarded, i.e. `<=`. Found by reading; took about a minute. Baseline before any change: `bun test` 17 pass / 0 fail, `bunx tsc --noEmit` exit 0.

15:07:55 pleasure: wrote two regressions in test/client.test.ts. One runs the acceptance sequence directly through `applyUpdate` (seq 5, 5, 4, 6 at the same generation, checking the boolean return and the printed lines). The other sends the same sequence through `FakeNet.respond` so the duplicate comes in the way users see it. Both were quick because `setup()`, `watchOf` and `drain` already existed and the pattern in test 2 carried over without changes. To prove the tests catch the bug, I put `<` back with `sed -i ''` and ran `bun test`: 17 pass, 2 fail. Test 1 printed "Expected: false / Received: true" on the second seq=5. Test 2 printed "- Expected - 0 / + Received + 1". Then I restored `<=`.

15:07:55 checkpoint: green. Change: src/client.ts:297 `update.seq < watch.lastSeq` → `update.seq <= watch.lastSeq`. Commands, run in ./ts: `bun test` → 19 pass, 0 fail, 83 expect() calls. `bunx tsc --noEmit` → exit 0, no output. The project has no benchmark, so "benchmark prints" did not apply. No compiler or test-runner diagnostics came up while I worked, so there are no friction entries.

15:08:21 checkpoint: done. In the idiomatic pass I spelled out both discard conditions (older generation; `seq` not greater than the last delivered) in the doc comment on `applyUpdate` (src/client.ts:285-289). I made no other code changes: the fix is a one-character comparison, and the tests follow the existing `setup()`/`drain()` pattern. Commands, run in ./ts: `bun test` → 19 pass, 0 fail, 83 expect() calls. `bunx tsc --noEmit` → exit 0.

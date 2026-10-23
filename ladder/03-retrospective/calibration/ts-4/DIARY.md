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

15:06:33 **lookup**: Read REQUEST.md (T2: duplicate `seq` re-delivers). Read src/client.ts, src/harness.ts, test/client.test.ts in full. The fencing check is in `applyUpdate` at src/client.ts:297: `if (generation !== watch.generation || update.seq < watch.lastSeq) return false;`. A strict `<` lets `seq === lastSeq` through, so a resend of the last update calls listeners again. Spotted on first read of the file; took about a minute.

15:06:33 **lookup**: src/client.ts and src/harness.ts both say "See ../../SPEC.md". That resolves to the trial directory, which has only REQUEST.md, DIARY.md and ts/. No SPEC.md exists, so the rule "a response whose `seq` is not greater than the last delivered `seq` is discarded" comes only from REQUEST.md. Did not look further, since everything outside this directory is off-limits.

15:06:45 **checkpoint** (baseline, before any change): `bun test` → 17 pass, 0 fail, 69 expect() calls; `bunx tsc --noEmit` → exit 0, no output.

15:07:18 **pleasure**: Added two regression tests before touching the code: one calls `applyUpdate` directly with the acceptance sequence (5, 5, 4, 6 at the same generation), and one feeds the same seqs through `FakeNet.respond` so the real `runWatch`→`decodeUpdate`→`applyUpdate` path runs. Both failed in the way I predicted. Bun's diff output: `error: expect(received).toBe(expected) / Expected: false / Received: true` for the direct test, and `- Expected - 0 / + Received + 1` for the network test (three prints instead of two). Being able to drive the watch loop deterministically with `scheduler.yield()` + `net.respond()` made the end-to-end regression a six-line loop.

15:07:39 **surprise**: Before the fix I checked whether the `drain` test helper (it answers leftover requests with `seq=99`) or any existing test depended on equal-seq re-delivery. None did: every existing test either uses strictly increasing seqs or sends `seq=99` after the watch is removed, where `applyUpdate` returns early on `watches.get(query) === undefined`. The fix is one character, `<` → `<=`. `lastSeq` starts at -1 and `decodeUpdate` accepts only `\d+`, so the first update (including `seq=0`) still gets through.

15:07:39 **checkpoint** green: `cd ts && bun test` → 19 pass, 0 fail, 80 expect() calls (17 existing + 2 new T2 tests); `bunx tsc --noEmit` → exit 0, no output. There is no benchmark in this project (package.json has only `test` and `typecheck` scripts), so the "benchmark prints" part of the green definition doesn't apply.

15:08:20 **lookup**: Idiomatic pass, kept to the edited code. The file numbers its tests and uses `13b` for later additions, so I renamed my two `T2.` tests to `9b.` and `9c.` to sit after test 9, the other `applyUpdate` fencing test. I renamed the local `g` to `generation` to match test 9. I updated the `applyUpdate` doc comment from "not discarded as stale" to say what is discarded: an older generation, or a `seq` not greater than the last delivered one. No other code changed; the fix stays `<` → `<=`. I made these edits with a small python3 string-replace script rather than separate Edit calls, and there were no diagnostics.

15:08:20 **checkpoint** done: `cd ts && bun test` → 19 pass, 0 fail, 80 expect() calls, 1 file; `bunx tsc --noEmit` → exit 0, no output.

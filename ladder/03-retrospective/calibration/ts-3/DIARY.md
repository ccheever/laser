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

15:06:38 **lookup**: Looked for where `seq` is compared. `grep`-level reading of src/client.ts found one site: `applyUpdate`, line 297, `if (generation !== watch.generation || update.seq < watch.lastSeq) return false;`. The spec rule quoted in REQUEST.md ("not greater than the last delivered seq is discarded") means equal must also be discarded, so `<` should be `<=`. Found in about 30 seconds; the function is small and exported, which made it easy to target directly from a test. The header comment points at `../../SPEC.md`, which is outside this directory, so I did not open it and worked from REQUEST.md's wording alone.

15:07:09 **pleasure**: Baseline `bun test` (17 pass, 0 fail, 69 expect() calls, ~1.1s) and `bunx tsc --noEmit` (exit 0, no output) were both clean before I touched anything, so any later failure would be mine.

15:07:20 **surprise**: Wrote two regressions before the fix: one calling `applyUpdate` directly at generation g with seqs 5, 5, 4, 6, and one driving the same seqs through `FakeNet.respond` so the watch loop's decode path is covered too. Both failed as predicted: `expect(received).toBe(expected) Expected: false Received: true` on the second seq=5, and the end-to-end test's `toEqual` showed `+ Received + 1` (an extra "update" line). Seq 4 was already rejected by the old code; only the equal case leaked. The bug is a one-character off-by-one, while the doc comment above it ("not discarded as stale") gives no hint which comparison was intended.

15:07:41 **checkpoint**: green. Changed `update.seq < watch.lastSeq` to `update.seq <= watch.lastSeq` in ts/src/client.ts `applyUpdate`. Commands, run from ts/: `bun test`: 19 pass, 0 fail, 80 expect() calls; `bunx tsc --noEmit`: exit 0, no diagnostics. All 17 pre-existing tests still pass. (The project has no benchmark; the green criterion here is tests plus type check.)

15:08:18 **checkpoint**: done. Idiomatic pass, kept small: rewrote the `applyUpdate` doc comment so the discard rule is stated in place ("an update from an older generation, or whose `seq` is not greater than the last delivered one, is discarded") instead of the old, vaguer "not discarded as stale". Renamed the end-to-end regression to "T2b." to follow the file's existing `13b.` convention for a paired test. I left the guard as a single `||` condition because that is how the surrounding code is written. Commands, run from ts/: `bun test`: 19 pass, 0 fail, 80 expect() calls; `bunx tsc --noEmit`: exit 0, no diagnostics. No friction entries this trial: no compiler or test-runner diagnostic came up apart from the intended red run at 15:07:20.

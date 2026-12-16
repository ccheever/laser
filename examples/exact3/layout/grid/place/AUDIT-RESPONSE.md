# Grid placement audit response

## Round 2 at 03cc742837

The reviewer confirmed both assignments at rung 3 and found one gap
in the evidence. The two rows still cover 576 placement lines and 120
repeat lines. This pass changes the harness and tests. The production
K and the Rust adapters are unchanged.

### G1. ClearOccupancy charge size

[The Rust harvest](oracle/phases.rs) now records the original step
function on either side of two cleanup boundaries. Each locked row or
wide word takes one visit to remove. The loop needs one more visit to
observe that the stores are empty. With 63 locks, that last visit fits
in the first charge. With 64 locks it needs another charge. A raw child
walk matches the reviewer's initial gather cost.

| Rust input | Total step calls from the pinned Rust |
| --- | --- |
| 62, 63, 64 rows locked in sparse row flow | 379, 385, 392 |
| 126, 127, 128 locked rows | 764, 770, 777 |
| 62, 63, 64 distinct wide words at line 66 and one auto item | 260, 264, 269 |

The [committed vectors](oracle/vectors.txt) contain every step, its
result and phase, bounds, counts and published items. The default
check regenerates them, checks their bytes and replays them through
gd_place_step and the native owner. The [seeded faults](oracle/mutations.tsv)
change just the clear loop. M14 (63 visits) fails on 63, 126 and 127
locks and on 63 wide words. Its converse (65 visits) fails on 64 and
128 locks and on 64 wide words. Both the earlier measured walk and
the new raw walk detect the change at 64 locks. This distinguishes the clear
loop from the separate 64-cell probe and mark loops.

### Other mutations and observations

* M2 changes the group-2 extent refusal tag from 3 to 4. Gather caps
  the automatic span and the existing extent at the same maximum.
  Extending the minor axis to the larger of those two widths is safe.
  [The private test](oracle/phase_replay.lsrk) injects spans 6, 7 and 8
  before the transition with maximum 7. The invalid state must refuse
  without extending the bound. M2 fails that test alone.
* M11 swapped the axis that tracks the automatic span. The earlier
  integration check already caught it. The new Rust traces put spans
  6, 7 and 8 on the minor axis of an empty grid in both flows with a
  limit of 7. M11 now fails two replay cases. The above-limit input
  refuses during gather on both axes.
* The other reported edits already failed. The binding probe now
  enumerates the generated operations and rejects any missing control.
  All 26 bypasses and the separate overwritten coverage reply are
  rejected. These include F2 (absolute edges) and F3 (coverage).
* The frame reads items only after successful publication. The
  adapter keeps unfinished items private on refusal. The audit's
  large-index timing difference also had equal results. Neither
  observation calls for a solver change. The earlier duplicate
  ledger entry and dead extent guard remain absent.

The [Linux run](evidence.json) uses compiler 3214567e and Exact3
fa6a2bcc. The replay checks every requested file, test name and
completion status in version 2 reports. It requires actual failed
tests for negative controls. The 488 targeted tests and 106 supplemental
tests run on optimized native, sanitized native, Pilot and Wasm.
The 258 native owner sequences include 84 phase traces with 9,798
steps. All 40 targeted faults failed. The new kmutate runs rejected
40 of 40 phase edits and 38 of 40 order edits. At order.lsrk lines
148 and 149 the surviving edits assign an equal value to the stored
minimum or maximum. The [neighbor checks](oracle/stock/survivors.lsrk)
exercise equality and both sides of those comparisons. See the
[study](oracle/stock/research.md) for mutation provenance, stress,
integration and timing.

## Round 1

The independent review of 49a000de2 confirmed repeat.rs at rung 3
and placement.rs as partial at rung 3. The review found no discrepancy
in repeat results. The integration branch subsequently incorporated
the missing retirement behavior in f33ada5af. The [group table](coverage.csv)
now records both files as complete at rung 3, with 120 and 576 lines
respectively. This is the group's integration result. No independent
rung 4 review is claimed.

### G1. The parent table overstated placement

The lead removed the duplicates. The parent now reads the group's
two rows directly, and the combined inventory verifies 22 distinct
paths. [For the lead](NOTES.md#for-the-lead) describes the evidence
refresh after merging these tests.

The old adapter discarded queued work when a draft was cancelled.
It differed at 370 of 440 stops in the original comparison and at
2,412 of 2,924 in the expanded one. The integrated owner hands the
pending counts to the frame, which holds the session and calls K to
consume one record for each iterator item.

Run `python3 oracle/stock/retire.py --integrate` to reproduce the
[queue and native checks](oracle/stock/retirement.json). Both original
schedules and 16 additional ones agree at all 2,924 stops, covering
both flow axes, each coverage mask, refusals after seven to nine
ordered entries and cleanup across a 64-entry batch. The test also
interleaves two batches of nine and checks exhaustion.
`python3 oracle/stock/mutations.py` removes each of five batches from
a copy of the actual owner in turn. The default `./check.sh` includes
these comparisons and mutations.

### G2. The review machine lacked wasm-ld

[Linker selection](oracle/stock/linker.py) asks rustc for its target
library directory and uses the bundled WebAssembly driver when present.
It passes the linker explicitly to Clang, including on hosts whose
Clang would otherwise seek a versioned executable. If the driver is
absent the check uses PATH or Clang's default. A failed build or missing
execution fails the run. The [clean Linux run](evidence.json) records
the actual linker, 227 portable Wasm cases and 594 full Wasm cases.
The two sets overlap. macOS arm64 was unavailable for this rerun.

### Dead extent branch and surviving reviewer changes

The audit controls run inside `./check.sh` after rebuilding the
[boundary answers](oracle/stock/boundaries.txt) with the pinned Rust.
The [record](oracle/stock/evidence.json) labels the input domain and
failure count for each control.

| Review change | Resolution and check |
| --- | --- |
| A7, axis below two changed to at most two | The K-only flag test covers axes one and two, with presence zero and one. The Rust style always reports no repeat on axis two. The mutant is equivalent at the Rust boundary. One rejection comes solely from the private K contract. |
| A9, nonzero minimum changed to positive | Inject raw minima −1, 0 and 1 into private Rust geometry before running RepeatPlan::step. The negative minimum catches this change. Public geometry clamps negative minima. |
| A10, insertion past the end changed to at or past the end | Call the wide K guard at fixed count 2³² with insertion one below, equal and one above. Equal returns the grid limit and above returns unsupported. The test uses counts directly without allocating a template of that size. |
| A12, removal of an unreachable underflow refusal | Removed the branch in lines.lsrk. After checked addition, high ≥ start + span and low ≤ start. Thus high − low ≥ span ≥ i64::MIN. Five Rust vectors exercise the sum and subtraction limits. An adjacent fault that rejects equality with i64::MIN fails twice. |

The remaining ten K changes already failed the reviewer's original replay.
The check retains the [binding controls](oracle/stock/calls.py) that
caught F1, the Rust replacement for track lookup. The 24 binding checks
now exercise coverage in place of delta enumeration. Two additional
skips exercise retire and release. A separate control replaces the
returned signed delta with zero. Each must reach its fault and fail.

### Independent sampling and evidence scope

The [kmutate sample](oracle/stock/linux/kmutate.tsv) covers all
seven implementation files. Only owner.lsrk changed for the shared
coverage handoff. Its new sample rejected 40 of 40 mutations. The combined tests rejected 270 of 280
edits, including the private-only A7 rejection. These tests cover
direct K and private state inputs, so the count includes changes
invisible at the Rust API. Each survivor
has a [specific equivalence explanation](mutation-survivors.tsv).
Run `python3 oracle/stock/survivors.py` to repeat the checks at equality
and on each side with the original join and each documented change.
See the [study](oracle/stock/research.md) for reproduction and results.

This group has no vendored base files, text decoder, floating-point K
operations or serde adapter. Its K sources are committed. The
`./check.sh build` mode requires no Rust source tree. Both rows remain at rung 3.

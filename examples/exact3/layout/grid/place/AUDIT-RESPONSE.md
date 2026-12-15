# Grid placement audit response

The independent review of 49a000de2 confirmed repeat.rs at rung 3
and placement.rs as partial at rung 3. The review found no discrepancy
in repeat results. The [group table](coverage.csv) retains these two
ratings. The line counts are 120 and 576 respectively.

## G1. The parent table overstates placement

[For the lead](NOTES.md#for-the-lead) gives the corrected placement
row and the change to use the group's two canonical rows under R6.
The parent table and the production retirement implementation belong
to the lead. The parent still calls placement complete. The [parent
proposal](oracle/stock/grid-manifest.patch) removes both duplicates
and collects fresh evidence from scratch. At 49a000de2 its place
rows pass the uniqueness, path and length checks. The full parent
inventory stops earlier on an unrelated geometry status mismatch
detailed in the handoff.

The group keeps placement partial because the integrated adapter
discards queued work when a draft is cancelled. Run
`python3 oracle/stock/retire.py` from this directory. The original
370 differences in 440 prefixes reproduce. The expanded comparison
finds 2,412 differences in 2,924 prefixes. It covers both axes,
each coverage mask, refusals after seven to nine queued entries
and cleanup that crosses a 64-entry batch.

Run `python3 oracle/stock/retire.py --patch --integrate` to check the
[proposed fix](oracle/stock/retirement.patch) separately. It holds
the K owner for the frame and consumes one record for each iterator
item. The [proposal results](oracle/stock/retirement.json) show the
queue comparisons and the native test counts. The test also interleaves
two batches of nine entries and checks that both are exhausted.
`python3 oracle/stock/mutations.py` drops each of five batches in turn.
All five fail on the queue comparison. The production check uses
the original owner and adapter.

## G2. The review machine lacked wasm-ld

[Linker selection](oracle/stock/linker.py) asks rustc for its target
library directory and uses the bundled WebAssembly driver when present.
It passes the linker explicitly to Clang, including on hosts whose
Clang would otherwise seek a versioned executable. If the driver is
absent the check uses PATH or Clang's default. A failed build or missing
execution fails the run. The [clean Linux run](evidence.json) records
the actual linker, 227 portable Wasm cases and 578 full Wasm cases.
The two sets overlap. macOS arm64 was unavailable for this rerun.

## Dead extent branch and surviving reviewer changes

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
caught F1, the Rust replacement for track lookup. All 24 individual
skips must reach their named bypass and fail.

## Independent sampling and evidence scope

The [new kmutate sample](oracle/stock/linux/kmutate.tsv) covers all
seven implementation files. The combined tests rejected 270 of 280
edits, including the private-only A7 rejection. These tests cover
direct K and private state inputs, so the count includes changes
invisible at the Rust API. Each survivor
has a [specific equivalence explanation](mutation-survivors.tsv).
Run `python3 oracle/stock/survivors.py` to repeat the checks at equality
and on each side with the original join and each documented change.
See the [study](oracle/stock/research.md) for reproduction and results.

This group has no vendored base files, text decoder, floating-point K
operations or serde adapter. Its K sources are committed. The
`./check.sh build` mode requires no Rust source tree. No audit rung
was raised.

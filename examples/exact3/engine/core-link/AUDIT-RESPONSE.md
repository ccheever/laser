# Core-link audit responses

The counts below describe the audited revisions. For subsequent
ownership changes and the current run, see [the study](research.md)
and [evidence](evidence.json).

## Round 3 audit of b237b63466

The reviewer found a real adapter panic, two faults missed by the test
suite and a fallback missed by the reply check. Commit 96ea53a25a
lowered all four rows and added the failing plan before the fix.
Commits 712a55fe64 and 89188fbc99 implement the fixes and controls.

### 1. Shared binding ranges

[The reproducer](oracle/shared_bindings.rs) compiles the text component,
reuses range 0..1 of a single Style 92 binding with bytes [3, 40], then
encodes, decodes and validates the plan. With two nodes the old wrapper
exited 101 at tier2.rs line 78, reporting `range end index 4294967295
out of range for slice of length 3`. Rust returned two promotions.

[All three wrappers](oracle/adapter/tier2.rs) now reserve one triple
per occurrence across node ranges. K still walks ancestry, applies
exclusions and selects promotions. [The mixed test](oracle/bindings.rs)
compares 1, 2, 3 and 5 promotions, their presence and the lists for
implicit, empty and node-zero exclusions. The replay tries exact and
one-word-short loans for nonempty outputs. The CLI also reads the
two-, three- and five-node encodings. Of one million generated plans,
750,000 have shared ranges. All 17 million comparisons and three
million Tier 2 reply challenges passed.

### 2. Extra font-stack operands

The K arity guard was correct. [The CLI cases](oracle/cli.rs) now
include `--font-stacks - --HAS-IMAGES --tier2-text`. The stock main
exits 1 and identifies `--font-stacks` as the file it cannot read.
[The generator](oracle/argv.rs) ran both mains with the same host,
including 200,000 extra-operand cases in one million. It compares the
status, writes and both output streams. Changing the length check from
`==4` to `>=4` (M6) fails `laser_test_cl_15`.

### 3. Short buffers inside quoted family names

[The new stacks](oracle/plain_font.rs) use index 8 and one plain family
of 1, 40 or 200 bytes. The full encodings contain 33, 72 and 232 bytes.
[The replay](oracle/replay.py) tries every shorter buffer for all
nonempty font results. [The native comparison](oracle/cross.rs) checks
337 short loans for UINT32_MAX, compares the exact bytes at capacity
and exercises the adapter's 128-byte growth path. M11, changing
`p>=dst.len` to `p>dst.len`, fails `laser_test_cl_6`. Both M6 and M11
are permanent [named regressions](oracle/regressions.py).

### 4. Returning the Rust mask for tab plans

[The comparison](oracle/cross.rs) perturbs every K-decided reply,
including each repeated entry, and remembers any failure. It found
985 matching answers across 81 entries on 16 apps and eight collections.
Five plans have a tab route. The eight stock early exits before border
reduction are verified separately, including that K was never called
for that reduction. The discarded-reply run isolates each of the 81
stock substitutions against the other entries' observed results.
The CLI separately rejects discarding either the action or the message.

The tab-only control exits 42 and names only `development`. A separate
scratch build also replaced the actual mask expression in the overlaid
Rust adapter, keeping the K call and using the Rust mask for tab plans.
It gave the same failure. The SVG-only control still detects just
`plan_tier2_text_promotions`.

### Reproducibility and limits

[The mutation runner](oracle/mutate.py) checks the compiler identity,
ordered join, local, shared and vendored K, vectors, private cases and
replay scripts. A focused Wasm replay runs first. Accepted faults face
the entire frozen Wasm suite. These counts measure replay coverage.
The million-case native comparisons run separately. Changing the
shared core declarations and replay inputs invalidated every old group,
including 23 from 335a4d45. All 33 groups were rerun on 3214567e.
The two Wasm stages rejected 1,254 of 1,278 seeded changes. All 24
survivors have [equivalence notes](mutation-survivors.tsv).

All six base files match snapshot 007. The two core stamps now come
from the shared journal. The source for the plan layout is the copy
in core-plan/display/vendor/plan. All 48 vendor files match by content.
Native and Wasm builds succeeded without a Rust tree. The optimized
host probes also check signed-zero ties and buffer growth through
UINT32_MAX. They exercise the growth calculation without allocating
multi-gigabyte fields. The single-loan ABI remains bounded by u32.

[The clean run](evidence.json) passed all 2,318 replays on four
backends, 61 mixed core-link tests (18 ignored), 21 dependent tests
and 54 CLI comparisons. Both full builds stopped at E0063 in the
unchanged Links fixtures. The [ledger](coverage.csv) restores the
four corrected rows to rung 2 and leaves six production rows partial.
The full result stays false. No test file receives replay credit.

## Audit of 546253a9c

The reviewer found two missed faults and a gate that could not finish
in the review window. No incorrect result was reported for the original K.

### 1. Infinite em lengths

Changing the strict finite-bit test in box_values.lsrk to an inclusive
comparison passed all 255 original grouped checks. The [Rust probe](oracle/boxes.rs)
now supplies both signs of the largest finite binary32 value and both
infinities for every sampled property. WIDTH accepts the finite values
and rejects both infinities. The [mixed check](oracle/cross.rs) also
calls WIDTH directly. [M2](oracle/regressions.py) changes only that
comparison in a scratch copy and requires a failing exported test.
The original K guard agrees with Rust and remains unchanged.
Commit 6bf18522b1 froze 32 additional answers. Replaying the identical
mutant now fails `laser_test_cl_20` in the 287-check box group.

### 2. A discarded Tier 2 answer on SVG plans

The old first-hit rule let an ordinary plan satisfy the check before
the SVG plan ran. [Cross](oracle/cross.rs) compares the stock and mixed
answers first and then changes each reply independently, retaining every
failure. Each application gets six challenges covering presence, automatic
promotions and four skip arguments (absent, empty, nodes 0 and 1, all
nodes). A separate `--discard-svg` control returns the stock answer after
the K call only for SVG plans. The gate requires exit 42 with exactly
`plan_tier2_text_promotions` missing. The two whole-run controls remain.
[Generated plans](oracle/bindings.rs) also challenge all three entries
for each input. The adapter reserves one output slot even for zero
bindings so that changing an empty answer is observable.

In a separate scratch copy I inserted the actual discarded-result
branch after the FFI call. Plans containing kind 7 returned the stock
core-plan computation with Rust SVG ancestry. The old executable
accepted all 861 comparisons. With the same altered adapter, the new
one made 90 challenges on 14 ordinary plans and one SVG plan. It exited
42 with only `plan_tier2_text_promotions` missing. This test preceded
the additional grid entry.

### 3. Reproducible check duration and exit status

The [index](mutation-index.json) preserves compiler provenance for
unchanged suites. [The runner](oracle/mutate.py) verifies their rows and
equivalence reasons and reruns changed suites. Explicit sweeps merge
results by file. [The gate](oracle/check.py) checkpoints each stage,
requires complete compiler test entries and records every integration
failure. Its default status covers the claimed rungs. `./check.sh full`
adds the unmodified full-build requirement. Both modes run the same tests.
The twenty unedited reference expressions still omit Links.clipboard.
A different diagnostic, a changed failing fixture or a failure on only
one side stops the gate.

Commits 7a5ad043b8 and 76ab96fd5e record fresh sweeps on 3214567e for
Tier 2, box values and the new template store. They refused 115 of 119.
The other 24 files retain 909 refusals from 924 attempts on 335a4d45.
All 19 surviving changes are documented in the [register](mutation-survivors.tsv).
No sweep timed out.

The final gate ran from a clean export of 76ab96fd5e in 1,348.68 s
with the Cargo cache warm. It exited 0 for the claimed scope and
recorded both unmodified builds at exit 101. The runner also repeated
the 40 product mutations because the next private test added one
trailing blank line to its generated suite. The result rows were
byte-identical. The index keeps both runs. The clean gate validated 26
retained groups and ran one. A scratch edit to a retained result row
failed its digest check. The seven named mutations all failed in the
expected test groups.

## Earlier reviews

Both earlier reports reviewed the same baseline. The five affected source rows
were reduced to partial at rung 1 in 6410be84d while the findings were
open. The [ledger](coverage.csv) states the scope of each row. The
[gate record](evidence.json) includes unsuccessful commands and both
toolchain versions. No unmodified suite or example gets credit for a
partial run.

## Finding 1 in both reports — wrong font size

Commit 9db8f95e3 froze the Rust results before replacing the evaluator.
With the old vendor, `./check.sh replay dimensions.lsrk` passed 145 of
149. Cases 0, 6, 12 and 18 failed on optimized native, ASan/UBSan and
Pilot. They invert a 100% min or max viewport operation with opposite
signed zeros, in both operator precisions. Min at [+0, −0] must give
zero after inversion and narrowing. Max at [−0, +0] must give 33,554,432.

Commit bfb9fe1db refreshed the shared core-layout evaluator and the
adapter that supplies its target-specific tie rule. All 149 cases then
passed. The replay exercises both settings on the shared cases. The
mixed adapter supplies the actual host setting. The new
[font inputs](oracle/dimensions.rs) include NaNs in either dimension,
unequal dimensions in both orders, infinities and clamp neighbours.
General calculation trees and fallback substitution remain in Rust.

The same refresh updated five other engine files. After the next
integration merge, 21305fa90 refreshed three more core-plan bytecode
files for flow, domains and queries. All 46 vendored files were compared with their
providers. The gate prints the matching snapshot for every base file
and rejects edited or stale versions. All six now match snapshot 007.

## Finding 2 in both reports — bypassed or ignored K replies

The original global call count could rise because of an unrelated call.
The [scratch instrumentation](oracle/challenge.py) now perturbs a named
reply *after* successful execution. [The comparison](oracle/cross.rs)
first requires the real mixed answer to equal stock Rust. It then requires
the named call to complete and the altered reply to change an observed
result for that entry. A child process isolates the static layout cache.
Private accessors expose box support and lowering, driver configuration,
tracks, placement, return paths, blur, math helpers, table lookup, axis
selection, dimension lowering, font evaluation and body links. The CLI
also checks the step and diagnostic replies. The integration build uses
the original generated bindings.

* The normal run matched 861 results from 73 entries. The two controls
  `--skip` and `--discard` each reported 73 missing entries and exited
  42. The latter still performs the challenged K calls.
* A separate scratch run replaced box support and native target selection
  with stock Rust and returned stock answers after the actual K calls in
  all three Tier 2 wrappers. It exited 42, naming box support, seven
  native emitters and the three Tier 2 functions. This reproduces both
  types of bypass independently of the controls.
* The check establishes observable use for the tested entry and inputs.
  It cannot establish that every branch in a partially ported caller
  runs K. The ledger names the Rust work retained in those callers.

## Later finding 3 and earlier finding 4 — surviving faults

[The regression runner](oracle/regressions.py) changes one file at a
time in a temporary copy. It requires a failing exported test name,
so a compiler failure cannot pass as detection of these faults.

| Fault | Input and covering check |
|---|---|
| E, grid negative zero | Frozen `-0px`, `-0%`, `-0rem`, `-0fr`, minmax and fit-content cases exercise signed zero. The million-case track generator includes negative zero. Removing the exception fails grid replay. |
| D and I, 4,096 tracks | Overfull inputs get a 4,097-track loan in refusal probes so capacity cannot hide the semantic limit. Both off-by-one mutations fail. The adapter still lends the real limit. |
| P12 / M12, missing NaN branch | The [viewport vectors](oracle/dimensions.rs) require 500 for a NaN width and height 500. Removing the branch fails dimension replay. |
| P15 / M15, border width | [Rust border probes](oracle/boxes.rs) cover 15,624, 15,625, 20,000, 33,554,430, 33,554,432 and 33,554,436 px. The first four succeed. The last two refuse. The smaller bound fails box replay. |
| P13 / M13, clamp | The later audit corrected the earlier interpretation. The next binary32 value above 33,554,432 is 33,554,436. Raising the cutoff by one gives identical bits. The regression runner raises it by four and requires failure. |
| F and M11 | The integer rounding limit and the grant scan change are equivalent. See the [register](mutation-survivors.tsv) for the representable products and the object-key reset. |

The earlier gate ran kmutate on all 26 local files, including the
partial implementations. The [private checks](oracle/refusals.lsrk)
cover invalid spans, missing capacity, bad poll states, invalid tags,
private mask and data selections and malformed references. The
[results](mutation-results.tsv) give every seed. Each remaining
equivalence has a reason in the register. Grouped fault checks use the
committed vectors and bounded Wasm execution. The separate generated
comparisons exercise the unmutated native ABI.

The first full sweep refused 987 of 1,004 faults and failed the gate
on a surviving OR-to-AND mutation at product.lsrk line 43. Commit
2e4fd0717 exercises time, delivery, activities, nonterminal surface,
and each of start, update and end activity independently. The focused
rerun refused all 40 product faults. The subsequent clean gate refused
988 of 1,004 mutations, including all 40 in product.lsrk. The remaining
16 are documented equivalences. No mutation timed out.

## Later finding 4 and earlier finding 3 — Python 3.9

The original replay raised TypeError on the strict zip keyword. The
[replay helper](oracle/replay.py) now checks all lengths before zipping.
A mismatch raises ValueError on Python 3.9 as well. The clean exported
checkout used Python 3.9.6. A separate fresh target built the native
and Wasm libraries with RUST_TREE unset. The check gets paths from its
environment and compiler artifacts from Cargo's JSON output.
A compiler rollout occurred during the earlier mutation run. The
gate now compares the runtime compiler identity with the environment
pin before and after the check. The final evidence is from a fresh
run on the new compiler.

## Earlier finding 5 — compiler patterns

Both reviewers found no incorrect result from these patterns. A
private node test exercises the shared variable-needle comparison with
equal, unequal and prefix inputs. Box and font cases exercise inline
floating-point operations on the current compiler. Shared code remains
unchanged. See [research](research.md) for the cost of the borrowed
buffers and the limits of the comparison.

## Full integration remains blocked

Both unmodified full builds encounter E0063 because all 20 checked-in
expression fixtures omit Links.clipboard. The check records each failure
and continues with the buildable targets and mutations. Exit 3 in strict mode means
the other checks finished and the fixture failure remains. An unexpected
test error still fails immediately. No fixture was patched. No source
row claims rung 3.

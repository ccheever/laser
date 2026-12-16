# Physics core audit response

The latest review confirmed the coverage table with gaps in sign handling
and the base check. Commits `e5deb0fb36` and `f2bfc1d7c7` address those
findings. Commit `e6c6785849` moves additional work from Rust into K.
[Coverage](coverage.csv) names the remaining Rust work in each partial row.
The [evidence](evidence.json) records compiler and reference pins.

## Finding 1 · quaternion sign

The first nonzero coordinate in w, x, y, z order determines the sign.
The prior corpus lacked a nonzero y or z with both w and x zero. With w and x zero,
y = 0.6 and z = −0.6, reading z instead of y reverses the answer. With
only z = −0.6, reading y twice omits the required reversal. The original K
gave the right answers. The old tests accepted both wrong programs.

[The Rust generator](oracle/vectors.rs) now includes nine additional
quaternions, nine poses and six axis rotations around the two half-angle
thresholds. [The regression gate](oracle/audit-regressions.tsv) requires
both Y10 and Y25 to fail independently in math and through tier pose
comparison. The [native differential](oracle/edges.rs) also checks all
28,561 combinations of 13 component values, including both signs of zero.
Public tests in [entries.rs](oracle/entries.rs) inspect result bits after
the adapter. The [fault injector](oracle/bypass.py) also checks that the
adapter exposes altered successful K returns at six operations.

Y14 has a direct collapsed-y, varying-z test and Y6 a private NaN test.
Both edits now fail the regression gate. Y20 and Y21 are listed in
[the equivalence table](mutation-survivors.tsv). A zero gravity component
returns before the comparison. At the two exact half-angle thresholds
the binary32 sine equals its argument and the cosine rounds to one.

## Finding 2 · target-specific extrema

Before the fix the actual K Wasm exports failed 12 of 24 new inputs
against the [Rust wasm32 build](oracle/target.rs). Contact bias returned
0x00000000 for 0x80000000. The lower bound of the all-negative-zero
to all-positive-zero region returned 0x80000000 for 0x00000000.
The [target vectors](oracle/target-vectors.json) store input and result
words. Their generator is the stock Rust crate compiled for Wasm.

[The join](oracle/join.py) now takes the emitted target. Clang supplies
the native triple. Wasm always uses wasm32-unknown-unknown. Both the
runtime and full inventory select IEEE zero ties for AArch64 and the
second operand for x86-64 and Wasm. Unknown targets fail the build.
[The export check](oracle/target.mjs) recomputes the Rust answers and
checks the compiled K library on eight bias and sixteen request cases.
All 24 now pass. The native differential ran on macOS ARM64. Linux
x86-64 remains untested here. This restores the math row to complete.

## Finding 3 · base and checkout

The first check reproduced `expected snapshot 007, found 006`. The four
files were byte-identical. I refreshed the marker and detached digest
lock and copied the 325 game dependency files from the integration tree.
[The base check](oracle/base.py) runs the published comparison and verifies
the detached lock. A newer snapshot with identical bytes is reported
without blocking the check. Changed bytes still fail. The detached build
requires no Rust source.

## Additional partial work · Owed

[Owed](owed.lsrk) now owns canonical reads, skips, writes, checkpoint
copies and the choice of an evolved record cursor. An empty save is a
default value. An empty direct record is truncated. Byte 255 starts a
version only in the outer save. The default direct encoding takes nine
bytes. [The adapter](oracle/adapter/owed.rs) no longer derives Data or
Clone. Its Rust responsibilities include backing storage, reflection,
the generic evolved layout cursor and private tier invalidation.
The row stays partial. [One million direct records](oracle/decoder.rs)
match stock, including 452,764 successes and 547,236 refusals.
The public probe also checks an evolved layout, nonzero reader offsets,
skip, clone independence and error positions.

The sampled sweep covers 26 implementation files. The input fingerprints
changed for math, wide, request, tier_inputs and owed. Those five use
3214567e, with the other 21 retaining their 335a4d45 results. The
[per-file receipts](oracle/audit.json) record 935 refusals and 16
equivalent mutations in 951 trials. The default check validates retained
receipts and sweeps any changed inputs.

## Earlier independent reports

The following sections record the prior two rounds and their original
compiler pins. Current figures and checks are above and in [research](research.md).

## Batch reuse and overfill · both reports, finding 1

The new stock comparison reproduced a short first batch, a bounds trap
and a successful return where Rust panics. A reused vector retained data
for row IDs missing from the next call. An out-of-range order write
could also land inside the packed starts array.

[pc_colour and pc_fill](batches.lsrk) reset the logical levels and order
on every call. They preserve Rust’s work counter. The fill cursor must
be below the row count before a write. Status 3 causes the public
[adapter](oracle/adapter/batches.rs) to panic. The adapter also rejects a
present endpoint that would collide with the absent-endpoint sentinel.

* [K boundary tests](oracle/boundaries.lsrk) reuse two rows, shrink a
  five-level chain to four duplicate rows, overfill a two-row order and
  leave a hole in a three-row order. The checks include starts and work.
* [Stock comparisons](oracle/edges.rs) check counts, order, every span,
  capacity bytes and work across 20,000 generated sequences of up to
  three calls. A reference panic ends that sequence. In 14,510 sequences
  Rust panicked and K returned the overfill code. No sequence differed.
* [Public tests](oracle/entries.rs) also exercise reuse and the panic
  through both Rust APIs. The gate discards the owner after a panic.
  It makes no claim about its state after unwinding.

## Signed zero · later report, finding 2

The reference on this AArch64 Mac already matched the three reported
bounds and the contact bias. Replaying the x86-64 expectations against
the previous K failed for both request and lane tests. The platform
difference is observable in the public bits even when comparisons agree.

[The runtime join](oracle/join.py) selects the AArch64 IEEE zero rule or
the x86-64 second operand on equal extrema. [Request envelopes](query/request.lsrk)
and [contact bias](math.lsrk) use that rule. Wide arithmetic retains
its independent comparisons. A million generated requests also exposed
a separate corner error when a zero-width axis shared the next varying
axis’s bit. Collapsed coordinates now keep the lower endpoint.

The comparison checked all six bound words for 344,306 accepted requests
and the public labels for 655,694 rejections. The three specified queries
and subnormal bias have direct tests. The [mutation driver](oracle/mutant.py)
replays the math, lane and request tests with both tie rules. Linux
execution remains for the coordinator. The x86-64 expectations here
come from the later audit.

## Accepted changes · both reports, finding 3

The [regression list](oracle/audit-regressions.tsv) is part of the
ordinary gate. Each unmodified test program must pass before an edited
program can be credited with a refusal. The edits run independently.
The same private cases run under [the module audit](oracle/audit.py).

| Edit | Distinguishing test or reason |
|---|---|
| M1 / P1 | A quaternion with w bits 0x3f800002 stays unchanged. One step higher normalizes. |
| M3b / P3b | A region spanning z from 2 to 1 returns the region error in 3D and is accepted when planar. |
| M4 | The preceding division guard bounds both operations. Zero count adds zero. The [equivalence table](mutation-survivors.tsv) records the checked variant. |
| M4b | [Relaxation](profile.lsrk) records refresh first, skips subtraction without solve and explicitly refuses a negative duration before subtraction. Both high-word and low-word underflow, borrow, equality and short storage have cases. Removing the new guard fails. |
| M5 / P5 | A two-index face returns zero before accessing a third index. The edited version traps. |
| M6 / P6 | A sweep with delta (f32::MAX, 6.0e30, 0) starts at negative half maximum, keeping the envelope finite. It passes the length tolerance. A larger transverse delta fails. |
| X6 | A private pose with infinite scale and opposite quaternion signs must fail the finite-scale check. |
| X11 | A new equal-distance, equal-collider hit with different point metadata precedes the old hit for budgets one and two. |
| X12 | Three planar vertices require the reported 52-word allocation. |

The other five regression edits remove level clearing, order clearing,
the order range check or the two sign rules. The first full sample also exposed four gaps
in request tests. New cases cover the sign of an equal maximum, an
empty five-word hull header, nearest travel at and just beyond the
threshold and different collider IDs at equal distance. The existing mutation
corpus and sampled per-module faults run separately. The gate fails
on an unexplained survivor or timeout. The number tried is a sample,
so passing it does not establish exhaustive branch coverage.

## Runtime bypasses · later finding 3 and earlier finding 4

The public probes now require direct returns from `pc_nearest`,
`pc_sweep` and `pc_retained`. They check witness distance, point,
normal, a miss and the byte count with both ID lists populated.
The [instrumented build](oracle/observed.py) logs successful returns
by test, export and operation. The [bypass check](oracle/bypass.py)
requires dedicated public tests for 20 math operations, 22 lane
operations, five settings operations and both codecs of all 33 layouts.
The public below operation now uses lane 51, which calls the K helper.
A generic read in the tier adapter cannot substitute for the fixed-row
test. Each observed entry or operation must cause a failing replay when
its K call is skipped. Allocation tests use the plain bindings.

I separately replaced `up` with Rust select and `det_min` with Rust
comparison and normalization in disposable overlays. All public tests
still passed. The required calls lost exactly `pc_lanes.44` and
`pc_math.10`, respectively. Those omissions fail the new gate.

## Base snapshot · later finding 4 and earlier finding 2

[The snapshot check](oracle/base.py) runs before staging. It invokes the
published checker when available, validates the latest marker and checks
the complete vendored file list and digests. The detached K-only build
uses the committed digests. Editing the detached text file failed that
check. All four K files match snapshot 006, including the new fields
dependency. The earlier text table failed 41 scalar mappings. The
[new comparison](oracle/unicode.rs) passed all 2,224,128 upper and lower
mappings against Rust 1.100.1. Text and number remain full-manifest
dependencies. The runtime uses base ordering.

## Limits and ownership

The four files using large packed buffers remain partial. Batch rows,
convex hulls, query keys and profile storage can exceed the portable
u32 slice length on a 64-bit host. Packed lengths can reach this limit
before the element count does. Rust supplies the backing vectors.
The profile directory uses linear storage and costs quadratic time
for reverse insertion of distinct phase names. The host reads clocks
and formats the output. The other ten partial rows still name their
typed Rust dependencies, including the Owed derive and live solver
operations. No multi-gigabyte allocation was used to test the width limit.

## Prior verification on 335a4d45

The ordinary check and detached K-only build passed at 335a4d45.
The two archived runs agreed on all 286 faulted runtime paths. The
sampled audit rejected 934 edits, with the other 17 accounted for
in the equivalence table. All 13 new and 107 prior targeted faults
were rejected. The extended check retained exit 101 for three
[default failures](oracle/extended.json) and three [kept-scene
failures](oracle/drawn.json). The unmodified reference and adapter
agreed on every test outcome and failure assertion. The latest
[timings and counts](research.md) include the slower adapter runs.

## Current verification on 3214567e

The ordinary gate passed with the version 2 test report checks. The
[extended comparison](research.md#extended-comparison-on-3214567e)
retained exit 101. The three default and three kept-scene failures had
identical assertions on stock Rust and the K adapter. The two archives
agreed on all 1,200 post-step hashes and 290 individual bypass results.
All six successful-result corruptions were detected. The K-only archive
built both targets without a Rust tree. Each of the 14 outstanding source
blockers still reproduced on this compiler.

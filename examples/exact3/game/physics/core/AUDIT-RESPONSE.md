# Physics core audit response

The latest independent review confirmed eight source files. The other
fourteen still have Rust dependencies listed in [coverage.csv](coverage.csv).
The four findings below apply to the review of revision 690ac52e4d.
Earlier reviews and results follow as history.

## 1. Linux contact bias

In an optimized x86-64 Linux build the original literal expression
produced word 0 while the K call produced 2147483648. The old edge
executable exited 101. [The Rust probe](oracle/edges.rs) now passes the
tuple through `std::hint::black_box` and checks the two swept states on
three inputs. Both sides give 0x80000000 on the reported unswept case.
[The zero check](oracle/zero.py) also compares the target's optimized Rust
min and max with K on all four ordered pairs of signed zeros.

I ran the x86-64 Linux edge executables under Rosetta for Linux in an
offline arm64 Ubuntu VM. [The receipt](oracle/linux-edges.json) includes
the target, build flags, digests and observed output. The corrected
binary exited 0 on the bias checks, 20,000 batch sequences, one million
requests and 28,561 quaternion inputs. Only the edge suite ran under
Linux. The full checks ran on arm64 macOS. Commit `effb554318` fixes
the oracle. The solver already agreed with runtime Rust.

## 2. The sign of a vanishing chord

The A6 substitution survived the previous math replay. The new
[Rust inputs](oracle/vectors.rs) include dt 1, distance 0, speed −1,
spin 0 and two cores (0, −1). Rust returns 0x80000000. Zero speed and
a mixed-sign core pair give positive zero. Replacing the initial
−0 by +0 now fails math replay at row 137. The [audit regression](oracle/audit-regressions.tsv)
and the public [math test](oracle/entries.rs) check the sign.
A2 at math.lsrk line 97 is already in [the equivalence table](mutation-survivors.tsv).
At the two possible boundary values, sine rounds to the half-angle and
cosine to one. Ten other sampled substitutions failed in the review.

## 3. Mutation cache identity

Commit `b15591f081` binds [each receipt](oracle/audit.json) to the compiler
pin, implementation, module list, scripts, vendor contents and exact
reachable replay programs with their K tests and vector rows. All 21
old-pin records were replaced. Five other records lacked the new input
identity. The next unchanged run retained all 26. Changing the pin alone
in the fingerprint test invalidated every receipt. After the profile
work below, only profile needed another sweep. Its first pass exposed
three additional gaps. The added tests distinguish zero work, ordering
by the first unequal name byte and overflow of a pair's elapsed time.
The last pass refused 39 of 40 changes to profile. Swapping equal pair
indices is equivalent.

The [driver](oracle/audit.py) caps each sweep at 40 faults and two jobs.
The fast stage executes the selected K program against committed vectors.
A survivor also runs the native test. A separate [targeted check](oracle/targeted.py)
requires the original to pass and records a failing row or trap for each
changed program. There are 107 targeted changes and 20 audit regressions.

## 4. Calls whose result the adapter discards

Commit `2b248e413b` extends both controls to the [runtime inventory](oracle/runtime.txt).
Each skip must reach the selected binding and fail its test.
[Successful-return controls](oracle/flip.py) change typed values after
the status check. For shared dispatchers they change only the payload.
The matching public test must fail. For other calls the [probe](oracle/controls.py)
requires a failure with a passing reference or a repeatable change in
arguments of later K calls. The latter case compares two reference and
two altered executions, tracing up to 64 subsequent calls on that thread.
It excludes the altered return and the marker itself. Timeouts give no
credit. A changed later argument demonstrates consumption, without
establishing that the final public answer changes.

[The seeded low adapter](oracle/low_control.py) calls operation 45 and
returns a Rust minimum. Both variants pass normally and fail on a skip.
Only the forwarding variant fails with the K payload changed. The check
requires the gate to reject the substitute. The paired tier fixtures
exercise private support, angular span, query work, checkpoint costs
and reopening after an accepted step. The check appends them temporarily
to scratch copies of both builds and restores the files afterwards.
[Observed results](oracle/observed.json) identify the test and evidence
for every entry. Both clean runs refused all 290 skips. Of 290
changed successful returns, 265 failed a test and 25 changed later K
inputs. All 113 numbered operations failed their public test.

## Further partial work

Commit `e9976314de` repairs observable profile state after a caught
panic. With pair (1, 0), elapsed time 7 and count 5, both sides panicked
but only Rust had recorded time 7, work 5 and one call. K now records
the pair before indexing patches and the solved count before indexing
support. It also checks stage work and two-word times before assigning
each field. [The differential](oracle/profile_limits.rs) checks seven
cases on each of four independently selected combinations of debug
assertions and overflow checks. The workspace enables overflow checks
in both profiles. The explicit wrapping build passes `--cfg pc_wrapping`
alongside `-Coverflow-checks=no`.

K now sizes the batch input that the adapter actually fills. Fixed
decoders borrow only their maximum encoded prefix. Owed and impact
readers bound the borrowed window even when unrelated trailing data
would exceed the slice ABI. Large individual records, typed cursors,
private tier state and persistent native storage remain partial.

## Verification of this review

The ordinary clean archive passed. The extended archive returned 101
with identical stock and adapted assertions for the same six failures.
The [current results](research.md#latest-extended-comparison) separate
them from passed checks. Both runs used e9976314de and compiler
3214567e. The K-only check passed without Rust. All four base inputs,
including number and text from the stale list, matched snapshot 007 by
content. The ledger has 87 unique rows across this port. No partial or
unreplayed file was promoted on the strength of a control alone.

## Previous review of signed zero, quaternions and base

That review confirmed the coverage table with gaps in sign handling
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

## Verification before the latest audit on 3214567e

The ordinary gate passed with the version 2 test report checks. The
[extended comparison](research.md#extended-comparison-on-3214567e)
retained exit 101. The three default and three kept-scene failures had
identical assertions on stock Rust and the K adapter. The two archives
agreed on all 1,200 post-step hashes and 290 individual bypass results.
All six successful-result corruptions were detected. The K-only archive
built both targets without a Rust tree. Each of the 14 outstanding source
blockers still reproduced on this compiler.

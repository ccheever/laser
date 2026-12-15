# Grid track study

The first join reused the grid snapshot of layout/unit. The stock grid
fixtures produced 3,529 distinct arguments to unit. Compact byte batches
kept Pilot and both native builds on the same vectors. Replacing the
saturation with a narrowing cast failed replay. This only tests the
conversion. Rust still owns the solver that supplies its inputs.

Fraction arithmetic uses signed two-limb weights. The cast to binary32
rounds directly using the guard bit, discarded bits and significand parity.
A first equality mutant survived when the test carry was unchanged. The
trace also lacked expected calls because Cargo reused a test binary across
scratch overlays. Separate target directories and a nonintegral equality
case fixed both gaps. The three arms agreed on 3,927 vectors, including
signed weight subtraction and sums over 64 bits.

The original local length evaluator has been removed. The grid vendor
snapshot now contains the layout API's core_power, percentage, calculation
and resolve files. The track bridge checks the calculation index first,
so an out-of-range table loan remains distinct from NanInput. It records
whether a missing basis makes the track cyclic and delegates numerical
resolution to la_resolve_length. Rust exposes private table words and
the comparison flag in the scratch overlay. Shared records with nested
fields and calls that edit records still need the ordered join.

## Timing plan

Measure fractional expansion with 64 mixed weights and frozen bases,
including carry across a row. Compare Rust and the K native call per
track on the same generated input. Keep all elapsed nanoseconds, check
every output before timing, alternate order and repeat Rust for noise.
Use median paired relative change as a descriptive baseline. Report
process peak RSS and live carry size. This includes the generated ABI
and excludes allocation of a full solver. No adoption threshold is tested.

## Planning and spread

K packs one generation stamp, an i64 value and one dirty index in each
plan cell. The dirty prefix is a LIFO stack independent of which cells
the indices name. This reserves all insertion storage before any update.
The spread scans, prepares and distributes one row per call, even when
the only observable work is a visit to a growth limit. The enclosing
axis owns the ordinary step budget. K returns the debug visit count.
Replay compares the cursor, phase, target class, remaining space, dirty
count and debug visits after each step, then the order and values of the
drain. A separate trace checks generation rollover and every old stamp.
The private test rejects missing capacity, checks growth past 4,096 tracks,
retries a refused scan and then drops its unfinished draft.

The plain native library and GdTrackSession use the same functions. In
the generated session interface the axis plan and individual spans have
distinct lifetimes. One session requests a track, advances and hands a
five-word proposal to the other. The Rust adapter maps variant payloads,
copies the calculation table into temporary words, applies the returned
debug charge and holds the two session handles. K owns all growable plan
and spread storage, generation logic and sizing decisions. The native
rollback test lends 32 bytes for two plan cells. A request for three
must roll back its partial growth, keep a queued value and permit retry
with two. A separate capacity fault checks refusal before a spread entry
is published. The tests do not simulate host-wide memory exhaustion. Thread
transfer, release-profile solver integration and whole-grid replacement
remain outside this experiment.

## Results and limitations

The release benchmark checked 8,256 results first. The eleven paired
samples in [benchmark.json](oracle/benchmark.json) each cover 524,288
calls on macOS arm64. The medians were 2.86 ms in Rust and 8.32 ms
through K. The median paired increase was 139.65%, with the third
and ninth ordered changes at 109.96% and 192.19%. Repeated Rust
measured +0.26% by the same rule, from −16.62% to +15.28%.
Both carry fields are four bytes and neither loop allocates per track.
Median process high water was 2,032 KiB for each mode. BSD time measures
the whole child process including the driver and loaded code. The shared
machine showed substantial timing noise. K pays for a generated binding
call per track and two-limb conversions.
The measurement does not isolate either cost. It gives no support for
shipping the experimental replacement.

Native schema imports still cannot pass edited tracks and nested style
values between modules. The single join uses grid shared.lsrk once.
The unmodified arena build for Wasm fails in Clang with
`error: unknown type name 'LaserArena'`. The lane's BLOCKERS.md retains
the minimal case. For [the Wasm replay](oracle/wasm.py), scalar arrays
hold up to 4,097 tracks, plan cells and span entries, with a separate
three-slot style fixture per constructor. A K helper generated from
record fields stores and loads each row. This exercises the same sizing
logic, with a two MiB stack and no Wasm imports. It cannot establish
native allocation behavior or compile the owner for the browser.
The compiler also emitted an unresolved `__multi3`. The unmodified
layout/unit Wasm runtime implements that operation in K. Its C shim
copies the two return words.

The Rust harness links the pinned crate and includes the original private
module for arithmetic answers. In a separate scratch workspace it logs
distinct inputs from all 65 grid tests. It uses forwarding instrumentation
around the original constructors, stages and step bodies to capture their
private answers. Implicit pattern entries receive distinct index markers
in a separate call to the original constructor. Three supplemental tests
add boundary, seeded, rollover and trace cases. The temporary transport
accessors never resolve lengths. The integration run replaces the traced
module in full, checks every grid and block test file byte for byte and
compiles into a separate target directory.

The normal block run on this host leaves 21 tests ignored. Two of them
are also run separately on both stock and integrated builds. The grid
cancellation case passes in both. The incremental block/flex fixture
fails in both at layout/block/tests/end_to_end_reuse_and_receipts.rs
line 146, with this output.

```
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

[The two printed trees](oracle/uncached-seed-1.txt) match byte for byte
between runs. That fixture builds block and flex parents, without grid
tracks. The additional comparison records the failure separately from
rung 3. The other 19 cases, including arm64 release measurements, were not run.

The new harvest produced 7,546 vectors. The 124 spread traces contain
1,275 step checkpoints. The rest cover 3,571 unit conversions, 2,312
index selections, 503 stage decisions and edits, 264 contribution values,
262 specification and counting pairs, 211 shares, 181 weight additions,
117 carry expansions and one plan lifecycle. The ten native ABI probes
include accepted and refused denominator and pattern-length cases.
Lean left 154 sites checked in the ordinary library and 180 in the
session library. These counts include dependencies and overlap.

## Audit and integration details

The native replay ran 222 generated tests and 15 private tests.
Wasm ran 235 tests, excluding the native allocation budget and HTML
plan cases. The generated owner replayed 124 transactions with
independent plan and span handles. A separate 4,097-row scan checks
the final visit, cancellation, stale access and reuse of an owner slot.
The lead's probe passed 124 traces and 239 replay tests including three
additional grid assertions. The production grid archive built with
2,028 approved and 843 residual sites. The merged lead script includes
the math and stage sources in the separate sizing provider.

[The audit response](AUDIT-RESPONSE.md) documents the original seven
failures and a further explicit count that would narrow on the native
boundary. The supplemental checks compare the public grid result and
the private plan, stage, selection and spread results in Rust and K.
The skipped-call check requires failure on 27 generated entry points
and each of the two direct insertions. Fresh integration reuses none
of those faulty bindings.

In the wide spread calculation, an unsigned low limb by itself cannot
distinguish a small sum from one just beyond 2^64. The signed comparison
tests the high limb and the normalized product retains the carry from
the low multiplication. A negative weight with a negative total needs
the same normalization. Comparing only the final equal split misses
an incorrect pair of equal adjusted weights, so a private test checks
the weight before the division too. Group identifiers have a similar
risk. The native span keeps a full identifier and receives each track's
full identifier on loan. The public grid record layout stays fixed.

The platform linker initially rejected the macOS SDK line
`arm64e.x1-macos, arm64e.x1-maccatalyst` with
`System.tbd:4:20: error: unknown architecture`. Selecting Apple ld for
laser test preserved both native compile modes and Pilot. The first
comparison to the old vector file also failed. The expanded Rust harness
added 48 track, nine addition and six share rows. All 7,480 existing
rows were present with their original answers. The driver now compares
the fresh harvest byte for byte with the expanded file.

The main authoring costs were converting between i128 and binary32,
passing arenas separately from the records that describe them, and
reconstructing Rust enums from the fixed-width ABI. For example, writing
a dirty index needs a local for the position before the indexed field
store. An arena local in a replay loop produced LSR1005 until the
per-vector operation became a helper. Existing K types suffice for
native integration. No new language change is proposed here.

## Mutation sweep

With seed 1 and a 40-fault cap per file, kmutate tried 288 changes in
the seven production files and owner.lsrk. Its native driver runs the
committed vectors selected for each module plus private checks. For
math it also checks the generated ABI, since successful inputs alone
cannot detect a weakened precondition. For owner it builds the native
session and replays the spread rows. The separate hand-seeded suite
uses laser test on all three arms. The two largest fixtures also run
with their respective injected limits, avoiding repeated 32,767-cell
allocations when testing unrelated operations.

Originally a mutation that deleted the push inside a length-controlled
loop failed to terminate. The plan now uses a counted range. Removing
the push causes an observable size mismatch. Other early survivors led
to tests for a truncated calculation, an unused length payload, a
negative pattern offset, a partial reservation, empty ranges and
a scan beyond the default grid limit. The final sweep refused 278 changes. The ten
survivors preserve observable behavior under the documented call
protocol. [The ledger](mutation-survivors.tsv) accounts for each,
including both comparisons on the same overflow guard.
[Raw outcomes](oracle/kmutate.tsv) omit elapsed time. This sample
does not cover every possible edit.

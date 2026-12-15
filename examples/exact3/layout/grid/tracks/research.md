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

The length resolver is a local subset of layout/api style/resolve and
calculation. The grid snapshot lacks these functions. The authored
percentage file is copied unchanged from layout/api/lengths. A fixed
64-node stack evaluates prefix calculations, including binary32 terms
within comparisons. The frozen grid exchange schema and nested layout
styles still need a single join. Rust transport exposes private table
words and the comparison flag in the scratch copy. The first 87 replay
tests reached the native and interpreted arms with 35 mutations rejected.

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
The private test rejects missing capacity, checks the 4,096-track bound,
retries a refused scan and then drops its unfinished draft.

The plain native library and GdTrackSession use the same functions. In
the generated session interface the axis plan and individual spans have
distinct lifetimes. One session requests a track, advances and hands a
five-word proposal to the other. The Rust adapter maps variant payloads,
copies the calculation table into temporary words, applies the returned
debug charge and holds the two session handles. K owns all growable plan
and spread storage, generation logic and sizing decisions. An exhausted
native allocation was not injected. The replay uses an explicit capacity
to force the same refusal before publication. No thread transfer, release
profile solver integration or whole-grid replacement is claimed.

## Results and limitations

The release benchmark checked 8,256 results first. The eleven paired
samples in [benchmark.json](oracle/benchmark.json) each cover 524,288
calls. Median elapsed time was 4.58 ms in Rust and 15.18 ms through K.
The median paired increase was 206.49%, with the third and ninth ordered
changes at 157.20% and 235.97%. Repeated Rust measured +4.03% by the
same rule, with an interval of −0.98% to +19.04%. Both carry fields are
four bytes and neither loop allocates per track. Median process high
water was 2,244 KiB for each mode on Linux. That figure includes the
driver and loaded code, and says little about peak solver memory.
K pays for a generated binding call per track and two-limb conversions.
The measurement does not isolate either cost. It gives no support for
shipping the experimental replacement.

Native schema imports still cannot pass edited tracks and nested style
values between modules. The single join uses grid shared.lsrk once.
The unmodified arena build for Wasm fails in Clang with
`error: unknown type name 'LaserArena'`. The lane's BLOCKERS.md retains
the minimal case. For [the Wasm replay](oracle/wasm.py), scalar arrays
hold up to 4,096 tracks, plan cells and span entries, with a separate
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

The normal block run leaves four hourly checks ignored. Two of them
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
rung 3. The ignored million-line and release-link-map cases were not run.

The final harvest produced 7,480 vectors. The 124 spread traces contain
1,275 step checkpoints. The rest cover 3,571 unit conversions, 2,312
index selections, 503 stage decisions and edits, 264 contribution values,
214 specification and counting pairs, 204 shares, 172 weight additions,
115 carry expansions and one plan lifecycle. The three native ABI misuse
checks distinguish a zero denominator in unit arithmetic from a trapped
wide division. Every one of the 63 seeded mutations failed a runtime
test. Lean left 111 sites checked in the ordinary library and 135 in the
session library. These totals include dependencies and overlap. They
are separate from the direct value comparisons.

The main authoring costs were converting between i128 and binary32,
passing arenas separately from the records that describe them, and
reconstructing Rust enums from the fixed-width ABI. For example, writing
a dirty index needs a local for the position before the indexed field
store. An arena local in a replay loop produced LSR1005 until the
per-vector operation became a helper. Existing K types suffice for
native integration. No new language change is proposed here.

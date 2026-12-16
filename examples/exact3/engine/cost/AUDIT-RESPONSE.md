# Response to the engine-cost audit

The review covered revision 513a16a27. The original response below
records the Update 5 run. [Evidence](evidence.json) and
[research](research.md) give the current Update 7 counts and pins.
The audit confirmed counter.rs and resident.rs at rung 2. The remaining
two source files stay partial. No row was promoted on the basis of the
review alone.

## G1 and mutation A

The Rust observer now samples repeat counts 10,199, 10,200 and 10,201
against 10,000, in both orders. The first two pass. The third must
return the full calibration error. Dividing the difference by the larger
count instead of the smaller count fails test_ec_calibration_73.
The implementation already used the correct denominator.

## G2 and mutation I

The observer measures "a" with width one at sizes immediately below,
at and above 8,388,608 and 16,777,216. Size 8,388,609 gives 4,194,304.5
lines before rounding. Halving the cutoff drops the final half-line
and fails test_ec_font_79. The Rust height bits are 1442840579.

## G3 and signed zero

Two original answers disagreed with the arm64 release observer.
Before changing the K, test_ec_font_83 and test_ec_font_88 failed on
all three arms, with 166/168 passing overall. K now resolves a zero tie
explicitly. The arm64 release uses negative zero if either operand is
negative. The x86-64 release convention observed by the reviewer uses
the offered width. The adapter passes that preference into the same K
program. Both choices run in test_ec_styled_runs, including MinContent,
empty text, negative sizes, opposite zeros and nonzero controls.

The committed stream records the arm64 observations. The native checker
requires the x86-64 width sign for the affected ties on that target.
A generated comparison calls the pinned Rust implementation directly
on each host. Only NaNs compare by class. All other metric bits,
including signed zeros, must agree. A different compiler convention
will fail the comparison. The local machine is macOS arm64. No Linux
execution is claimed.

The adapter now sends the size and UTF-8 bytes of every run. K chooses
the first size, validates run boundaries, counts scalars or bytes across
runs and applies the width offer. The adapter no longer chooses the
font size or builds the measuring string.

## G4 and portability

The deterministic counter harness selects the process-record shim in
its private copy on every host. Neither Cargo test tree uses this
switch. The original record checks and time bracket remain intact.
Without macOS counters the native observer still runs all ordinary
vectors and the Rows plan. It skips just the measured drives by name.
The K replay still exercises the complete committed trace stream.
The release suites and the dependent run with their original cfg flags.
The isolated bypass checks exercise the unsupported-counter panic and
report the four unavailable measured drives separately on that host.

Neither check.sh nor the mutation runner reads lane configuration.
Caller paths survive nested copies. The main check compares each
vendored base file against the newest published snapshot. Five files
were refreshed and all seven match 006. The API, Scene and Contract
copies were also synchronized. The K build precedes all Rust workspace
staging. No build step writes K from a Rust source.

## Mutation B

A one-unit change to both repeats exposes the lost low bit. With an
empty charge of zero and a gap of 184467440737095552 the two pairs are

| Smaller repeat | Larger repeat | Rust |
|---:|---:|---|
| 9223372036854776832 | 9407839477591872384 | Refuse |
| 9223372036854776833 | 9407839477591872385 | Accept |

The first lower value is halfway between two representable doubles.
The next integer rounds up. Dropping the sticky bit rounds both down
and fails test_ec_calibration_76. The K conversion already retained it.

## Additional checks

All ten reviewer mutations are explicit trials in oracle/mutate.py.
All 105 targeted trials failed on an executed assertion. The automatic
pass tested all 11 implementation modules. Ten contributed 40 changes
each and the type declarations had no sites. Of the 400 changes,
386 were refused and 14 were equivalent. None timed out.
The short-output test for ec_real also distinguishes losing the negative
result from base_display at a nonzero offset. A one-byte destination
fails for 10 and a two-byte destination succeeds. The separate kmutate
run compares every survivor with [its explanation](mutation-survivors.tsv).

The isolated challenge example instruments a copy of the generated
bindings immediately after the native call returns. For each entry it
first forces an early return or a Rust substitute and requires the
expected call witness to be absent. It then requires that witness on
the normal entry. The original Rust and adapter suites do not include
these hooks. The generated tests compare against the real Rust crate
and standard Rust operations for private byte formats. The phase cursor
uses an independent recognizer for the private instruction format.

The local run detected 21 adapter bypasses and compared a million
iterations in each of nine groups. Portable tests passed 169/169 in
the three-arm test and 169/169 on Wasm. With the lane variable unset,
the deterministic host still reproduced 11 records and a separate
kmutate output directory received the report. A K build with the Rust
tree variables unset also passed. An isolated simulation of the
off-host observation filter rejected a missing plan and a wrong zero
sign and accepted a changed NaN payload.

Empty median and short-summary inputs run in child processes. The
original release profile aborts on panic. Each child must fail for
the expected reason. The stock index panic differs from the adapter's
contract violation or assertion. Bodies are checked up through 100,000
rows, in all three edit modes, with exact storage and one byte less.

## Remaining ownership and integration

The Scene dependency still lacks complete incremental Snapshot storage
and side tables. As of Update 7, Rust lends raw facts, compares opaque
Tables and materializes Sample. K projects the keys and both writes and
decodes the report. Rust constructs Value from typed records. Contract CLI's driver is untouched.
The specialized 1,581-byte Rows plan does not implement a general
compiler. The pinned virtualized Rows test still searches for a line
without its colon. No assertion, threshold or fixture was changed.
See [coverage](coverage.csv) and [research](research.md) for the limits.

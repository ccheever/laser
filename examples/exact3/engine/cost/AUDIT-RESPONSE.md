# Response to the engine-cost audit

## Review of 8f35ca13dd at integrated revision aa4e82d684

The reviewer confirmed counter.rs and resident.rs at rung 2. The five
findings below concern the checks and a counter policy defect. The
[coverage table](coverage.csv) keeps lib.rs and rows.rs partial and the
five Rust test files untouched. All current measurements use compiler
3214567e and its matching Lean checker.

### F1 — invalid reuse of automatic mutation results

The old lookup accepted a changed compiler and vendor. The key now
covers the compiler pin, source, modules, every vendor file, both vector
streams, faults.py, replay.py, sweeps.py, km.sh and wasm.js. It also
covers the rendered tests and transitive definitions selected for the
trial. A separate hash guards the TSV. Recording requires the inputs
to still match the pre-sweep snapshot. oracle/cache_test.py changes the
pin, local source, dependencies, scripts, vectors and rendered test in
isolation. Each change must invalidate the record.

I refreshed fixture, laws, resident, styled and text from 91ed8193.
Changed vendor, vector and runner inputs required refreshing the other
six records too. The fast stage tests the changed declaration. Survivors
face all affected tests, plus a Pilot fuel guard for text. Each pass
used at most two jobs and 40 seeds per module. The first statistics pass
missed the private sift result and a scratch check. A one-short scratch
test with otherwise valid rows and a direct sift assertion now kill
both. The final automatic results are 387 refusals, 13 [reviewed
equivalences](mutation-survivors.tsv) and zero timeouts in 400 trials.
The declarations-only module has zero sites.

All 129 separately targeted changes failed named Wasm tests. Build
errors and timeouts cannot count as witnesses. The full check reuses
these trials and the automatic sweeps only after validating the inputs.

### F2 — slab address after a 32 KiB allocation

The stock resident now allocates from an aligned system slab in
oracle/host.rs. Four requests record normalized addresses and next
cursors, starting at 0x750000. After the one-byte request, size 16,385
with alignment 4,096 must land at 0x754000. The same trace includes
16,384 and 32,768. Mutation G doubles the alignment cutoff and lands
at 0x758000. Targeted trial 121 fails test_ec_address. The unchanged
allocator matches Rust.

### F3 — final waiting class

The stock empty pool reports zero for 2^46, 2^46 + 1 and 2^47.
The generated tests require K to replace an all-ones sentinel with that
zero. test_ec_waiting_limit also checks a nonempty last class and
refusal at 2^47 + 1 with the sentinel intact. Trial 122 lowers the
class cutoff to 43 as in mutation J. The new checks reject it. Both
G and J also failed isolated three-arm runs.

### F4 — overflow independent of debug assertions

I first ran the stock and adapter counter bodies with readings (2,4)
and (1,5), overflow checks on and debug assertions off. Stock panicked
and the adapter returned 18,446,744,073,709,551,615 instructions. K
now detects underflow before the adapter invokes a subtraction subject
to the enclosing crate's compiler policy. Checked builds panic with
the stock text. Only wrapping builds retry the K finish with saved
state and the same readings. No measured operation is repeated.

oracle/profiles.py builds all four flag combinations. Each compares
instruction reversal, system reversal, both, equality and an increase.
All 20 comparisons passed, including the panic payload, one closure
call and two process reads. A second optimized target probe checks the
four signed-zero pairs for min and max.

### F5 — checkout through a symbolic link

check.sh and oracle/km.sh use physical paths. The latter passes
`pwd -P` to kmutate. I ran uncached trials through a linked checkout
and ran the whole check from a new archive of the committed crate and
shared base via a symlink with the lane variables unset. A separate K
build passed with both Rust tree variables unset. All seven vendored
base files match snapshot 007.

### Additional review observations

The partial lib.rs row now passes bounded loans for plain and styled
text, medians, cost folding and final comparisons. K counts bytes and
scalars in u64 and selects the upper median across eight radix passes.
The tests exercise a split at a four-byte scalar, an empty first run,
1,048,577 median values, a synthetic 2^32 count and sticky-bit rounding.
No actual 4 GiB text or 2^32-element allocation was made. Packed report,
revision and drive buffers remain bounded by u32. Scene comparisons
still need the full Snapshot and Tables. Rows still specializes the
pinned plan because the general Contract CLI driver is missing.

The check now compares completed named Cargo results in both ordinary
and ignored selections and requires the dependent to pass. A regression
test rejects changed names, partial output, build errors and a failed
dependent. Raw Cargo errors and the independent rung 3 outcome remain
in [evidence](evidence.json).

### Stages the reviewer could not finish

The clean macOS arm64 run exited zero. All 185 tests passed on native
O3, ASan/UBSan, Pilot and Wasm. The reference and adapter each matched
111 native observations. Each passed 13 ordinary tests, failed the
same four and ignored eight. When selected separately, all eight
ignored tests failed on both sides. Each of the four Cargo runs exited
101. The dependent passed 35 with 17 ignored. No fixture changed.

The unmodified challenge runner detected all 21 bypasses, ran 15
groups of a million comparisons and matched 8,192 press batches.
The two malformed-input pairs failed in child processes as expected.
For empty median and short summary, Rust reports bounds failures and
the adapter reports a contract violation or assertion. Linux was not
rerun. The [evidence](evidence.json) identifies the host and actual
commands, including the reused sweep and targeted counts.

## Earlier review of 513a16a27

The following sections preserve the historical Update 5 observations.
See [research](research.md) for the current counts.

### G1 and mutation A

The Rust observer now samples repeat counts 10,199, 10,200 and 10,201
against 10,000, in both orders. The first two pass. The third must
return the full calibration error. Dividing the difference by the larger
count instead of the smaller count fails test_ec_calibration_73.
The implementation already used the correct denominator.

### G2 and mutation I

The observer measures "a" with width one at sizes immediately below,
at and above 8,388,608 and 16,777,216. Size 8,388,609 gives 4,194,304.5
lines before rounding. Halving the cutoff drops the final half-line
and fails test_ec_font_79. The Rust height bits are 1442840579.

### G3 and signed zero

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

### G4 and portability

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

### Mutation B

A one-unit change to both repeats exposes the lost low bit. With an
empty charge of zero and a gap of 184467440737095552 the two pairs are

| Smaller repeat | Larger repeat | Rust |
|---:|---:|---|
| 9223372036854776832 | 9407839477591872384 | Refuse |
| 9223372036854776833 | 9407839477591872385 | Accept |

The first lower value is halfway between two representable doubles.
The next integer rounds up. Dropping the sticky bit rounds both down
and fails test_ec_calibration_76. The K conversion already retained it.

### Additional checks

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

### Remaining ownership and integration

The Scene dependency still lacks complete incremental Snapshot storage
and side tables. As of Update 7, Rust lends raw facts, compares opaque
Tables and materializes Sample. K projects the keys and both writes and
decodes the report. Rust constructs Value from typed records. Contract CLI's driver is untouched.
The specialized 1,581-byte Rows plan does not implement a general
compiler. The pinned virtualized Rows test still searches for a line
without its colon. No assertion, threshold or fixture was changed.
See [coverage](coverage.csv) and [research](research.md) for the limits.

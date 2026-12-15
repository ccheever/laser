# Viewport experiment

## Scope and evidence

[Observed] The [coverage ledger](coverage.csv) contains one partial
1,452-line source and four replayed Rust test files (534 lines). The six
viewport files contain 610 lines of K. The tests, adapters, support
selections and unchanged dependencies are outside that count. The
machine, compiler, Rust toolchain, hashes, commands and measured counts
are in [evidence.json](evidence.json).

The first slice extracts the original private sample function at its
signature and links the original exact-core and exact-engine-api. The
output is a three-word caller loan and a status. Invalid dimensions win
over a bad font. A tiny positive font can round to zero layout units
while retaining nonzero body points. All [189 samples](oracle/sample.tsv)
agreed bit for bit or gave the same refusal and untouched destination.
The input set includes signed zeros, nonfinite operands, adjacent floats
around half a unit, upper limits and seeded words.

[Observed] The [capture harness](oracle/harvest.rs) delegates operations
to the unmodified crate in a disposable tree. It includes the four
original test modules and records [91 calls](oracle/capture.tsv) from 11
cases. There are 14 boots, 42 full environment changes, 14 plain
resizes, four inset updates and 17 owner reports. A test with only
posted events after boot still contributes its boot input. The integrated
layout suite checks the resulting frames, snapshots and posted events.

[Observed] The standalone [replay](oracle/replay.lsrk) compares each
verdict and all 55 committed words. It uses recorded before and after
epochs as session observations. It models the oversized text fixture's
solver refusal and precise-point tracking by case name and infers box
presence from successful full reports. It supplies valid mount and
session observations for owner calls. These rows alone cannot detect
an erroneous solver epoch, input drain or publication. The runtime
bridge exercises the real session in the assigned cases. Separate
probes cover capacity, stale revisions, failure paths, callback order,
credit and state before publication.

## Ownership and dependencies

[Observed] K prepares the complete replacement in caller storage.
The finish mask guards publication, route refresh, clock retirement
and change notification. Fixed arrays stage numeric rows. The K sample
entry certifies no allocation. Scroll credit handles direct and math
padding separately. The overflow projection emits clip before extent
and preserves the missing-layout error. Text requests preserve
explicit zero leading, fallback alignment and field whitespace, and
map soft hyphens without changing byte lengths.

The original providers are in vendor/api (engine/api), vendor/core
(engine/core), vendor/schema (kernel/schema) and vendor/base/006
(base/snapshot/006/text.lsrk). A viewport subset of the API records
and byte copy is in support/api.lsrk and support/copy.lsrk. The schema
selection under support is checked against its vendored input by
oracle/link.py. The engine state group supplies the point conversion
and clock bound. The core geometry conversion handles nonnegative
binary32 points by scaling in binary64, checking range and testing
the fractional remainder against one half. This supplies the behavior
of the original inset round, including the no_std libm path, without
calling platform math. Local ce_viewport_gap handles wide signed values.

[Observed] The adapter still owns typed storage, allocations for
windows, callbacks, run vectors and scene rows, native traversal and
the mapping of typed failures. It reconstructs the private core font
object. Layout, route and publication work and the host platform stay
in their original owners. Tier 2 callbacks use a single opaque slot.
This leaves the source partial. The production join has no Rust
dependency. The 126-input combined graph at 49a000de2 passed laser
check with zero diagnostics after including the new conversion.

## Authoring and negative checks

[Observed] Clearance is i64, including a consumed-scroll sentinel.
The first bridge failed with `error[E0308]: mismatched types`, expected
i32, found i64. Conversion through binary64 alone misses the direct
cast at 9007199791611905. Rust returns 0x5a000001 and the intermediate
rounding gives 0x5a000000. Above 2^53 the final implementation drops
11 low bits and keeps bit 11 set when any discarded bit was set. The
intermediate then fits binary64 and stays on the correct side of the
binary32 halfway point. The [gap generator](oracle/sample.rs) compares
1,170,000 values spanning 39 exponents. A targeted mutation restores
the double rounding.

[Observed] The [text generator](oracle/strings.rs) uses a deterministic
seed, all literal values, arbitrary bytes, truncation and insertion,
soft hyphens and multibyte text. It runs one million inputs each through
keyboard policy, dismissal, refusal key selection and displayed text.
The reference uses the original Rust match arms and the public Rust
schema and refusal methods. Invalid byte strings are rejected at the
str boundary. Rust normally supplies already valid text.

The 118 tests passed on native optimized code, ASan/UBSan with forced
checks, Pilot and freestanding Wasm. The initial Wasm test build gave
`wasm32 Lean certify gate failed (1252/1520 sites Lean-certified)`
in the owner and length loops. Extracting the dynamic slice calls
into helpers kept the entire length sweep and passed the gate.
Overlapping local runs initially shared the replay source and yielded
`AssertionError [ERR_ASSERTION]: laser_test_ce_viewport_keyboard` from
a deliberately changed announcement. Negative probes now use a separate
path. One kmutate copy encountered a disappearing sed temporary. The
campaign was repeated from isolated inputs.

The [seeded campaigns](oracle/mutations.tsv) sampled 40 mutations in
each of six files. Checks refused 34 sample, 39 resize, 40 owner, 40
scroll, 39 host and 40 measurement mutations. No timeouts occurred.
[Eight survivors](mutation-survivors.tsv) have unchanged behavior.
Earlier runs exposed missing checks for an explicit left alignment in
a right-to-left paragraph, signed zero, owner bounds and short drafts.
The final campaign covers a sample of possible faults. A clean sample
cannot establish that every defect will be found.

## Baseline

[Observed] The named workload is 189,000 sample conversions per batch.
The [nine paired batches](oracle/baseline.txt) alternate call order,
include generated K binding overhead, and validate equal checksums.
Median Rust elapsed time was 3.59 ms and K was 4.46 ms. The median
paired slowdown was 24.2%. Combined peak RSS on Linux was 9,216 KiB.
The timed loop reuses its inputs and stack outputs. RSS includes
both implementations and the harness. Other machine work was active,
and K ranged from 3.81 to 11.17 ms. This baseline does not isolate
memory costs, measure integrated rendering or justify replacing Rust.

## Runtime integration

[Observed] The explicit development layout suite passed 79 tests,
including all 11 assigned cases. The separate dependent
exact-engine-worker passed 41. The full crate failed at compile time
with the same diagnostic as the original contract target.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The check preserves both exits and runs the library and every other
integration binary separately. The explicit layout run overlaps with
the crate inventory. Counts from different runs are reported separately.
A deliberate early return of Ok(None) from the Rust sample bridge caused
the root_lengths fixture to fail at engine construction with
`use a representable viewport and body font`. The bridge is restored
after this negative probe. This proves that skipping the sample route is
observable. It gives no such guarantee for unexecuted platform hooks.

[Observed] The two extra `cargo check` invocations in
[configs.sh](oracle/configs.sh) passed for the patched engine library
with the native, typography, Tier 2 and AppKit flags together, and
separately with exact_core_no_std. These are Linux type checks.
The AppKit host and a freestanding no_std executable were not run.
The unused split_geometry_at warning is expected because the bridge
builds the projected geometry from the candidate fold. The remaining
native warning is in terminal_companion.rs.

[Observed] The final separate engine run passed 89 library tests with
four ignored and 159 integration tests with two ignored. The 248 passes
include the original multi-run style forwarding test and the Lean
program ledger. The missing clipboard field blocks the full command
before that comparison can run under the default crate selector. No
fixture, expectation, timeout or ignore marker was changed.

[Observed] Lean approved 597 of 760 production sites on each target.
The remaining 163 keep their runtime checks. All 11 targeted K faults
in the main check were rejected. Of the million generated inputs per
text entry, 258,441 were malformed UTF-8. Both stock and adapted fixture
builds returned 101. The restored adapter matched the installer output.

# Viewport experiment

## Scope and evidence

[Observed] The [coverage ledger](coverage.csv) contains one complete
1,452-line source and four replayed Rust test files (534 lines). The seven
viewport files contain 780 lines of K. The tests, adapters, support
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

[Observed] The [169 additional rows](oracle/observations.tsv) record
32 callback traces from two successive polls of all presence and result
pairs, 121 policy and dismissal inputs, ten whitespace inputs and six
hyphen values. Harvest invokes the original retirement wrapper and the
K-backed closure on separate queues and asserts the exact call order
and ready bit. The replay uses the same rows on all four execution paths.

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
oracle/link.py. The engine state group supplies the point conversion,
clock bound and base_m_integral. The standalone join checks the latter
against [snapshot 006](vendor/base/006/libm/integral.lsrk) before taking
just that primitive. The twelve math files and license are unchanged.
All 26 vendored files match their providers.

[Observed] The unboxed inset path scales binary32 points in binary64
and uses the shared nearest-away mode after excluding negatives and
nonfinite inputs. A million point inputs matched libm 0.2.16. There
were zero differences in accepted units or refusals using Rust's Linux
platform round. Signed zero, subnormals, half-unit neighbors, overflow
and both classes of NaN are explicit cases. All NaNs produce a refusal,
so there is no NaN output payload to compare. For a full environment
the core owner supplies its own checked units conversion.

[Observed] The earlier callback barrier is resolved at the viewport
boundary defined by PLAN.md. The shared request and completion records
are selected from the frozen source, with private helpers in one join.
A tagged driver record and match select the platform call. A K cursor
issues the dependent operations, including span indices, first and
second retirement grants, live clock, advance, change key, resize and
cleanup. A refused layout survives cleanup. Status, count, slot, epoch,
serial and operation are checked before consuming an answer. One
exchange is exclusive to a synchronous call or retained polling pair.
Tests include missing clocks, duplicate and stale completions, oversized
counts, failed polls, short storage and exhausted serials.

The adapter holds typed boxes, span storage and closures, walks borrowed
scene and plan iterators and invokes existing session, routing, platform
and publication APIs. It constructs the private BodyFont from K's
accepted points and translates typed errors. K selects the source,
admission and output for each row. This is completion of the viewport
module under those loans. The adapter depends on other owners to run
the engine. It does not establish a standalone K engine. The 130-input
combined graph at 513a16a27 passed laser check with zero diagnostics.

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
seed, all literal values, arbitrary bytes, truncation, substitution and insertion,
soft hyphens and multibyte text. It runs one million inputs each through
keyboard policy, dismissal, refusal key selection and displayed text.
The reference uses the original Rust match arms and the public Rust
schema and refusal methods. Invalid byte strings are rejected at the
str boundary. Rust normally supplies already valid text.

[Observed] The compiler audit found a variable needle in the viewport
literal matcher and a binary32 division with a literal. The matcher
now checks length and compares each byte. The scroll calculation uses
explicit binary32 locals. Wrong-case equal-length strings and a small
nonzero remainder distinguish these paths. The current join rejects
duplicate declarations before laser check. It uses no signed i64 slice
and its largest local array is 55 words. The paint finding elsewhere in
the engine had already been corrected by the lead.

The 144 tests passed on native optimized code, ASan/UBSan with forced
checks, Pilot and freestanding Wasm. The initial Wasm test build gave
`wasm32 Lean certify gate failed (1252/1520 sites Lean-certified)`
in the owner and length loops. Extracting the dynamic slice calls
into helpers kept the entire length sweep and passed the gate.
Overlapping local runs initially shared the replay source and yielded
`AssertionError [ERR_ASSERTION]: laser_test_ce_viewport_keyboard` from
a deliberately changed announcement. Negative probes now use a separate
path. One kmutate copy encountered a disappearing sed temporary. The
campaign was repeated from isolated inputs.

The [audit response](AUDIT-RESPONSE.md) records the first-byte
mutation and the macOS link failure. The first clean replay after
adding the missing inactive-field cases reported
`wasm32 Lean certify gate failed (1767/2067 sites Lean-certified)`
for test_ce_viewport_owner_quantization. I moved those cases to a
separate test with its own buffers. This kept the original length
sweeps and passed all four paths. The current native replay uses the
platform linker and keeps ASan and UBSan enabled.

[Observed] The resize campaign exposed missing coverage of the boxed
inset path, the finish length guard and the sign of a zero keyboard
gap. For +0 and -0 in either order, a Rust 1.100.1 probe of
`gap.min(keyboard_height)` took the second operand in both default and
optimized builds on this host. K now preserves those bits. The
different expression `(direct as f32 / 64.).min(safe)` with direct
zero and safe -0 produced +0 in an optimized probe and -0 in debug.
K follows the optimized probe. Opposite-sign ties can therefore differ
by build profile. The observed refusal and nonzero cases are unchanged.

The [seeded campaigns](oracle/mutations.tsv) used seed 2 and sampled 40 mutations in
each of seven files. Checks refused 34 sample, 39 resize, 40 owner,
39 scroll, 39 host, 40 measurement and 40 effects mutations. No timeouts
occurred. The [ledger](mutation-survivors.tsv) explains nine equivalent
survivors and the independent audit’s equivalent M4 change. The first
pass accepted six additional changes. After adding cases, I reran all
40 mutations for each of resize, owner and effects. All six failed.
Earlier runs exposed missing checks for an explicit left alignment in
a right-to-left paragraph, signed zero, owner bounds and short drafts.
The final campaign covers a sample of possible faults. A clean sample
cannot establish that every defect will be found.

## Baseline

[Observed] The named workload is 189,000 sample conversions per batch.
The [nine paired batches](oracle/baseline.txt) alternate call order,
include generated K binding overhead, and validate equal checksums.
Median Rust elapsed time was 9.46 ms and K was 8.82 ms. The median
of the nine individual K/Rust ratios was 1.023. The ratio of medians
and median of ratios differ under this load. Combined peak RSS on
Linux was 10,752 KiB.
The timed loop reuses its inputs and stack outputs. RSS includes
both implementations and the harness. Other machine work was active,
and K ranged from 6.82 to 15.88 ms. This baseline does not isolate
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
A temporary binary
independently bypassed sample, resize_with_sample, resize_viewport,
resize_with_insets, viewport_sample, update_owner,
update_owner_with_keyboard and report_owner. Each early return caused
a selected original fixture to fail. Eight additional controls replaced
results in the generated bindings. These exercise the path below the
adapter. The same binary passed all 79 tests with faults disabled.
The check restores the bridge and bindings before the dependent and
full crate runs. These controls cover the
assigned routes. They cannot establish runtime coverage of host-specific
methods such as Tier 2 factory installation.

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

[Observed] Lean approved 657 of 833 production sites on each target.
Native residual checks include 109 bounds, 47 overflow, 19 precondition
and one division check. Of these, the new exchange retains eight bounds
checks on loan accesses and overflow checks for serial and run index.
The new inset helper retains a call precondition. All remain active at
runtime. All 16 targeted K faults in the main check were rejected. Of
the million generated inputs per text entry, 323,347 were malformed
UTF-8. Both stock and adapted fixture builds returned 101.

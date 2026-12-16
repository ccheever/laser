# Renderer values experiment

See the [independent audit follow-up](#independent-audit-follow-up) for
the latest run and [audit response](AUDIT-RESPONSE.md) for each finding.
The earlier sections preserve measurements at previous checkpoints.

The oracle includes the pinned view source by path and the original pixel
viewport methods. It checks public still views against the linked crate,
and takes the nested receipt input from refusal_wire.rs. The private
harness catches pixel fit and perspective errors at the call boundary.
The full integration retains the actual panic and receipt paths. Its
first build failed with E0639 constructing a non-exhaustive Camera.
The adapter now fills a caller-provided camera value. This preserves
the host type without repeating projection or validation in the adapter.

## Projection performance

[Raw measurements](oracle/paired.csv) are nanoseconds on macOS arm64
with the lane's release K compiler and optimized Rust. The 21 rounds
after four warmups rotate a shipping Rust projection, the K call,
a flat slice-based Rust implementation of the plain operation and a
second shipping run. Timings include query construction and checksum
consumption. Every checksum was 718829999140493. The medians were
1.205 ms, 1.486 ms, 2.183 ms and 1.206 ms respectively for 200,000
points. The K paired median against shipping was +24.25% (bootstrap
95% interval +22.70% to +191.40%, 10,000 resamples with seed 387).
Against the flat control it was −31.93% (−35.31% to −29.65%).
The repeated shipping control changed by −0.04% (−0.07% to +0.02%).

Large outliers on the shared host make the cost estimate uncertain.
The flat implementation includes guard and conversion costs, and
does not implement paired queries. It helps separate those costs
from the public Rust type. Keep shipping Rust. No whole-frame timing,
stack high-water mark, resident-set comparison or production parity
is claimed.

The harness measured 116 bytes for Rust ViewMath and 104 bytes for
the flat view. The K invocation adds a 36-byte query and a 24-byte
output. All three projection paths reuse fixed storage with no heap
allocation in the loop. The camera builder uses a 156-byte request
and 60-byte mixed endpoint. The digit formatter uses fixed scratch.
The host owns any allocated panic strings and typed delivery values.

The lane excludes independent reviewers and remote work. No panel or
rung 4 review took place.

## Component declaration

The new list vector records the actual crate and module spelling, both
IDs, the index, class and five cardinalities. It caught no differences in
1,272 vectors, 22 tests on each arm and Wasm, with 19 explicit mutations
refused. The list is immutable. Native marshalling reserves 72 header
bytes and 96 name bytes once. K fills the caller's storage and omits
the names in delivery. The Rust trait needs constants at compile time
and a Listed witness. It binds the same literal IDs and index and
checks these against the runtime result before exposing static references.

## View and fault boundaries

A still view now publishes a shared header only on success. The specialized
projection modes select a result in K. The shared fault record uses one
as its first valid tag. The original mask ABI has zero as its first
discriminant. Both representations now run against all 125 Rust tags.
The expanded replay passed 23 tests with the same 1,272 Rust vectors.

## Catalog and sink

catalog.lsrk commits the 74 declaration rows. The build never reads Rust
to create K. Each row contains a code, an ordered signature and a sequence
of literal and argument references. Values 1 through 7 name the borrowed
or scalar argument. Bit 4 selects hexadecimal. The only floating case
uses base_display from base snapshot 007. Integers use base_digits except
for hexadecimal pose slots. The small hex writer is local. The shared
game-data copy supplies byte stores and the renderer already vendors
the game-math closure for tan, floor and pose interpolation.

The test generator uses Rust's signatures to call the private functions
by path. Its first 0.1 literal inferred f64 during conversion to Argument,
outside the function's f32 context. The corrected probe explicitly uses
f32. All 89 diagnostic vectors then passed with 1,272 other vectors on
the three arms and Wasm. The typed delivery probe checks codes and
argument order independently, including text with embedded NULs.

The receipt ABI sends up to nine inline bytes followed by a borrowed
payload when requested. This avoids copying arbitrarily large UTF-8
and format arrays, retains the callback for empty bytes and preserves
the data crate's low 32 length bits. The caller owns the sink, the
recursive Rust enum and short-circuit propagation of its generic error.

## Shared refusal rows and formatting

rc_refusal_span publishes a decimal code, first argument and count only
after validating all kinds and the u32 span. rc_layout writes list
punctuation, the six format names and delivery tags. The native probe
compares both modes with the original declaration bodies and checks
the receipt callback after every possible stop. The first Wasm test
build rejected a Lean loop cutpoint in rc_replay_diagnostic. Moving
only the decimal conversion failed again. Splitting the outer scan
from the one-row comparison kept the same cases and passed on all
four executions. No check was suppressed. The preflight rejected both
an early return and an altered successful result for each of 11 ABI
calls. These are test-only changes to generated bindings.

## Checkpoint

The first combined run built the original 38 Cargo test programs and
passed 736 tests with 10 ignored. The group check approved 609
of 802 sites on both targets. The 193 residual sites retain runtime
guards. All 26 tests ran on each native arm and Wasm, including 1,361
Rust vectors. The check rejected all 29 directed faults. The final
production join also verified on both targets, with 2,107 of 2,759
sites approved and 652 residual guards.

## Mutation follow-up

The first sample showed that the old diagnostic replay exercised the
individual vertex names but missed list delimiters. The new replay
covers the empty, middle, first, last and single-item cases, short
destinations, unknown modes, raw names and encoded tags. It also covers
the last representable argument span and one past it. The updated
refusal sample rejected 39 of 40 mutations. Changing `b>16` to `b>=16`
can only differ at 16. The immutable catalog contains no such byte.
See [the survivor](mutation-survivors.tsv).

All 40 refreshed list faults were refused after the comparison began
with a nonzero header and the redundant assignment was removed.
Two other initial misses involved a private matrix writer's short
destination and the unused half of a single projection. Direct tests
now exercise both paths and the directed controls retain those edits.

The pre-audit sample contained 254 mutations.
K rejected 253 with no timeouts. View, projection, list and catalog
each rejected 40. Faults rejected all 37 and mirroring rejected all 17.
Refusals rejected 39 with the single equivalence above. The 29 directed
mutations are additional. The default sample is bounded, so a clean
sample does not establish exhaustive mutation coverage.

## Integration before the audit

The pre-audit run used an isolated joined archive
and a fresh Cargo target. The 38 test programs passed 500 render-core
and 236 exact-game-2d tests. The suites ignored eight and two respectively.
The adapter preserved the four test files byte for byte and kept the
embedded view tests unchanged. All 22 cases in those files and the eight
view cases ran. A second, serial fallback run passed all 17 cases with
ten device opens and no skipped readbacks.

The joined probe matched 89 development and 89 delivery results and
25 sink outcomes. Each of the 11 runtime calls was observed, then
tested with an early return and a corrupted result. The probe detected
all 22 changes. The probes cover this group's calls only. The Rust
facade still supplies the types, static references, error transport
and callbacks described in the [interface](README.md).

## Audit preparation

The newest compiler update in the lane environment was Update 7.
Its JSON test report validated the single generated entry, all three
native configurations, the completion status and the real test counts.
The silent-findings table shows zero real findings in render-core.
The unchecked invariant from the vendor scan is absent from this unit.
Every f32 arithmetic literal in the group is typed. The Rust oracle
normalizes only floating NaN results before committing vectors. The
replay keeps both signed zeros distinct and the receipt retains raw bits.

### A wrong refusal

The original replay treated every zero virtual dimension with integer
scaling as a fit error. In Rust a 0 by 2 virtual view on a 1 by 1
surface fails the fit check. A 0 by 1 view fits and subsequently panics
on division by zero. The new Rust cases failed test_rc_bad_lens_0 on
all three configurations before the fix. K now checks fit first and
returns a separate status for the zero divisor. The Rust adapter raises
the original panic. With a snapping perspective camera the projection
refusal precedes both. Invalid current and prior lenses and an invalid
interpolated lens precede snapping. The oracle uses the actual panic
to identify the refusal, including which field failed. The comparison
also covers the maximum representable surface and checks receipt length
bytes at 2^32 minus one, 2^32 and 2^32 plus one.

### Mutation evidence

The view, projection, mirroring and receipt inputs or tests changed.
The new sweeps rejected 136 of 137 faults. The only survivor is the
same equivalent catalog comparison. The other three files retained 117
earlier results under the same compiler. At 4e1cf3cbf2 those results
referred to older vectors and replay code. The independent audit
disallowed them. The follow-up replaces all seven samples and validates
their inputs on every full check. The older check also rejected 30
directed faults. Their nonzero Node exits were expected.

### Projection rerun

The [archive benchmark](oracle/audit-paired.csv) gave 1.121 ms for Rust,
1.377 ms for K, 2.088 ms for the flat control and 1.121 ms for repeated
Rust. For 21 rounds of 200,000 projections, the K paired median changed
by +22.42% against Rust (95% bootstrap interval +17.45% to +22.94%) and
−33.61% against the flat control (−38.38% to −31.84%). The two Rust
measurements agreed to 0.004% by paired median. Checksums and byte
counts agreed with the first experiment. The shipping recommendation
is unchanged.

### Clean run

The executable source, ledger, Rust probe, vectors and runner at
58ef7901fc were exported with git archive. The complete check,
benchmark and K-only build left all 68,755 archived files unchanged
by path and content. A separate cache-empty build succeeded with
RUST_TREE, EXACT3_BASE and LANE_ROOT unset. The machine was macOS
arm64. The port has no hardcoded SDK or library paths. A Linux host
was unavailable for an independent run.

The run recorded at 4e1cf3cbf2 had 1,389 Rust vectors and 26 tests
on each of the three native configurations and Wasm. Both native64
and wasm32 verified 609 of 802 sites in the group and 2,119 of 2,782
in the joined renderer. The remaining sites keep their runtime checks.
The 38 test programs passed 500 render-core and 236 exact-game-2d
tests with eight and two ignored. The serial trace found a joined K
call in each of the 30 assigned cases and ten device opens. Twenty-nine
cases reached values directly. The shader band test used renderer
registration and shader preparation from other groups.

The probe compared 90 view panics and 89 renderer diagnostics per
profile plus 25 sink outcomes. It refused all 11 early returns and
all 11 altered successes. The runner checked all four original test
files and the embedded view tests against the pinned Rust source.
The shared inventory still counts the last empty line, so the lead
must reconcile its totals before aggregation. See [NOTES](NOTES.md).

## Independent audit follow-up

The audit reproduced the three native configurations on Linux and
reported no differing answer. Its environment lacked wasm-ld and one
Cargo dependency. The macOS reproduction exposed the separate baked.rs
line-count assertion before the first Rust test. The current standalone
runner verifies the physical and terminal-line conventions against all
128 pinned files, then translates the staged ledgers. An artificial
31-line baked.rs claim fails the check. Both original checkouts stay
unchanged.

The regular Rust compile omits the test projection faults. A second
rustc invocation enables test and debug assertions for the unchanged
view module. It emits three pairs and asserts that each pair differs.
The depth fault changes matrix words 8, 9, 12 and 13. Adding zero
changes word 4 from negative to positive zero. Preserving a signed
orthographic shift changes words 12 and 13 in the other direction.
The new K replay compares all 26 output words on both sides. A separate
test now checks tags 63, 64, 124 and 125. K's u64 shifts already use
the low six bits of the count, so the explicit mask was removed.

The second diagnostic batch feeds the longest template E0278 with
maximum u32 coordinates, layer and extents and a maximum usize byte
count. The template is 255 bytes. Its rendered code and message
including the borrowed-name reference use 311 of 512 bytes. The replay
checks agreement on each byte at exact capacity and refusal with one
less byte. The repeated comparison also covers signed integer extrema
and the smallest negative subnormal by magnitude. The 512 bytes hold
instructions for the borrowed arguments. The complete text can be
longer after the host inserts them.

The [latest projection run](oracle/review-paired.csv) retained the
same checksum and storage sizes. Across 21 rounds the four medians
were 1.159 ms for Rust, 1.429 ms for K, 2.131 ms for flat Rust and
1.155 ms for repeated Rust. The K paired median was 23.76% slower
than shipping Rust (95% bootstrap interval +20.01% to +24.53%).

The full run from 1d9d44f615 passed with 1,426 Rust vectors, 29 tests
per configuration, 34 directed faults rejected, and 736 original tests
passed with ten ignored. All 30 assigned cases had joined K witnesses.
The [current sample](oracle/kmutate.tsv) rejected 250 of 251 edits with
one documented equivalence and no timeouts. The [receipt](oracle/sweeps.json)
binds the sample to both the focused and full suites. The check also
rejects mismatches in the compiler pin, vendored sources and runner.
The [audit response](AUDIT-RESPONSE.md) lists the two targets' Lean
totals and the [evidence](evidence.json) records their source hashes.

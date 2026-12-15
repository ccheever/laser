# Response to the second independent game/2d audit

The second verdict was REFUTED. Shipping Rust stays in place. This
response covers the fixes for the narrow third audit. The full first
response is in the history at 45fc6467b. Its target probe is obsolete.

## 1. Optimized x86-64 tie probe

I was wrong to infer a per-target rule from one expression. The same
Rust compiler and hardware can select either operand of a mixed-zero
minimum or maximum. The audit saw 46,994 projection differences at
opt-level 2 and a panic at opt-level 3. Supplying the reported
[true, true, true, true] to the old match reproduced exit 101 here.
I kept the original cases and added the reported projection with
16,777,216, opposite zeros and positive infinity before changing K.

I removed oracle/ties.rs, both source injections, the ABI flag, and
the mode words in the vectors. Projection, report, custom and built-in
layout, and HUD now use one K rule. A mixed zero minimum is negative
and a mixed zero maximum is positive. The Rust comparison permits
either sign only when both signs compete at that extremum and the
result is zero. K still has exact sign checks for each operand order.
The tests compare glyph origins, ordinary zero results, nonzero
numbers and payloads exactly. Arithmetic NaNs compare by class.

The full check builds the pinned HudAnchor method and projection loop
at opt-levels 0, 1, 2, 3, s and z. Each executable compares two million
anchor placements and one million projections against the same K
library. The extrema section of evidence.json records the counts and
allowed sign differences per build. The tests ran on macOS arm64.
The Linux x86-64 check is for the coordinator to repeat. No local
result is presented as a Linux run.

## 2. Centered anchor, layout capacity and zero choices

I committed the new inputs first. In a copy with M3 and M10 applied,
the native, sanitized and Pilot arms each failed the same two tests
(248/250 passed). test_g2_centering_0 includes width 3, left inset
1e-8, right inset 0 and box width 3. Rust returned 0x322bcc77.
Reordering the subtraction changes the rounded value. Both axes
are tested with positive and negative insets. The production K
association was correct.

test_g2_layout_capacity passes a newline to g2_layout with 18 and 19
output words. The short window must return 2 without a write. A
newline needs no glyph output, so the mutated bound fails by returning
the wrong status without relying on an out-of-bounds trap. Both M3 and
M10 are permanent seeds. M4 and M8 referred to the deleted mode. The
replacement seeds remove the actual minimum and maximum tie branches.

The new kmutate sample changes the seed for the three modified
modules. One additional report edit changed the debug placeholder
comparison. A direct test checks the same payload as a placeholder
in both builds and as a shape. All five possible comparison positions
on the line were rechecked. Another edit dropped text validation from
layout. The tests now demand errors 281 and 282 before a later error
can obscure them. See [the report](REPORT.md) and the sweep and
recheck tables for the full accounting.

## 3. K called but the answer discarded

A post-call count alone cannot establish that the answer was used.
The negative driver extracts the actual overlaid HudAnchor::place
and the pinned Rust implementation. A third copy calls K, discards
the packed point, and returns the original Rust calculation, as in
F1. With ordinary inputs both versions agree. In the isolated probe
only, the binding then substitutes a distinct two-coordinate result
after the native call. The live wrapper must forward both words
and the seeded fallback must fail that comparison. All nine tags
and three geometries are exercised. The same driver changes a sort
key and inverts rectangle and clip validation results.

I also put F1 into the live wrapper in scratch. The driver exited 1
with “HudAnchor::place did not propagate g2_anchor for tag 0,
injected=true”. Separately, the full check compiles the overlaid
library with the pinned rustc and examines its mid-level intermediate
representation. It requires each unwrapped scalar result to be read
or returned. The good library had 162 calls to 141 distinct bindings.
The actual F1 build failed this check with “discarded K answer” in
HudAnchor::place. This is a local use check. It cannot prove every
downstream computation depends on the answer or every output byte is
used. The dynamic substitutions, original cargo cases, per-wrapper
counts and vector replays remain separate checks.

## 4. Provider refresh and coverage

The stale-base list contains no game/2d entry. Vendored text is
identical to the latest snapshot 006 and to 005. I refreshed the
two core files identified by the reviewer and two more provider files,
then 13 further copies after merging. None participates in the join.
All 196 copies matched their providers at the clean archive revision.
I applied the reviewer’s rung 2 ratings at 564e260e0 before repairs.
The current [coverage table](coverage.csv) lists the remaining Rust
owners and [blockers](BLOCKERS.md) gives their reproducers.

I restored the local rung 3 ratings after the unmodified full
check passed in a clean archive of 591c46bdf on macOS arm64.
The build with RUST_TREE unset and the full run left all 47,967
archive entries unchanged. The new [evidence](evidence.json) uses
compiler 91ed8193 and its matching Lean checker. All 251 primary
tests, 89 captured tests and 263 combined unoptimized Wasm tests
passed. The original suites passed 236 ordinary and two timing
2D tests and 62 tiles tests. Both report.rs and pixel.rs use the
K-owned projection with no Rust tie decision. The third independent
audit remains pending.

The [sample](oracle/round2-sweep.tsv) covers all 21 modules with
830 immediate refusals and ten survivors. Seven are equivalent
across the line. The first comparison on particle_report.lsrk line
28 is also equivalent. See [the explanations](mutation-survivors.tsv).
Each of the seven other candidate positions failed a named test in
the [retry](oracle/round2-recheck.tsv). The [guard table](oracle/round2-guards.tsv)
identifies the failing Wasm tests for M3, M10, missing tie handling
and validation bypass. The full gate separately required all 276
permanent edits to produce a false result.

## Retained checks from the first round

### Device and runtime selection

The check runs a real scratch Cargo device probe before the suites.
Only the provider's no-adapter result enables the exclusion list.
Other errors fail the check. I recorded which test threads open a
device and separately forced the provider in a disposable copy to
return the missing-device error. The unfiltered experiment exited
101 with 60 ordinary failures and one timing failure. These are the
61 required cases in oracle/adapter/device.tsv. The other 32 cases
retain CPU assertions. Each unavailable test or GPU portion is named
in stdout and evidence. The checker reconciles the actual cases plus
explicit skips against the pinned inventory. It excludes incomplete
cases from full replay credit in that run.

Bun discovery checks BUN, PATH and the workspace's versioned home
installation. When none is compatible, the tiles Bun registration
case is explicitly unrun. Node runs the registration assertions with
Cargo metadata and the built suite binary. In the combined missing
device and old Bun simulation, 194 ordinary 2D tests, one timing
test and 43 tiles tests passed. This exercises host selection locally.
It does not establish Linux execution.

### Partial and shared binding bypasses

The existing generated control skips each native binding in isolation.
The new driver also extracts the actual overlaid rekey_y, validate_rect
and validate_clip bodies. It compares results and panic outcomes with
the pinned Rust code and requires one post-call event with the exact
arguments per invocation. It checks 244 sort inputs and 48 HUD calls.
All 244 full removals, 136 nonnegative-only fallbacks and 24 clip
fallbacks lack their required events even though the Rust answers
agree. The rectangle path stays live in the last control. As a separate
check I inserted the nonnegative fallback into the live adapter in
scratch. The driver itself then exited 101.

The Cargo runs additionally collect counts per test, enclosing Rust
function and K entry after the native call. The gate compares those
counts against oracle/sites.tsv in addition to binding membership
and the named mixed-suite requirements. A shared symbol cannot make
up for a missing call from another wrapper.

### Example files and coverage

The scratch overlay replaces the implementations in the actual
lantern_sparks_wasm, layered_wasm and particles_wasm Cargo sources.
It preserves fixture imports, public export names and cfg paths. The
driver includes those files directly in both configurations. Each
page must hit its own K request and both packet operations. Tests
compare length and content, using a native test handle to keep the
allocation alive without narrowing a host address. The console target
is built and executed by path from Cargo's artifact record. Its exact
stdout and g2_hash_line visit are required. The old pages.rs mirror
is gone. Browser execution and the Wasm address handoff remain untested.

particles_wasm.rs stays partial. The waiting build includes
exact_particles_arrival, but tests/particle_arrival/wasm.rs owns the
stationary arrival helper in Rust and remains uncredited. The picture
bootstrap, HUD record publication and text const and handle owners
also remain partial. See [coverage](coverage.csv) and [blockers](BLOCKERS.md).

# Response to the independent game/2d audit

The prior verdict was REFUTED. This is a request for re-audit of the
experimental port. Shipping Rust remains in place. The full clean check used
Exact3 fa6a2bcc, Laser 9d7587d8 and rustc 1.100.1 on macOS arm64.
The initial failing vectors were collected under 2f0700f0.

## 1. Mixed zero signs in report, text and HUD

I committed the inputs before the fix. Both projected rectangles, the
centered AB layout, and the right anchor with a negative-zero extent
are in the Rust harness. The first three-arm replay passed 240/242.
The literal AB input with positive-zero advances and no kerning produced
two positive-zero glyph origins here. Its expected left edge therefore
differs from the audit. I kept that case and added reversed offsets and
negative-zero advance with negative-zero kerning. These produce mixed
origins in the real layout. The next replay passed 239/242 with all
three arms reporting false for test_g2_zeroproj_0, test_g2_zerotext_0
and test_g2_zeroanchor_0.

K now handles equal floats explicitly. The Rust ABI driver probes
the target using both operand orders in oracle/ties.rs. It passes
one flag to g2_projection, g2_layout and g2_anchor. It never computes
bounds for K. On this host minima prefer negative zero and maxima
prefer positive zero. The two lower coordinates of A are both negative
zero and the two upper coordinates of B are both positive zero. The
audit's x86 results select the incoming zero instead. The second mode
supports that ordering. A different convention stops the check.
NaNs from arithmetic compare by class. All other bits, including
the sign of zero, must match. I have not executed the Linux binary.

## 2. Mutations that survived replay

The corpus includes a NaN extent with a left inset of 5, both directions
of zero ties and the decimal midpoint 0x4c6ff4e0 with its neighbours
and sign variant. The expected decimal for the midpoint is 62903168.
M9 now targets the K minimum helper, M10 removes the NaN guard and
M12 reverses the even test. They are also permanent seeds in
oracle/mutations.tsv. The full seed check requires a named false Pilot
test. A tool failure or a trap earns no credit there. I also replayed
[all 12 independent mutations](oracle/independent-recheck.tsv) with
the committed vectors in Wasm. M9, M10 and M12 failed zero_ties,
zeroanchor_0 and roundtie_0 respectively.

I ran kmutate on each of the 21 implementation modules. Its 840 edits
gave 823 initial refusals, 17 survivors and no timeouts. A duplicate
test name stopped one unchanged control during development. I renamed
the test and restarted the remaining modules from a frozen copy.
[The sweep](oracle/post-sweep.tsv) retains the original outcomes,
including tool refusals that can be compile errors. I repeated the
first module (sort) after checking the compiler rollout time. All
40 edits and outcomes matched on 9d7587d8. For ambiguous
columns, oracle/retry.py tries every matching position and deduplicates
identical edits. [Equivalences](mutation-survivors.tsv) are specific
to a column where needed. The added tests cover a stale spare clip
slot, the six-word report boundary, exact fit, negative-zero line gap,
both kerning search directions, equal keys, packing bounds, UTF-8
and the exact output window. Seven rows have whole-edit equivalences.
All [13 distinct non-equivalent positions](oracle/post-recheck.tsv)
failed named Wasm tests.

## 3. Device and runtime selection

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

## 4. Partial and shared binding bypasses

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

## 5. Example files and coverage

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

## Provider and reproducibility checks

The base stale list had no game/2d rows. The local text provider
matches snapshots 005 and 006 byte for byte. The runner verifies the
latest published snapshot and checks the digest in an isolated
mutation copy. I refreshed the other vendored dependencies from the
merged checkout. All 196 vendor files match the providers. The full command, inventory, skip lists and digests
are in [evidence](evidence.json). [The report](REPORT.md) records
the clean archive, test counts, resource costs and remaining limits.
After merging the update 4 compiler sources I refreshed six unused
core files. The post-merge build with RUST_TREE unset exactly reproduced
the joined source, ABI, native archive and Wasm from the clean check.

# Product fixture construction

CASES supplies UTF-8 source, a nonempty fragment and replacement.
K sizes the output before publication. Exact-fit loans and shorter loans exercise both sides.
Rust still owns the plan compiler, editor and link emitter. Compare 5,000 cyclic replacements
per arm after warmup, with the same source order and fresh owned results. Report nanoseconds
and per-process peak RSS. This measures the replacement step only.

## Baseline

[Raw samples](bench.json) are [Rust, K] in nanoseconds per batch. A zero in
a single-arm run denotes an unmeasured column. Median paired times were
135,520,875 ns and 830,662,875 ns. Separate high-water marks were 2,572,288
and 2,424,832 bytes for the whole process. The shared host, allocator
reuse and ABI overhead limit what these results establish. Keep shipping Rust.

## Linked products

The empty library contributes no executable surface. Selection reads output
from the build script. Testing a replacement lib.rs alone cannot exercise
fixture construction. K selects each fixture, replaces the fragment, chooses
the theme and binding edits, computes seed flags and text metrics, and drives
frame requests. Rust supplies typed generic specializations, services plan
and engine operations, and keeps the retirement closure. Bare Hello retains
the Rust boot sequence with K viewport and transition checks. The linked
examples still depend on Rust engine state and generated constants.

The first integration attempt linked two different Cargo instances of
exact_plan (E0308 on BindingKind and Plan). The pinned Cargo builds
different dependency graphs for build scripts and tests with identical
package names and profile fields. The harness now resolves the fingerprint
edges for the actual build script and test binary separately. This assumes
the pinned Cargo layout. It compares every .plan and .rs artifact before
compiling the unmodified selection test with the new OUT_DIR.

## Verification

The [run](evidence.json) matched 1,000,070 native comparisons. Its 87
K tests passed on optimized native, forced-check sanitizer and Pilot
builds and on Wasm. Lean approved 115 sites and left 53
runtime checks. The sample rejected 2 kmutate faults. Separately,
[paired witnesses](mutations.json) rejected 9 targeted changes.
These counts include the linked K dependencies. They give no exhaustive
mutation guarantee.

All 209 generated files agreed byte for byte. The same 21 Rust tests passed against both output trees. The harness joined the 12 example mains into a reference executable and a second executable with K callbacks. Both completed. Example rows retain rung 1 because the runtime references and linked constants do not have full three-build differential coverage.

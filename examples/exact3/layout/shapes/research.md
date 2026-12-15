# Shape port study

[observed] The first circle slice passed one three-arm K test and six
comparisons with Rust. Replacing the radius with zero failed the test
(`"passed":0,"failed":1`). Lean approved 82/83 sites including tests.
The local `unit.lsrk` represents the subset of exact-layout-unit needed
here, using raw i32 values for LayoutUnit, coordinate pairs for LayoutPoint
and LayoutSize, four coordinates for LayoutRect and a scale of 64.

[observed] The original workspace command failed with
`failed to get ibex-bc as a dependency of package exact-js-ibex` and
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The scratch workspace in `oracle/reference.py` ran all seven original
tests with the same manifests, sources, release profile and lock entries.
The system archiver reported `ar: illegal option -- D` on a probe
(`ar rcsD failed (exit status: 1)`), so the harness links the emitted
C object directly. The first link lacked Rust's thin LTO setting and
failed with `Unknown attribute kind (105) (Producer: 'LLVM22.1.6-rust-1.97.0-stable' Reader: 'LLVM APPLE_1_2100.4.1.1_0')`.
Using the workspace thin LTO setting fixed it.

## Measurement plan

[inferred] After full correctness checks, compare a mixed batch of all
five shapes over consecutive bands. Include both queries and consume
every output with a checksum. Use optimized builds, prebuilt inputs,
one dropped warmup, rotating Rust, K and duplicate Rust control runs,
paired elapsed times and process peak resident memory. Report median
paired change and range. Keep shipping Rust regardless of this local trial.

[observed] With four projectors, the edge selector and the in-place
heap sort, five fixture tests passed. The first mask build reported
`Lean certify gate failed on shapes (33 residual site(s)): sh_mask failed certify no_trap`.
The capacity response has two disjoint fields. Packing them with OR
and a guarded increment preserved the claim (355/386 sites approved
overall, 31 retained). K requires a binding even for a unit call
(`K line 492: use an explicit return, binding or assignment`).

[observed] K now computes polygon slabs, both fill rules and the
tangent candidates. All seven fixture tests passed. All 44,441 bands
and 88,882 edge queries agreed with unmodified Rust natively and on
Wasm, including 8,192 extreme thin-band polygons. The native driver
also retried 76,206 short loans with canaries. Lean approved 506/577
sites including the seven tests. The exact ordered endpoints matter
because a proof of safe indexing alone cannot detect a wrong winding.

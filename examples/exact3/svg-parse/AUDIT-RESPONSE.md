# SVG parser audit response

The audit refuted path parity. The row stays **partial at rung 1**.
The full check runs the remaining evidence even when the known arc
comparisons fail, records `passed: false` and exits 1. The other six
source or build rows and the replayed test row retain rung 3.

## F1 · Arc conversion remains open

[Three reported inputs](oracle/arcs.txt) run against the original Rust
crate and the native K library in [arcs.rs](oracle/arcs.rs). The probe
checks command ends, row count and every coordinate bit. On Linux x86-64
the first two inputs change count in opposite directions and the third
changes two coordinate words. [The adapted sweep](oracle/adapter_check.rs)
found 289 count changes and 503 coordinate-only changes in one million
integer arcs. Both comparisons fail the check. The separate
`bash oracle/reference.sh replay-arcs` diagnostic reports 0/3 passed.
All three fail on optimized native, sanitizer and Pilot builds. The audit's separate
sample found 8,318 mismatches in eight million.

[research.md](research.md) records the Linux measurement and probe
command. The macOS arm64 result is unknown. The available base/libm
inventory declares the trig interfaces but supplies no K implementation
of sin, cos, tan or acos. Local double-double functions remain in use.
The far-arc guard also awaits comparison with shared hypot. These
differences preclude an equality claim.

## F2 through F4 · Bounds and viewport scaling

The added Rust-derived tests failed before the edits on optimized,
sanitized and Pilot builds. [geometry.lsrk](geometry.lsrk) replaces a
stored NaN when a number arrives and keeps a numeric extent when a NaN
arrives. The reported Move(NaN, 0), Line(1, 1) now yields (1, 0, 0, 1).
Equal extrema take the later operand, matching both signed-zero orders
on this host. [view_box.lsrk](view_box.lsrk) takes the second scale on
ties for meet and slice. Zero signs are checked exactly, including
underflow. NaNs are compared by category.

Vectors 35 through 48 in [vectors.rs](oracle/vectors.rs) cover both
coordinates, both zero orders, the reported 24-square viewport, slice,
none and underflow. The `first_nan`, `bounds_zero`, `meet_zero` and
`slice_zero` edits each fail a replay. The adapter matched Rust across
14,641 caller-built two-point boxes and 1,936 viewport cases.

## F5 · Mutation evidence

The four accepted changes now have isolated seeds in
[mutations.txt](oracle/mutations.txt) and matching replay vectors.
A compiler error earns no rejection.

| Seed | Input | Failed vector |
|---|---|---|
| exponent | `1 2 3 4 5 6e` | 53 |
| last_coordinate | `M0 3e38 v3e38` | 55 |
| determinant | `[1e-12, 1.3e-16, -3, 3, 1e20, 255]` and both threshold signs | 49–51 |
| nbsp | U+00A0 around 2 in scale and before none with trailing U+3000 | 56–57 |

Three edits previously caught only by the native sweeps now fail replay
too. The depth limit fails on the collinear reversing cubic in vector
54, a single-quoted URL fails at 58 and the four-piece arc fails at 59.
Vector 60 checks exactly 32 transforms. The 33-transform rejection
remains. The last six seeds retain the audit's checks for list length,
relative V, an implicit repeat after close, the initial move, the radian
conversion factor and a fifth view box number.
The audit's checked-product change had no observed behavioral
difference and earns no rejection here.

## F6 · Independent builds

[join.sh](join.sh) consumes committed K, including [generated.lsrk](generated.lsrk).
It built the native library with Rust inputs unset. [check.sh](check.sh)
and its helpers resolve files from their own locations and use the
environment for tools, source and output roots. The original source
tree remains read-only. Native K generation must match the committed
bytes and the Rust enum and role data. Both native and Wasm runs test
short storage and truncation. An archive relocated outside the checkout
passed the native stage without wasm-ld on PATH. The ordinary run linked
Wasm and ran 168 tests. The rectangle benchmark uses only native tools.

## F7 · Timing and memory

The 1.82 ratio was one rectangle measurement with adapter allocation
and conversion included. [research.md](research.md) also reports the
auditor's roughly 2.05 ratio and separate long line and arc results.
No timing threshold is used. The adapter still reserves 64 bytes per
path input byte for row and command loans before Rust result allocation.
The u32 ABI and adapter unwraps limit very large calls.

## F8 · Adapter, dependencies and accounting

[constants.rs](oracle/constants.rs) calls the K exports for the three
Rust constants, compares with Rust and emits the declarations consumed
by the adapter. Every function body still calls K at runtime. Rust
cannot call the generated pack_rgba binding in a const context.
The adapter preserves runtime behavior only. The refreshed num and
color sources match [the recorded revision](vendor/revision) byte for
byte. The color parser uses the vendored num reader. The shared decoder
and validator come from base snapshot 002 as in num.

The line counts now match `wc -l` for all eight files. The evidence
writer checks each count against the supplied tree and requires all
five SVG tests and all 153 dependent tests. It records the actual host,
both pins, separate proof and execution results, mutation labels and
arc failures. The compiler revision is dc92ac9b from the environment
rollout following the older pin printed in PORTING.md.

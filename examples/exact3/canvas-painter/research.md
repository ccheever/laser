# Canvas painter port study

## Solid ink

The first differential sends FillColor, GlobalAlpha, Composite and FillRect
through the pinned crate. The 34 channel vectors include named points,
byte boundaries and seeded inputs for all operators. Exact representation
and payloads matched on all three arms. Four seeded changes were refused.
K handles conversion and premultiplication without allocation. The Rust
harness owns the recording and draws. The first standalone link failed
with "requires panic strategy abort" until the harness matched the workspace
release profile. See evidence.json and oracle/solid.txt.

## Records and images

K preflights framing, validates operands, charges image bytes, holds scalar
source keys, and samples premultiplied RGBA. The host retains the immutable
pixel allocation. Vendor copies are from canvas, gpu/painter and base 002.
Their float record fields require the joined build. Arena lengths in a
loop needed bindings for Lean. No integration claim yet.

The nine paired batches in oracle/bench.csv each cover 65,536 inks. Median
Rust 1,935,648 ns and K 1,271,971 ns on this shared host. Each loop has
zero heap allocations by construction, with a 16-byte output array and
a scalar mode. This excludes stack spills, total RSS and recording costs.
The Rust function is extracted verbatim for private visibility. The values
include the native K call and a common checksum. No parity conclusion.

## Gradient kernels

A gradient edit appends a persistent definition and invalidates its cached
snapshot. Stable merge preserves duplicate order after normalizing signed
zero. Sampling uses game/turn for conic rotation, a binary64 product and
addition residual for f32 fused multiply-add, and a scaled circle root.
The overflow path uses sqrt of the binary64 sum of squares of promoted
f32 coordinates. ULP differences with the system hypot or sin_cos remain
possible. Private tests and coverage of exceptional inputs are pending.

## Paths and dash requests

The vendored painter provides flattening, device clipping and arc
subdivision. strokes.lsrk supplies the missing stroke_within dependency
using the same contour and point types. shapes.lsrk builds rectangles,
round dots and fixed-point clear spans. Signed shifts in Rust become
floor division for negative coordinates in K. dashes.lsrk prepares one
request for the external trait and K consumes its response, including
remaining points. Two outlines borrow the immutable cut and pay the
duplicate charge. The current evidence covers compilation only.

## Integrated callback

The engine owns a word-addressed persistent graph in a caller loan.
K allocates and compacts reachable blocks after export, including both
path roots, saved states and the current version of each object. Grows
retry the current record. The caller retains dash completions until the
record succeeds. A callback checkpoint restores the old graph and
invalidates geometry caches on refusal. paint.lsrk supplies the missing
painter blur_samples on line paths. Native integration uses the actual
supplied dash unit. The Rust adapter packages accepted commands, pinned
pixels and trait objects. The full Wasm build fails on LaserArena. The
allocation-free solid subset uses the installed Rust lld via a scratch
wasm-ld-21 symlink and runs in Node.

## Differential findings

An additional observation run compares ordered traces of every public
callback and image submission during the crate suite. The harness inserts
probes around the original Rust entries in scratch only. It records all
list bytes, image dimensions, source and pixel hashes, outcomes, command
counts and a rolling signature over paths, rule, operator, transform,
sigma, solid channels and eight samples per shader. A hash can collide,
and eight samples do not constrain every pixel. The separate integration
runs use unchanged tests without these probes. The public scene generator
also links the unmodified release crate directly.

The first comparison failed on 508 of 76,747 callbacks despite passing
the tests. The reduced oracle/f32.lsrk reported Pilot true and both
native arms false. Named f32 constants emit unsuffixed C literals. A local
f32 complement restored intermediate rounding in interpolation, leaving
four traces with a different quiet NaN sign on nonfinite texture maps.
Encoding the pinned invalid result as raw bits closed those mismatches.
Replaying all 76,747 callbacks and 6,923 image submissions then produced
identical traces. K tests additionally replay 274 selected sessions on
three arms, including clips, rollback, every opcode, aliased clear, mapped
images, strokes, shadows and all gradient kinds. The larger traces run
natively. No claim of exhaustive Pilot or Wasm replay.

# Response to the layout/shapes audit

The ledger counts 595 source lines and 175 replayed test lines.
[Evidence](evidence.json) records the host, pins, commands and results.
The independent rerating remains with the coordinator.

## 1. Wrong polygon endpoints

I added the six raw [inputs](oracle/audit.rs) before changing K.
[Their Rust answers](oracle/polygons.jsonl) failed individually on
both previous Wasm builds, including 220 instead of 221 in case one.
The full corpus now replays them on optimized native, forced sanitizer,
Pilot and both Wasm modes. On macOS arm64 the evidence check also
compares the harvested rows with the saved answers. A second native
check compares three million more [targeted triangles](oracle/pyth.rs)
with the unmodified Rust crate.

I measured unmodified Rust hypot on 3,000,042 inputs before replacing
the old norm. See [research](research.md) for the two platform runs,
exact arithmetic, input order and stream digests. Linux ran a translated
x86-64 executable with Zig libc. No glibc claim follows from it.
The reusable [sh_hypot](hypot.lsrk) returns the correctly rounded result,
including all 372,055 disagreements. [darwin.lsrk](darwin.lsrk) preserves
macOS intermediate rounding for polygon reach. [portable.lsrk](portable.lsrk)
uses the generic function. Both are K implementations. The adapter
computes no geometry.

## 2. Test status and counts

[Coverage](coverage.csv) now uses newline counts of 177, 266, 152 and
175. The test row is `replayed`. [evidence.py](oracle/evidence.py)
checks both conventions. I removed seven duplicate K tests. The seven
original Rust functions still supply 32 intercepted calls, checked
byte for byte against [fixtures](oracle/fixtures.jsonl). The seven
current standalone tests cover private choices, refusal, retry and
numeric primitives.

## 3. Clip boundary

[compare.rs](oracle/compare.rs) places the four outside or touching
insets from E53, E55 and E57 in a 640-unit container with Start, End
and Clear. Each must leave the entire interval free. B1 now fails.
B2 and S1 also run in the mutation suite.

## 4. Tangent precision

The split constant and low term targeted by C1 and D1 no longer exist.
The replacement mutations change the binary shift and round the smaller
square too soon. The suite also drops a limb, changes midpoint parity,
drops subnormal handling and alters overflow and infinity precedence.
[The helper vectors](hypot_vectors.lsrk) include opposite halfway
choices. [The stream check](oracle/hypot_check.py) verifies the two
recorded streams and 100,000 general pairs. L1 checks the last tangent
candidate.

## 5. Refusals

`test_sh_malformed_rows` in [exclusions.lsrk](exclusions.lsrk) calls
both queries on short rows, invalid kind and flow, invalid parity,
thresholds −1 and 256, and invalid coordinate or byte ranges.
F1, F2, both halves of F3 and the separate next-edge frame mutation
all fail. Direct tests also check short storage and u32 limits.

## 6. Equal crossings

`test_sh_order_and_workspace` observes the two equal midpoint indices
of a bow tie. T1 fails if the second is inserted first. The differential
also exercises repeated edges and both fills. K preserves input order.
Rust's unstable sort makes no such promise, so equality on every
possible large coincident group remains unproved.

## 7. Capacity

[Node replay](oracle/replay.mjs) starts from zero, checks both guard
words after every call, requires progress and retries with the larger
of double capacity and the requested size. This applies to every
mutant. The private test forces vertex and crossing collisions
separately, an exact span collision and the two-word reservation.
Both P1 edits, R1 and N1 fail. The evidence check compares retry counts
across native and Wasm in each mode.

## 8. Other observations and portability

- A1 and G1 exercise the private arc tie and mask stopping predicates.
  L2 shortens the fallback bisection, which now has a direct test.
  E1 fails on a margin-free ellipse with radii 1,799,999,999 and
  30,000 at distance one. The exact chord rounds outward to the full
  horizontal radius. Floating evaluation alone loses one unit.
- C2, W1 and K1 check saturation, checked determinant overflow and the
  mask row sign. Min and max now return the numeric operand with a NaN
  on either side. The private test checks both argument orders.
- [check.sh](check.sh) uses environment tools and trees with output
  beneath the configured build directories. It requires Bash and
  wasm-ld on PATH. An archive of only this crate passed `check.sh k`
  with no Rust tree configured. The full rerun used fresh caches,
  no lane variables and a different working directory.
- The compiler pin is dc92ac9b. Counts come from the verified reports,
  replay logs and repository gate. The adapter still exercises both
  queries in the shape suite. The block suite contributes three band
  calls from one dependent test and zero edge calls.

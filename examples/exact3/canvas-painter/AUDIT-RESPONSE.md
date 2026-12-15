# Canvas painter audit response

The audit found four wrong pixels in the native translation path. Commit
`aad7921d7` lowered the affected coverage rows during investigation.
Commit `b91024162` added the Rust recordings and committed their answers
before changing the implementation. In a five-case three-arm replay the
old K failed `test_cp_extra38` through `test_cp_extra41`. Only the conic
centre control passed. The recordings are in [scenes.rs](oracle/scenes.rs)
and [scenes.bin](oracle/scenes.bin). The check compares the scene stream
from the Rust reference and from the K-backed Rust interface with that
fixture, then replays the inputs directly in K.

## 1. Repeating patterns at infinity

A scale of 1e-308 or -1e-308 sends the sample at (2, 0) to infinity.
The remainder is NaN. In [image.lsrk](image.lsrk), `cp_tex_index`
now implements the finite result of Rust's min by choosing the final
texel for an unordered remainder. Cases 39 and 40 cover both signs for
Repeat. Case 41 covers RepeatX. All three require blue from the second
texel of the two-pixel image. The fixed `repeat_inf` fault removes that
branch.

## 2. Linear gradient with an overflowing squared length

[gradient.lsrk](gradient.lsrk) uses `base_hypot` on the widened
differences in the overflow branch. The audited transform places the
first sample at a double stop at 0.5000000596046448. The old square root
of a sum of squares yielded 0.5 and selected red. Case 38 requires
the blue sample. The `large_linear` fault reinstates the old expression.
`test_cp_coincident` also checks identical endpoints, tiny nonzero
distances whose squares underflow, and zero radii.

## 3. Shared math and independent references

The private turn implementation was removed. The four K files in
[vendor/base/006/libm](vendor/base/006/libm) match the shared port
byte for byte. The implementation calls the shared sincosf, hypot,
square roots, fused multiply-add and Euclidean remainder.
[The math probe](oracle/math/main.rs) links Rust libm 0.2.16 and the
same K library as the adapter. It checks the seven outputs on 200,000
inputs each. NaNs compare by class and all other results by bits.
There were no differences against libm. On this Linux x86-64 host,
std differed on 20,673 hypot, 1,335 sine and 1,304 cosine inputs.
The maximum difference was one ULP. The other four outputs matched std.

[The check](oracle/audit.py) also selects libm for the corresponding
operations in a disposable copy of the Rust painter when computing
reference answers. Stock tests run separately on the original tree.
The host math measurements do not supply the expected vectors.

## 4. Conic NaN guard and boundary mutations

At the exact centre (0.5, 0.5) the slope is 0/0. The K guard must
return positive zero. `test_cp_zero_angle` checks both the angle and
the mapped offset by bits. Case 42 checks the painted first stop.
The fixed `angle_nan` fault is the reviewer's M7 change to the guard.
The negative tests require a failing K assertion after compilation.

The two former clear-scan survivors could visit billions of empty rows.
They have been removed from the equivalence list. The raster loop now
gets both bounds from `cp_row`. `test_cp_scan_limits` checks the clamps,
including interior rows on a canvas of height u32::MAX.

## 5. Provenance, test counts and integration

[check.py](oracle/check.py) takes K_PIN and EXACT3_PIN from the environment,
validates the full commit hashes and records the compiler binary hash and
rustc version. It no longer consults a shared pin file. Cargo library paths
come from artifact messages. [integrate.py](oracle/integrate.py) compares
the test counts from the two runs by package and target, including ignored
tests. The check also measures the number of arms and validates the K
test totals against the functions in each generated source.

The adapter passes opcode numbers and raw source bytes into `cp_label`.
K looks up opcode names, quotes image sources and computes error text.
A Rust generator recreates [the committed table](tables/debug.lsrk) with
the pinned toolchain. K quoting matched Rust Debug on all 1,112,064 Unicode
scalars. The adapter lends storage, interns static reasons, materializes
GPU values and dispatches external traits. It has no serde decoder.

A separate scratch adapter skips one entry at a time. All nine controls
matched the reference and all nine early returns failed comparison.
[generated.rs](oracle/generated.rs) compared one million recordings via
canvas_list and one million prefixed calls through Context::translate.
Each had 494,732 refusals. It also compared one million image names with
repeat submissions and checked one million raw sources against Rust UTF-8
validation, including 911,042 invalid inputs. Failures include the input.

## 6. Binary32 literals

Compiler update 3 fixed defect 03. On 2f0700f0 the generated engine C
uses float literals such as `2.55000000000000000e2f` at the division
site. [The original failing expression](oracle/f32.lsrk) is now a required
three-arm regression. The circle, raster ramp, events and narrow stroke
checks remain in place.

## Clean checkout and coverage

The final implementation and harness ran from an archive of 215afb8ec on
Linux x86-64 with Rust 1.100.1 and compiler 2f0700f0. All 168 files under
the archived crate directory had identical hashes after the run.
`./check.sh build` also passed with fresh cache and output directories
and RUST_TREE, R, KPORT and LANE_ROOT unset. The ordinary check used
RUST_TREE, with KPORT and LANE_ROOT unset. macOS arm64 remains untested.

[Evidence](evidence.json) records all 16 coverage rows at native rung 3.
The nine complete sources have 2,277 newlines and the seven replayed test
files have 2,016. Each of the original and integrated suites passed 51
crate tests and 32 dependent tests, with none ignored. The trace comparison
matched 76,747 callbacks, 4,940 refusals and 6,923 image inputs. The limit
probe matched four constructors and 1,293 calls, including 1,070 successes.

Three-arm replay passed 310 sessions with 387 callbacks, 34 solid cases,
11 private tests, 52 edge checks and 33 boundary groups. The binary32
regression also passed. All 30 fixed mutations failed their intended
tests, including M7 and both pixel regressions. The separate native driver
also rejected M7 and both unconditional clear-scan clamps.

The solid Wasm module passed 34 vectors under Node. The full engine still
fails the freestanding build with `unknown type name 'LaserArena'`.
[The isolated arena example](oracle/arena.lsrk) fails on the same pin.
The check preserves the failed build's status and diagnostic.

## Additional clear regression

The independent run exposed another shape fault after the clean run.
Setting the first row unconditionally to each edge's top can miss rows
when the closing edge starts below the minimum. For a 4 by 2 rectangle
at the origin, transform [1, -0.5, 0, 1, 0, 2] and a 4 by 4 canvas,
Rust's original shapes::aliased returned spans [3,4), [1,4), [0,3),
[0,1) with 80 of 100 points remaining. I extended `test_cp_clear_fit`
with these answers, then reran the affected private suite using the
check's generator and the same engine. All 63 passed on three arms with
the same command and counts recorded in the evidence. The native driver
passed all 440 cases and rejected the changed comparison on reseeding.
No implementation or binding changed after the clean run.

## Independent mutation results

The audit campaign used kmutate seed 1, 40 changes for each of the 14
local K implementation files, with the native driver in each copy.
Tests were added during the campaign. Of 560 changes, 545 were refused
immediately, 15 survived and none timed out. I reapplied all 15 edits
to the final 440-case driver. Nine more were refused. The resulting
554 refusals include the one-past-end pixel read caught by a checked
access. The other six preserve the result. The [audit ledger](oracle/audit-faults.tsv)
maps the 15 edits to their tests or [equivalence explanations](mutation-survivors.tsv).
The equality edit on shapes.lsrk line 137 listed for the earlier campaign
differs from the unconditional assignment rejected in this one.

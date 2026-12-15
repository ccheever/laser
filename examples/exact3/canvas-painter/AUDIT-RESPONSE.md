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

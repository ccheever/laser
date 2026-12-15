# Game math port study

[observed] The first slice took the exact endpoint and half-scale branches
from examples/game/geometry.lsrk. All nine pairs passed on three arms.
12,000 differential cases passed on both targets. Lean approved 9/13
sites in the test unit. Four probe slice checks remained. The default
Apple archive tool reported `ar: illegal option -- D` and
`ar rcsD failed (exit status: 1)`. Linking the generated object works.
No language or compiler changes are required for that choice.

[inferred] Measure a varying rotation and point transform over a fixed
seeded stream after validation. Compare native release builds on the same
inputs with all components consumed. Alternate order, report raw wall
times and peak RSS in separate processes, median paired change and spread.
Keep a repeated Rust control. This isolated measurement cannot qualify
a game for replacement.

[observed] K takes the turn reduction from examples/game/turn.lsrk
(LLP 0040.001#drift-motion) and ports the other libm 0.2.16 functions
from the locally cached crate. No libm link for K. The first acos
comparison missed by one bit at bf490fd9 (1075730491 vs 1075730492).
The emitted C promoted expressions containing named f32 constants to
double. Typed locals fixed the mismatch without changing the expected
bits. The minimal reproduction and exact failure are in lane BLOCKERS.md.
103,512 scalar cases then passed on each target, comparing NaNs by class.

[observed] Geometry reuses the trial's operations with K angle reduction,
the 16-entry near-unit rule and all three pose draw choices. The full
scalar and geometry packet matched 103,512 cases per target. Native
gm_sqrt matched forced software libm on all 2^32 words. The K tests use
a separate double-precision square root rounded back to f32. The first
three-arm run hit Pilot's 5,000,000 fuel limit. Exact output follows.

```
  FAIL test_gm_two_million_mixes: pilot=Err("Trap(FuelExhausted)") arm1=`test_gm_two_million_mixes 0 1` arm2=`test_gm_two_million_mixes 0 1`
  FAIL test_gm_sqrt_million: pilot=Err("Trap(FuelExhausted)") arm1=`test_gm_sqrt_million 0 1` arm2=`test_gm_sqrt_million 0 1`
  FAIL test_gm_normalization_million: pilot=Err("Trap(FuelExhausted)") arm1=`test_gm_normalization_million 0 1` arm2=`test_gm_normalization_million 0 1`
  FAIL test_gm_seeded_division: pilot=Err("Trap(FuelExhausted)") arm1=`test_gm_seeded_division 0 1` arm2=`test_gm_seeded_division 0 1`
3-arm parity test math.lsrk: 10/14 passed (Native -O3 == ASan/UBSan == Pilot) in 6420.17 ms
```

[observed] tests/blocks.py advances the LCG by exact affine composition
to generate contiguous test entry points. Each block starts on an even
iteration. All 120 checks passed after partitioning. Division rewrites
must now fail in every block. The edge cases repeat in each block.
A derived loop bound initially produced `math.function 115 failed Lean
cutpoint check` and the same error for 116 and 117. Binding the count
first let Lean check the loop. The compiler rejected nested pose rows
with `[LSR1003] edit Slice[GMPose]: field `t` needs a fixed-width numeric type`.
The K array operations take flat f32 or u8 storage. Pose and quaternion
array operations check strides before editing. No heap storage is needed.

[observed] data.lsrk locally implements the needed exact-game-data subset
(codec.rs Writer::f32, Reader::f32 and take, fnv1a, shape and authoring
metadata for these four records). Storage stays with the caller. On
truncation K reports the offset of the first incomplete word and the
end offset without publishing a partial value. Native comparisons cover
4 schemas and 20,480 full or short windows including retries. The ABI
assertion and Rust driver both check the 40-byte pose. This does not
test the general data crate or schema evolution.

[observed] After coordination merged ede7efbc the game-data lane had
published the required UTF-8 validator, FNV-1a and raw floating codec.
vendor/game-data/SNAPSHOT identifies the unmodified files. The local
data.lsrk now owns only math-specific glue, shapes and publication.
The compiler pin is unchanged. A nonliteral eq_at needle silently
became zero bytes in generated C, so shader lookup now compares each
byte directly (lane BLOCKERS.md). Splitting indentation into a helper
resolved `wasm32 Lean certify gate failed (30/104 sites Lean-certified)`.
The generated mix and pose functions and the doc example pass with
byte-identical WGSL on the fixture run.

[observed] The first adapter run caught an interface regression. Re-exporting
GMV3 under an alias preserved its bits but changed the derived Debug text.
The scratch Rust binding now uses the original nominal type names. The
dependent checks were unchanged. Initial failure follows.

```
---- seeded_a_one_shot_carried_up_from_its_source_is_refused stdout ----
refused: cue 3 was placed at GMV3 { x: 0.0, y: 0.0, z: 0.0 }, its source at GMV3 { x: 0.0009765625, y: 0.0, z: 0.0 } in the world

thread 'seeded_a_one_shot_carried_up_from_its_source_is_refused' (1184792) panicked at audio/tests/audio.rs:656:5:
refused, but not because "cue 3 was placed at Vec3 { x: 0.0": cue 3 was placed at GMV3 { x: 0.0, y: 0.0, z: 0.0 }, its source at GMV3 { x: 0.0009765625, y: 0.0, z: 0.0 } in the world
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    seeded_a_one_shot_carried_up_from_its_source_is_refused

test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

error: test failed, to rerun pass `-p exact-game-audio --test audio`
```

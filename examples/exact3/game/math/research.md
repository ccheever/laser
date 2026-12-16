# Game math port study

[observed] The first slice took the exact endpoint and half-scale branches
from examples/game/geometry.lsrk. All nine pairs passed on three arms.
12,000 differential cases passed on both targets. Lean approved 9/13
sites in the test unit. Four probe slice checks remained. The default
Apple archive tool reported `ar: illegal option -- D` and
`ar rcsD failed (exit status: 1)`. Linking the generated object works.
No language or compiler changes are required for that choice.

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
That merge used the starting compiler pin. A nonliteral eq_at needle silently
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

## Historical results before the independent audit

[observed] The compiler moved to dc92ac9bdf9c69cb80b57c2959c232341494323a.
Its integer-only public records cannot represent the f32 fields of GMV2
or the nested pose and cannot cross the call boundary. The import probe
failed with `public record fields require a fixed-width integer`. The
single definitions file and build order remain necessary. The exact
reproducers are in the lane's BLOCKERS.md.

[observed] Rust supplies answers from the pinned crate, including the
normalization and lerp generators extracted from the tests. Rust vectors
are little-endian bytes. The K shards carry the seed and stream offset
or the actual input words. All 2,438 checks passed in the replay, including
15 shared checks. All 125 checks passed in the earlier block suite,
including those same 15. The replay covers 1,000,018 square roots,
1,001,314 normalizations, two million mix results, 54 pair cases, 88
additional words, three shader texts and the ramp result, plus 103,512
packets of 168 result words each. Optimized native, ASan/UBSan with checks
and Pilot agreed. The 83 control functions passed. Each independently
edited function failed its corresponding test. Many edits replace an
operation with a constant, a relatively coarse fault model. They test
sensitivity, not equivalence over the input space.

[observed] Native and wasm32 release each matched all 103,512 packets.
The native driver also checked four schemas, 20,480 read/write windows,
arrays, 16,384 downstream sampling cases and the joined WGSL. The
standalone native sweep checked 4,294,967,296 square roots. Arithmetic
NaNs compare by class. Signed zero compares by bits. The raw codec
retains decoded payloads and re-encodes NaNs canonically. Only the square
root sweep is exhaustive, and only on arm64 native here. No x86-64 run
or GPU execution. Matching text cannot establish shader execution parity.

[observed] Lean approved 504 of 590 sites in the library, 86 residual.
Including the differential probe it approved 604 of 743, 139 residual.
Both targets gave the same counts. Residuals include slice bounds,
stride products and checked shader integer arithmetic. Runtime checks
remain. The verifier's two Pilot counterexamples are worth keeping.

```
  FALSIFIED (confirmed bug via Pilot PBT) gm_exact_colour_channel: inputs=[Int(2), Int(16), Int(2147483647)] -> Overflow { detail: "integer overflow: -2147483391 outside Scalar(U32) [0, 4294967295]" }
  FALSIFIED (confirmed bug via Pilot PBT) gm_exact_track_past: inputs=[Int(0), Int(1), Int(2), Int(16)] -> Overflow { detail: "integer overflow: -15 outside Scalar(U32) [0, 4294967295]" }
```

The first uses a weight greater than 256. The second uses a tick before
the start. The track caller checks the ordering first. oracle/track.rs
executes both cases and checks that release Rust panics and native K
returns OverflowTrap. Preserving that refusal matters for shader arithmetic.

[observed] The native test adapter ran the unmodified unit bodies, integration
tests and doc example. Math passed 18 debug and 14 release plus the ignored
release sweep explicitly, and exact-game-audio passed 130 debug including
docs. Reference math passed 18 and 14 with one ignored in each profile.
The adapter retains the Cargo manifest and therefore warns about the unused
libm dependency. K provides the operations. A real consumer exercised
formatting, constants, errors, arrays and geometry through Rust bindings.
The proof covers one dependent's test suite. The other dependents have
no such claim here.

[observed] K owns translation of common shader definitions, literal
validation and ordered text assembly. The Rust adapter matches the pinned
ramp and sampling token trees and supplies K-generated text through
include_str. Host code provides input tokens and writes generated source.
The helper functions taking slices work at runtime. General invocation in
a Rust const expression and arbitrary eager boolean lowering remain open.
The compiler returned `[LSR0114] Error line 3:1 (53..88): invalid constant GM_SIZE. expression does not match the declared constant type`.
The shader file remains partial. Its rung applies only to the delivered
subset. No claim of a general Rust parser, macro expander or WGSL validator.

## One baseline sample

[observed] Ran `bash check.sh bench` once on Darwin arm64. The two optimized
paths construct a rotation from a varying angle and transform a varying
point through a pose. The pinned Rust path runs first. The K path calls
the generated ABI. Each uses the same seeded million inputs, compiler
barriers, a digest of every coordinate, a monotonic clock and a separate
process. Peak RSS comes from wait4 and includes the executable and driver.

```
axis_pose_transform rust 1000000 18128500 ns 9c38d638258e60eb 2015232 bytes peak RSS
axis_pose_transform k 1000000 25975083 ns 9c38d638258e60eb 2015232 bytes peak RSS
```

K took about 43% longer in this pair. Peak RSS matched. The wrapper cost,
compiler choices and shared host load are all included. One observation
cannot isolate the cause or establish a stable ratio.

## Independent audit follow-up

[observed] See [the response](AUDIT-RESPONSE.md) for the ten findings,
the failing vector output, runtime ownership changes and checked refusal
examples. The Linux audit reproduced the earlier counts after repairing
absolute paths. The current harness takes RUST_TREE and tool paths from
the environment and regenerates every oracle under CARGO_TARGET_DIR.
The K-only build takes committed definitions, including track sampling.
An isolated rebuild from the K files alone with a fresh cache confirmed
the native and Wasm builds and byte-identical joined source.

[observed] On Rust 1.100.1 with the same Laser compiler, all 6,349 replay
tests and 128 suite tests passed on the three arms. Eighteen checks
overlap. The additional one million scalar rows matched on all arms
and separately on native and Wasm. The [platform table](README.md#floating-point-portability)
records the raw returned bits for opposite zero ties and six arithmetic
NaNs. The byte-zero decimal refusal is an observable checked arithmetic
failure in Rust. Reproducing the failure requires skipping the check
only for hex. The K interface returns a status with untouched storage.

[observed] The two targets each retained 86 of 590 checks in the
library. With the extra scalar probe 605 of 747 sites were certified,
leaving 142. Both verifier examples remain out-of-domain refusals.
The earlier two overflow cases did not distinguish an isolated wrapping
subtraction. On the first exploratory run the edited module printed
`M7 {"passed": 22, "overflow": 2, "streams": 5}`. The added inputs
isolate the subtraction and product. M7 then failed the colour-channel
check. The historical mutation totals above used a different method and
are superseded. The original paired timing remains the only baseline.

[observed] The unedited control exhausted the five Rust streams and
passed 22 fixtures and four overflow refusals. The runner reported 97
rejections. Round 2 invalidated the shader edit, leaving 96 valid results. The integrated run passed the original math tests (18 debug,
14 release, one explicit exhaustive release), three additional adapter
tests in each profile and 130 audio tests including docs. The earlier
failure of the generic Debug spelling is now guarded by the audio suite
and the adapter's formatter test. The unmodified original Rust tests
remain in the pinned workspace. The receipt is copied from the output
directory only after the successful full run.

## Second audit follow-up

[observed] The original generator edit on the new compiler produced
`[LSR0102] unknown K function` for gm_shader_fns. It changed the name
of a function, so a missing declaration stopped the test before shader
generation. The replacement changes a byte inside the output prefix.
The focused run passed all 23 fixtures unedited. The edited prefix
failed test_gm_shader_generation. N1, N1-max and N3 each failed
test_gm_fixture_audit and N6 trapped in test_gm_joined_room.

[observed] The first room test attempted to pass a shortened slice.
The checker reported

```
[LSR0105] argument `dst` of `gm_joined`: expected `MutSlice[u8]`, found `Slice[u8]`
[LSR1003] aliasing conflict on `dst`: cannot acquire Shared access while Exclusive lock (from 126229..126250) is active (Law 1)
```

The caller now provides one fixed array per length. The helper borrows
each array for writing and checks sentinel bytes after the call.

The new pin supports eq_at with a slice needle. The expander retains
its size checks and uses the intrinsic for comparison. Cargo's JSON
build messages supply the exact Rust artifact paths, including the
out directories used by the pinned toolchain. No dependency directory
layout is assumed. The earlier performance measurement remains historical.

The additional angle checks exercise the low-order digits the audit's
N5 and N5b altered. To obtain the expected fraction, concatenate four,
five or six 24-bit digits of 2/π starting at the given offset. Multiply
the resulting integer by the mantissa, then pad to six digits on the
right. Divide by 2^(141 − shift) and round to the nearest integer,
rounding ties up. Retain the low two quotient bits and split the absolute
remainder into 24-bit words. For the large-angle checks, the signed
fraction times π/2 gives the expected f64 before narrowing. Input
58001d47 takes one extra digit and 58382989 takes two. The last
bit of the first residual distinguishes using six digits unconditionally.

For the column ties I called the pinned Rust Quat::from_columns with
(−Y, −X, −Z) and (−Z, −Y, −X). The two expected bit tuples are
(bf3504f4, 3f3504f4, 0, 0) and (bf3504f4, 0, 3f3504f4, 0). Changing
either strict diagonal comparison changes the selected quaternion.

## Shared Lerp for game/core on 335a4d45

The consumer needs the built-in leaves of Lerp in game/core/src/looks.rs.
The public fields and calls are in [EXPORTS.md](EXPORTS.md). The shared
file contains the same function bodies as the checked library. Its only
public records are GMV2, GMV3, GMQuat and GMPose. A small extraction
script follows the declarations they need and the check compares the
result with the committed module. A consumer vendors one file. There is
no storage lifetime, registration step or callback allocation for math.
Core owns the stored track, endpoint selection, curve and destination.

The sibling consumer compares the scalar, byte, packed colour, vector,
quaternion and pose fields of cases.rs packets on Wasm. It separately
tests the editable array imports, stride and length errors, and a
shortest-arc sign choice. These are checks of the provider contract.
The consumer does not replace the downstream crate's own integration
test. The earlier performance measurement predates this compiler.

[observed] The small bool BitOr reproducer and the f32 constant rounding
reproducer now pass 1/1 each on all three arms. The previous shader
expander still emitted short-circuit `or` when a single bar preceded a
comparison. The new operator test first reported

```
  FAIL test_gm_guard_operators: pilot=Ok(0) arm1=`test_gm_guard_operators 0 0` arm2=`test_gm_guard_operators 0 0`
3-arm parity test before.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot) in 2132.55 ms
```

Removing the comparison scan preserves eager single operators and
short-circuit double operators. The focused test then passed 1/1,
and the fixture set with this check added passed 24/24. I stopped
the first replay on this pin when the generated definitions changed
and started the full run again with fresh output and cache directories.

[observed] An arbitrary K byte-slice call in a constant expression still
fails with `[LSR0114] Error line 3:1 (53..88): invalid constant GM_SIZE.
expression does not match the declared constant type`. Only the compiled
shader invocations have Rust constant bindings. The source row stays
partial.

[observed] The fresh check exited 0 on 335a4d45. The consumer passed
three checks on each native test arm and three on Wasm, plus 103,512
Wasm packet comparisons against Rust. The [receipt](evidence.json)
records the exact file hash. Library verification on both targets
approved 496/582 sites, with 86 runtime checks. Including the packet
probe it approved 597/739 with 142 runtime checks. Removing the scan
eliminated eight sites. The two checked overflow examples remain. See
[the mutation results](AUDIT-RESPONSE.md#export-and-shader-changes-on-335a4d45)
for the three affected files.

## Adapter and input coverage on 3214567e

[observed] The third audit reproduced the prior receipt and accepted
all six rows. It also showed that a Rust-only adapter could pass. A
symbol counter alone would accept a call whose answer the adapter
discarded. The new probes perturb successful returns and edited storage
after each K call. The ordinary result must agree with Rust and each
perturbation must change the observed answer. The original math and
audio tests still link the uninstrumented library. See
[the round 3 response](AUDIT-RESPONSE.md#round-3-on-3214567e).

[observed] The original opposite-zero rule failed the focused test
on arm64 with `test_both_orders 0 0` in optimized and sanitized native
runs and `Ok(0)` in Pilot. K now selects the pinned host convention.
The x86-64 setting has been exercised here as a K configuration. A
separate x86-64 Rust run would be needed to remeasure that host.

[observed] Packing all text into one byte pool required every part
offset to fit u32 and copied the contents even to compute a length.
The adapter now lends whole UTF-8 chunks to the join helpers. The
boundary suite ran against both implementations and passed a logical
length of 65,537 times 65,536 bytes. For the typed helpers one byte of
lookahead distinguishes leading hex and decimal. K keeps the previous
bytes and a saturating count so it can strip the last two bytes of a
literal even if the suffix straddles windows. The first guard compared
the partial output from a rejected stream with the untouched one-shot
buffer and reported `test_gm_guard_windows 0 0` on both native arms.
Only a successful stream publishes bytes. The corrected guard checks
the status on refusals and every byte on success. The million-input
comparison also checks both window modes with steps from 1 to 17.

[observed] The old final-byte test added two to an offset with wrapping
arithmetic. At 0xfffffffe in a full u32 slice it failed to drop the last
suffix digit. After extracting that expression for a direct regression,
the original code produced

```
FAIL test_gm_guard_max_offset: pilot=Ok(0) arm1=`test_gm_guard_max_offset 0 0` arm2=`test_gm_guard_max_offset 0 0`
3-arm parity test g.lsrk: 20/21 passed
```

The distance test passed 21/21. The later saturation guard takes the
total to 22. I stopped two preliminary replays when adding window
support and fixing the maximum offset (`Terminated: 15` on the latter).
The recorded run started again with fresh build and compiler caches.
The original conditional overflow checks are retained because the
pinned game workspace enables overflow checks in both profiles.

[observed] The const-shader reproducer still reports LSR0114 at GM_SIZE.
The partial row covers only the pinned macro expansions and runtime
helpers. Arbitrary macro invocations require Rust const evaluation and
a way to supply newly compiled CPU definitions to the calling module.

[observed] On 3214567e the full check exited 0. Lean approved 501/591
library sites on each target and 602/748 including the packet probe.
The remaining 90 and 146 sites retain runtime checks. The new window
body retains checks for the input byte, lookahead and output index.
Native verification with --explain reproduced the same two overflow
examples in gm_exact_colour_channel and gm_exact_track_past. Both are
covered by the Rust and K refusal comparisons. Native and Wasm agreed
with Rust on the recorded packets and scalar streams. Of the one
million generated strings, 398,088 succeeded, 77,016 contained a
forbidden separator, 343,926 failed the suffix check and 180,970 hit
the checked predecessor read. The separate shader templates included
875,000 valid cases. See [the receipt](evidence.json) for the seed,
reader counts, exact commands and adapter controls.

## Moving shader assembly and cursors to K on 3214567e

[observed] After merging 31a620780c the pre-edit check regenerated the
previous receipt byte for byte. There was one partial row. The adapter
still built a Vec of WGSL, constructed offsets, iterated a closure for
joined lengths and copies, chose UTF-8 boundaries and summed output sizes.
The new gm_shader_set uses one local byte array and four ranges in one
caller buffer. The track range borrows the first two texts. gm_part
returns the consumed prefix length and cumulative output cursor. gm_stream
pairs the token state with the checked u64 written length. Rust lends
the next str fragment and selects its destination from K's result.
All five ranges matched the original macros. A short output for the
fixed set was refused before a write on native and Wasm.

[observed] The Pose adapter had also used OnceLock to build a static
table. The Rust original has a static array of Told callbacks. The
adapter now emits its foreign pointer slots from K's default tags at
build time. Each about callback asks K to select the child at runtime.
All three child calls have individual substitutions in the adapter
test. The ordinary cargo builds retain no probe or runtime cache.

[observed] The first assembly sample rejected 36/40. A window ending
inside a three-byte sequence missed skipping two bytes instead of one.
A two-byte sequence forces the cut to move by one. The all-continuation
case and the case with a single initial ASCII byte distinguish both
edits to the lower bound of the scan. The second sample rejected 37/40
and the final one 38/40, with no timeouts. All 38 were caught by the
Wasm stage. Both remaining edits were also run on all three test arms.
The largest source has 2,664 bytes and typing shortens it, so local
capacities 4,095, 4,096 and 4,097 produce the same bytes. The two
equivalences are recorded in mutation-survivors.tsv. The separate
named suite rejected 101/101. Unchanged sweep inputs produced identical
reports on replay. Changing the compiler pin invalidated both checks.
Appending a comment to a private copy of the joined fixture invalidated
the named suite alone.

[observed] The final whole check passed with rustc 1.100.1 on arm64.
The one-million-input comparison now covers the cumulative stream and
both gm_part modes. Extra float checks cover 1,000 triples and 2,000
packets, forcing the special values into derived fields as well.
Native and Wasm each verified 513/610 library sites and 614/767 with
the probe. The seven new residuals are four slice cuts, the boundary
scan and two cursor additions. The same two checked overflow examples
remain. The adapter rejected 137/137 substitutions over 109 bindings
and separately caught all three X1 edits.

[observed] No coverage status changed. The compiler still refuses the
constant expression in [the reproducer](repro/const-shader.lsrk) with
LSR0114. The partial shader row covers the full 239 assigned lines.
Rust still binds the known definitions and publishes the constant text.
A new caller cannot supply an arbitrary macro body or array of constant
expressions to a K evaluator at compile time.

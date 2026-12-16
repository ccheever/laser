Vortex validation runs before any parameter publication. The caller passes
eight flattened vec4 rows and retains the allocation. The reference checks
error text against an ordered list before emitting a status. The suite covers
all 32 positions, non-finite inputs, negative and zero parameters, disabled
effects and a deterministic LCG. No GPU path is claimed by this probe.

## Baseline protocol

Run ./check.sh bench for seven alternating pairs, elapsed nanoseconds
for a whole loop and cumulative heap allocation bytes in its Rust
allocator. Keep all samples including the first and check equal sums.
The K calls use stack or caller buffers. This excludes stack high water,
libraries and host process RSS. Compare the optimized source body with the
optimized generated ABI, including the call cost. Contention makes this
a smoke measurement only.
Workload is default vortex construction and validation with positive changing density.

## Broader trial

The 37-float transfer row follows the shader slot offsets with two unused
lanes. K converts scene sunlight using the unmodified game/math implementation,
packs 256 little-endian bytes, and returns ordered payload, removal and
draw commands. The low byte persists between calls. Opaque handles stay
with render-core. No duplicate record schema is needed. Exact game math
requires its generated shader helpers and their game-data UTF-8 provider.
The copy under vendor/math and its game-data dependency are unchanged.
Rust still supplies components!, Data, the effect schema and the registrar
calls. WGSL files are verbatim shader data. The post lane has no K directory
in this checkout. A status and a borrowed float row stand in for Parameters.
Private payload checks have less coverage than full comparisons against the
private encoder. No speed conclusion follows from the loaded host.

Replacing the shader capacity guard with false survived the first sweep.
The new test checks a short prefix, exact full length, excess length and
unchanged storage on refusal. The rerun rejects the mutant. The first Storm
compile reported E0432, unresolved import exact_game_storm. The runner
now reads the package name instead of deriving it from fixtures/storm.

## Integration

The new post directory contains a plan but no K implementation for the
custom Effect or typed renderer bridge. The shader digest, four original
integration cases and three dependent checks (including the review example)
passed. The latter were linked to a rebuilt Storm library using the staged
adapter. The reference GPU tests checked the shaders and rendered scene.
The adapter bypass trial accepted invalid radius when validation was
removed, causing the smoke assertion to fail as expected. This control
exercises one call. It cannot establish the reachability of every branch.

For 100,000 calls the seven-pair median was 38,701,875 ns for Rust and
66,617,084 ns for K. Both recorded zero allocated bytes.

## Vortex pass declarations

The final linked oracle reads the original Effect associated constants.
The K descriptor specifies the effect flags, vertex, single-pass fallback,
fragment names, eight field names, per-source read lists, target, filtering
and resolution. The Rust emitter calls that library for the original static
declarations only. It binds fixed ParameterKind and Blend variants, keeps
the WGSL bytes verbatim and uses run-time K for validation and parameters.
The rebuilt adapter passed five Sky and three Storm cases. Changing the
second pass's third input was refused. All ten K tests ran on the optimized,
sanitized and Pilot builds. The typed registry, handles and constraints
on associated constants keep the source rows partial.

## Producer update

The ABI now imports SkyState and returns the new state, drawing actions
and validation result together. The held owner and payload IDs remain
render-core handles. K packs the data before issuing a create or update
and leaves both the flags and output bytes alone on rejection. The
legacy sky_encode entry selects the first-operand tie rule. The live
adapter uses sky_pack and sky_change with the target flag.

The native comparison compiles the entire private Rust encode method
verbatim as a trait method on the reference StormSky. It compares
validation panic text, action flags and every byte of valid payloads.
It probes Rust min and max at both zero signs before the generated run.
The 37-word boundary includes two padding lanes. Each lane receives
both infinities, negative zero, a NaN, a subnormal and finite extremes.

The original samples are retained in oracle/mutations.tsv. For sky.lsrk
use oracle/sky.tsv instead. Of 40 sampled edits 35 failed immediately.
Run python3 oracle/thresholds.py to reproduce the four additional
refusals recorded in oracle/thresholds.log. At line 25 the additional
branch x == 1 returns 1.0. Falling through returns the same f32 bits.
The truth value for every other input, including NaN, is unchanged.

## Vortex publication

K validates the whole parameter block and writes eight typed EffectRow
values only on success. Rust calls Parameters::vec4 with those rows.
K emits all four failure strings. The differential varies every f32
position including both signed zeros, infinities, a NaN and a subnormal.
Invalid input must preserve the sentinel rows. The typed component
registry, Effect trait and Data implementation remain in Rust.

The single-worker publication sweep refused 38 of 40 edits. The private
writer at line 4 sees four strings, none as long as the 64-byte buffer,
so making its precondition strict has no observable effect. Allowing a
63-byte destination on line 10 adds an out-of-contract call. Both callers
always provide 64 bytes. No in-contract output changes. The original
TSV records both survivors.


## Lighting inputs

python3 oracle/extra.py ran separately against the built library. Its
250 inputs vary every consumed direction, environment, cloud and sun
component. The check compares all output bits against the linked
StormSky::from_lighting. The normal check includes this stage.

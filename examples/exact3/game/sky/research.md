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

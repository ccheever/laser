# Camera port observations

The safe rectangle slice uses the first three view pairs from check_frame,
32 seeded pairs and 42 boundary and refusal cases. All 77 agreed on three
builds. Changing right inset subtraction to addition failed on all three.
The first check reported unknown gd_utf8 in game math's shader helpers.
The unchanged game-data text provider resolved it. Game math supplies its
own deterministic elementary functions. Core supplies frozen record layouts
but its views join currently provides only pixels. Camera will need a local
bridge for lenses, poses, shots, world equality and generic collection.

The test and build join nested records in source order. The integer-only
record import trial cannot import GcRect or GMQuat. The scalar and slice ABI
lets the same K run natively and on wasm32. The rectangle needs no heap.
The integrated timing workload will use the common script once all rigs run.

Follow replayed 40 ticks from the Stage fixture and seven extreme scales
from bounds. Substituting focus smoothing for velocity smoothing failed on
call 68 in all three builds. Motion and scratch space use a fixed 200-word
state. Requests borrow it across each world read. Raw float fields are
encoded as words to avoid a target-dependent ABI. Component admission is a
core operation. Full test integration and cost per call remain open.

Orbit and Frame replayed Stage points, aim and clearance. Substituting full
reach for clearance and increasing fit padding both failed. The first Lean
run failed the cutpoint check for cam_fit and cam_outside and their callers.
Naming points.len/3 before each loop fixed it. Points are a flat borrowed
xyz sequence. The adapter will retain the storage between matching samples.

The three wrappers schedule child effects in K. The Director scan keeps
only the live and departing shots as it advances every child. K stores
interrupted Blend state in a new child slot, asking the host to move
the boxed objects. Test-only hooks can deliberately share copies.
The first complete pass matched 478 rows in native, sanitizer, Pilot
and wasm32, rejected seven faults and passed 147 camera and 261 session
tests. The first release digest timing was slower through the adapter.
Both paths used the same Rust script and validated 0x3855fe3868e4e617.
The process peak includes the launcher. See benchmark.json for raw pairs.

The separate observer links the unmodified crate, then the adapter. It
compares per-test ordered calls and shots. SEND has no runtime input. Two
clamp tests use only game-data. The first run disagreed on the sign of
three NaNs in seeded_raw_follow. Only NaN outputs are normalized, as
specified by the shared floating rule. The next run caught an extra
1,200 bytes in Rust's seeded shared-motion case. K now pulls only Motion
fields and pushes builder changes to the fault's test mutex. All 109
nonempty integration traces then agreed. The merged core views port
now supplies lens validation directly.

Both digest examples now use a standalone K driver for the fixed Stage world.
It computes the targets, aim, clearance, trauma and view geometry from tick,
runs the rigs, and hashes shot fields with the unchanged game-data SipHash.
All 13 prefixes matched Rust natively and in Node wasm32. Prefixes through
two ticks also ran in Pilot and the forced-check build. The full script
exceeds the practical interpreter budget. No code generated from a Rust
trace participates in the standalone build.

## Ownership and dependencies after integration

I checked the copies against core/types.lsrk, core/views/lens.lsrk,
the math functions and types, math/shaders/definitions.lsrk and the
math port's own vendor/game-data digest and text files. The latter two
are the standalone snapshot at cbfeab835. I kept the transitive snapshot
used by math. No shared types were edited. The original uses game math
functions for trigonometry, rounding and powers. No platform libm calls
had to be replaced.

The remaining camera-local representations are CamLens (tag, size,
near and shift), CamTick (the geometry and time inputs plus a comparison
with the prior world), CamShot and CamState. These are private working
records and wire codecs, not edits to core's frozen layouts. The frame
and shake queries use cam_collect as a growable buffer over a host loan.
It requests growth in words, stores admitted positions without converting
their bits and refuses counts beyond the u32 slice ABI. The request protocol
is synchronous. It needs no facility for retrying calls to a device.

The original world and arbitrary trait implementations are still Rust
in the integration. A trait object could itself be another K-backed rig.
The adapter forwards the exact world read, clone, child operation or
clearance call K requests. It holds the opaque callback and entity
handles, lends writable storage, maps constants to the exact Rust panic
templates and delivers typed arguments. K owns selecting the failure,
argument identity and raw numeric values. Only two Lens variants exist
at the pin. A future non-exhaustive variant would need a new encoding.
The game workspace and all its tests are disposable copies under the
target directory. The oracle tree and the shipping workspace stay intact.

## Review of failure paths

Differential rows include cut, absent target, empty view and frame,
cold and warm projections, projections with changed world identity,
clipped and mixed lenses, non-finite clearance and aim, the pitch poles,
limits in both orders, half-lives either side of 64, one-bit increments,
signed zeros, callback ordering and large ticks. Errors compare the code
and the selected output window. The fixture catches a Rust rejection and
checks its diagnostic before recording the corresponding status. The
private tests probe short slices and partial replies, cache validity,
retention, exact edge inclusion and the difference between clearing a
requested orbit segment and a longer retained arm. I also ran the two
internal frame and refusal tests with typed delivery enabled.

The diagnostic text initially omitted the value of an invalid lens and
the effective bounds of a NaN clamp. The refusal now includes the rejected
float field or both limits after applying extents. A short-buffer probe
failed with LSR1003 because the same slice was borrowed twice. I separated
the two loans. A writable tail for the printer gave LSR0105. Formatting
into 16 fixed bytes before inserting them into the final buffer worked.

## Interpretation

The 139 nonempty recordings cover 23,680,612 bytes of calls and replies
across the external tests and internal projection cases. These are
observations of the test-facing API. They include the original fixtures,
not a serialization of an entire ECS world. The Rust harness reruns those
fixtures for each subject. Only the compact ABI vectors are replayed in
Pilot. The observer separately checks complete native traces against the
stock binary and then against the checked-in manifest. Hook side effects
are also checked by the unmodified tests. A compile-only Send assertion
and two tests of game-data clamps have no camera calls. The two example
rows are conservative rung 2 claims. The tests and the dependent run on
native, while the wasm module runs independently in Node.

# Camera port observations

The initial safe rectangle slice used the first three view pairs from check_frame,
32 seeded pairs and 42 boundary and refusal cases. All 77 agreed on three
builds. Changing right inset subtraction to addition failed on all three.
The first check reported unknown gd_utf8 in game math's shader helpers.
The unchanged game-data text provider resolved it. Game math supplies its
own deterministic elementary functions. At the first checkpoint core supplied frozen
records. Its lens validator arrived at the integration merge and replaced
the temporary check.

The test and build join nested records in source order. The integer-only
record import trial cannot import GcRect or GMQuat. The scalar and slice ABI
lets the same K run natively and on wasm32. The rectangle needs no heap.

Follow replayed 40 ticks from the Stage fixture and seven extreme scales
from bounds. Substituting focus smoothing for velocity smoothing failed on
call 68 in all three builds. Motion and scratch space use a fixed 200-word
state. Requests borrow it across each world read. Raw float fields are
encoded as words to avoid a target-dependent ABI. Component admission is a
core operation.

Orbit and Frame replayed Stage points, aim and clearance. Substituting full
reach for clearance and increasing fit padding both failed. The first Lean
run failed the cutpoint check for cam_fit and cam_outside and their callers.
Naming points.len/3 before each loop fixed it. Points are a flat borrowed
xyz sequence. The adapter retains the storage between matching samples.

The three wrappers schedule child effects in K. The Director scan keeps
only the live and departing shots as it advances every child. K stores
interrupted Blend state in a new child slot, asking the host to move
the boxed objects. Test-only hooks can deliberately share copies.
The first complete pass matched 478 rows in native, sanitizer, Pilot
and wasm32, rejected seven faults and passed 147 camera and 261 session
tests. The first release digest timing was slower through the adapter.
Both paths used the same Rust script and validated 0x3855fe3868e4e617.
I replaced forkpty in the timing harness because its inherited Python
process peak obscured memory use.

The separate observer links the unmodified crate, then the adapter. It
compares per-test ordered calls and shots. Send has no runtime input. Two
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
was exercised only by compiled code. No code generated from a Rust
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
records and wire codecs. Core’s frozen layouts are unchanged. The frame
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

## Audit rerun

The updated check writes all new results under the directory it prints.
A fresh archive ran the full comparison with the lane variables removed.
I compared SHA-256 and modification times of every camera file before
and after execution. The standalone build also ran with RUST_TREE unset.
I tested Linux x86-64. The Darwin branch uses a dylib with an rpath and
a library search path for mutation substitution. I could not run macOS.

The fixed vectors now include ordered failures for invalid size, safe
origin and dimensions, invalid offset and up, tilted and perspective
bounds, pitch poles, min and max limits, frequency, FOV and near plane.
They include a valid low word paired with a nonzero high word for
director lookup and selection. A near plane of f32::MAX with a wide FOV
forces a non-finite frame fit. Replaying the same fixtures through the
adapter compares all 108 panic messages byte for byte. The two seeded
numeric comparisons found no difference in 1,262,144 inputs each,
including 147,424 rectangle and 19,921 rotation refusals. Camera reads
typed parameters and ECS values. It has no public byte or text decoder
and uses no serialization derive.

A Cartesian product of signed zeros and extreme inputs exposed a result
the random stream missed. With a width of -0.0 and zero insets, the
reference returned width bits 0 while the adapter returned 2147483648.
The game math maximum keeps its first argument on a tie. I moved the
positive zero to that position for both rectangle dimensions. The origin
still preserves signed zeros supplied by the caller. The committed replay
covers all 64 choices of zero sign across six inputs. Reversing the
width arguments again is a separate seeded fault.

The entry probe first compares an unaltered reference and replacement.
It then skips each binding and each rig step independently in scratch.
A skipped rectangle can turn a panic into success, so the probe records
both outcomes. A crashed probe never counts as detecting a skip. All
12 injections changed the transcript. A separate clang profile of the
example and test programs reached all 94 first-party functions, including
the private pose helper. The profile checks function entry only.

## Interpretation

The 139 nonempty recordings cover 23,680,612 bytes of calls and replies
across the external tests and internal projection cases. These are
observations of the test-facing API. They exclude the full ECS world. The Rust
harness reruns the original fixtures for each subject. Only the compact ABI vectors are replayed in
Pilot. The observer separately checks complete native traces against the
stock binary and then against the checked-in manifest. Hook side effects
are also checked by the unmodified tests. A compile-only Send assertion
and two tests of game-data clamps have no camera calls. The two example
rows are conservative rung 2 claims. The tests and the dependent run on
native, while the wasm module runs independently in Node.

## Mutation results

The default check rejects 15 specific changes with failing K assertions.
These cover publication and refusal, the state codec, configuration limits,
query batching, consuming projections, the standalone script, inset
subtraction, signed zero, look-ahead, sweep clearance, fit padding, trauma, source
stepping and director interruption.

I also ran kmutate on every first-party implementation file with seed 1
and up to eight faults per file. The reference build uses the same K join
with private probes, a checked development ABI and clang with contraction
off. A candidate has to agree on the probes, committed rows and prefixes,
then run the recorded native tests with its library dynamically substituted.
The sample is bounded and prioritizes conditions. It is not exhaustive.

The first sample exposed missing checks for typed fields, motion copied
by the seeded sharing hook, repeated trauma samples, empty frames, cold
child projections and switching between fixed and live sources. A later
pass found short-buffer and edge cases, the step sweep after shortening
an arm, and the maximum trauma reader. I added checks and repeated the
affected files. Extreme aspect ratio on an unbounded rig, a seeded cut in
the dead zone and changing an offset after despawn then caught three more
Follow changes. The final per-file results are in oracle/audit.tsv.
After the signed-zero repair I repeated the math sample and compared
the new mutator report with the initial one. Only the elapsed seconds
differed. Each sampled file matched the final source byte for byte.
The audit checks sampled lines and source before writing its report. The types file had no eligible sites.

Of 104 changes, 103 were refused and one survived. The survivor is
documented in mutation-survivors.tsv. In the exact game math implementation,
the absolute sine of acos(-1) is 1.5099580e-7. The next f32 toward zero
gives 3.4538109e-4. At the positive 0.9995 cutoff it is 0.03161956.
Thus the change from <= to < at 1e-6 cannot affect the spherical
interpolation branch. The audit checks the exact file, line and mutation
against this single exception. Any other survivor or timeout fails.

## Timing and memory

`./check.sh bench` built the pinned release example twice, once against
the stock crate and once against the adapter and static K library. Both
use the same Rust scene, the same tick count and the same output hashing.
A separate invocation of the native K printer establishes the digest.
The small C launcher records monotonic elapsed time around fork, exec
and wait4. It reads the child high-water mark with wait4. Every invocation,
including warmup, returned 0x3855fe3868e4e617. See benchmark.json for
the raw alternating pairs and toolchain.

| Seven measured pairs | Median elapsed | Median peak RSS |
|---|---:|---:|
| Rust | 11.186 ms | 2,490,368 bytes |
| K with Rust adapter | 43.510 ms | 2,621,440 bytes |

The median elapsed time through the adapter was 3.89 times the Rust
median. Individual pairs varied considerably, from 8.60 to 38.13 ms
for Rust and 30.82 to 150.50 ms through the adapter. Peak RSS increased by 128 KiB. These are whole-process readings
on a shared host with other checks running. Startup, the game simulation,
every transition through the ABI and the allocator are included.
The 200-word load and save per request and allocating a fresh collection
for a changed sample are plausible costs. I did not isolate them. The
samples do not measure performance of a fully K-hosted game.

## Final checks

Lean approved 1,023 of 1,610 sites on each target. The remaining 587
keep their checks. The compact replay has 142 rectangle rows, 683 rig
calls and completions, 23 tests across three builds and 825 wasm32 rows.
Thirteen prefixes and the complete printed and exported digest agree.
All 147 camera tests, including both doctests, and 261 dependent session
tests passed. The two additional typed-delivery checks are reruns.

## Second audit, compilers 9d7587d8 to 335a4d45

The audit of f871cbfb on compiler 2f0700f0 refuted the port with three
wrong results (F1 to F3), one unguarded saturation (F4) and a bypass
check that could not fail (F5). The fixes and the check that now covers
each are in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md). The work began on
compiler 9d7587d8 (update 4); updates 5 (91ed8193) and 6 (335a4d45)
landed during it, and the final evidence ran on 335a4d45 with rustc
1.100.1 on Linux x86-64. No result changed between them; Lean approvals
rose with the larger program (1,317 of 2,082 sites on each target).

Refusal text moved into K. Rust's refusal.rs is message templates and
their formatting, and the adapter used to hold both. K now renders every
byte: the template, f32 Display through the shared base 006
`base_display` (vendored unchanged with its `fields.lsrk`), f32 Debug
(Display with a fractional digit, exponential below 1e-4 and from 1e16),
decimal integers and the Debug form of a lens. K also lists the typed
delivery arguments. The adapter raises the bytes or converts the list
to core's `Refusal`; it leaks each delivered string once because
`Refusal` holds `&'static str`. The K replay renders all 114 recorded
Rust panic texts on three builds and on wasm32 with 209 boundary texts,
`oracle/text.rs` compares five templates against `format!` on 1,002,604
generated values, and the typed configuration of stock and adapter
raises 96 equal `Refusal` values over every vector.

A seeded generator of random rig trees, `oracle/fuzz.rs`, found wrong
results the fixed vectors had not. It builds trees of up to three levels
from all six rigs with random configuration (invalid ones included) and
random seeded faults, then drives each with 40 random steps, projections,
cuts, clones, blend and director operations under random views, world
edits and reduced motion. A panic is recorded and ends its scenario.

- Frame and Director adopted a projection at once. Rust keeps it in a
  cell outside the motion and adopts it when the next step runs. Under
  CutSkipsReset a cut dropped the projection but K had already replaced
  the stepped camera. Under CloneSharesMotion a shared-motion pull or a
  clone's builder push carried the projection to the other copy. K now
  parks the pending camera (Frame in `first`; Director in fields only
  leaf rigs use, see `cam_park`) and adopts it in `cam_prepare`.
- The adapter built a retained inner Blend from the state before the
  shared-motion pull. Rust clones the motion after `h.pull`. The adapter
  now takes the state K started from (`Machine::set_from`).

All three need seeded faults, so no release path changed. After the
fixes 400,000 scenarios (12,133,214 transcript lines) were identical.
The check runs 20,000 and the mutation check runs the same transcript.

### Mutation sweep

The audit sampled eight mutations; the per-file sample before it seeded
16 per file. This round seeded every condition and arithmetic fault
kmutate finds in each implementation file and 40 of its constants
(seed 1): 2,603 faults in 14 files (types.lsrk has none). The command
was the same `oracle/mutant.sh` the audit mode runs: it builds the
candidate library and replays every vector, text and private test,
the example exports, the unit tests, all 139 traces, the generated
geometry and text comparisons and the random rig trees.

The first sweep, against the check of 4ca976d55, left 261 survivors.
Triage sorted them into three kinds.

- Inputs no vector reached, now covered: exact-rounding boundaries of
  the Bounds clamp (found by searching f32 sums), the dead-zone edge on
  each axis, the outside-count tolerance on each edge, snap distances
  and half-lives of 0 and f32::MAX in the smoothing helpers, the wrap
  constant, quaternions with a dot of exactly 0 and 0.9995, squared
  lengths of exactly the smallest normal and the largest subnormal
  (found by searching with mutated libraries), absent and despawned
  targets, ticks and revisions past 2^32, a frequency that rounds to
  zero, a source without trauma, and the typed delivery of every
  refusal (`oracle/*.typed`).
- Protocol guards and K-only contracts, now pinned by private K tests:
  malformed slices, unknown rig kinds and operations, the loan sizes
  `cam_collect` asks for, the clearance-sharing requests, the E0374
  argument order and the private blend's arc flag.
- Equivalent changes: a dead store, a result that is discarded, a
  constant the host ignores (the slot of a non-child request), a test
  an earlier line has already decided, or a guard that needs a host
  loan of 8 GiB or more. Each is a line in `mutation-survivors.tsv`
  with its reason.

Every survivor was then rerun against the final check: 2,488 of the
2,603 faults are refused or time out and 115 survive (111 distinct
changes), each with its reason in `mutation-survivors.tsv`; per-fault
results are in `oracle/mutations.tsv`.

## Third round: what a refusal leaves behind (compiler 3214567e)

The second audit (astra, 912b4d553a) refuted the port on behaviour after
a refusal. Rust rigs are ordinary values: a panic part-way through a
step leaves every field written before it, and a caller that catches the
panic keeps using the rig. The port had treated a refusal as atomic (the
adapter kept the state from before the call), and K's order of writes
had been chosen only to produce the same successful results.

Both were changed (see AUDIT-RESPONSE.md). The lesson for other wrappers
of stateful Rust objects: a refusal is a result *and* a state
transition. Two tools made the order visible. The random rig-tree
generator now continues after each panic with the same rig, which turned
up four order differences the five reproducers did not (Frame replaying a
shot that carried a folded cut, a Director projection recorded before
its check, Follow's lens being built by `clamp` even without bounds, and
a child panic inside a wrapper losing the wrapper's progress). A view
with an infinite shift and callers' rigs with invalid lenses make lens
refusals common in it.

Matching the order cost state in two places where Rust keeps a local
across a child call: Orbit's taken cut and Director's next source slot
ride in Frame's outside count, which neither uses. Rust's `Framed`
validates a projection before caching it; the K child slot now does the
same.

Nested interruptions measured on an 8 MiB stack: stock about 19,900,
adapter about 12,600 after moving its buffers to the heap and stepping a
child before its slot's K call (under 1,024 before). The gap is in the
adapter's frames, not in K, which returns before the host recurses.

The sweep of the nine edited files (1,425 faults, compiler 3214567e)
and a recheck of every survivor leave 139 survivors of 2,688 faults on
record, all documented; four new survivors were observable and became
vectors or private tests.

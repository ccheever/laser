# History port study

## Empty Scene

The first slice specializes an inert game. The only reachable tick
effect is an increment. A u32 input always fits the u64 clock. K hashes
the resulting tick and every part of the empty registration through
the shared base digest implementation. The three zero allocator words
and length-prefixed empty input come from the store and pending-input
formats. No Rust-derived table or heap is needed. The first Lean probe
reported "history.gc_physics_baseline failed certify no_trap" through
gd_hash_bytes. Two fixed sequences of whole words make the lengths
explicit and keep the claim. See evidence.json and oracle/vectors.txt.

Measure batches of 128 fresh runs cycling tick counts 0 to 63. Compare
elapsed nanoseconds, alternating order after warmup and checking outputs.
Count allocation traffic in the same workload. This includes construction
and hashing and says little about a game with nonempty hooks.

Nine pairs in oracle/baseline.csv range from 0.99 to 10.98 ms in Rust
and 2.42 to 3.84 microseconds in K. Medians are 1.065 ms and 3.605
microseconds. The second Rust measurement ranges from 0.92 to 10.99 ms. The counting Rust allocator received 1,005,056 bytes
per Rust batch and zero for the K call path. The K function also verifies
no_alloc. This is allocation traffic, not peak memory. The Rust clock
loop constructs a generic simulation with the full schema. Constant
specialization removes that loop and all its allocation in K. This noisy
control does not establish parity for the engine.

## Control and diagnostics

The unmodified reference supplied 108 observations including all
three restore refusals, empty advances, the confirmation frontier,
and UTF-8 diagnostic text. K checks the recording generation with
Queue's landed guard. The control projection uses scalar and small
record results. The native adapter leaves the original game functions,
schema and payloads in Rust. For the control-only join Lean kept 78
runtime checks. The stateful owner is a separate experiment.

## Owned capture and advance

A session lends a u64 slot table to K. Each entry packs a generation
and a reference count. Checkpoint retention walks the complete root set,
including aliased arguments. On overflow or stale generation it backs
out the acquired prefix in reverse. The release cursor holds the final
reference across each provider completion. An interruption invalidates
the job and preserves its remaining references. The initial local trace
pair representation was removed after Queue landed its packed log.
Queue now validates and advances the window. Delivery computes the order
and transfers the prefixes before the delivery cursor commits. Standalone
checks select whole transitively used declarations in the same order as
the crate. The public prelude still comes from the lead.

The private owner passed the three-arm tests for rollback, poisoning,
trace sharing, retry, fork and rig order. The first large-record Wasm
build reported "undefined symbol: memmove" five times. Constructing a
fresh capture field by field avoided the freestanding link failure.
During a merge a shortened mutation join lost gc_events_pending_reserved
and GC_QUEUE_INVALID. Mutations now run the same join and tests as
the positive cases. No failing build counts as a seeded refusal.

## Interruption traces and limits

The recorder now includes the original poison.rs fixture module. For
Brittle it drives a tick and an edit, fails capability restore, drops
a replaced page, interrupts despawn and interrupts a shared page copy.
The Rust fixture checks every named call in CALLS against the cause.
For each interruption K compares the common refusal gate, poisoned
phase or store precedence, installed clock and recovery via open.
A checkpoint at 2 opens to an independent history that reaches 4.
For Dialed the argument levels are 1, 2 and 9. A drop failing at 2
leaves the suffix untouched. A failure at 9 releases 2 first. Both
observe clock 2. K obtains the same prefixes by walking the release
cursor against retained and outgoing handles.

The test applies the observed interruption as a failed provider call.
It does not reimplement the game's component writes, execute a Rust
unwind in K or prove equality of the rendered and saved worlds. The
private checks additionally expose stale handles, aliased increments,
invalid slices, pending release acknowledgements, fork closure,
quarantine and clock exhaustion. The reference build initially reported
`environment variable CARGO_PKG_NAME not defined at compile time` in
components! and `expected (), found bool` for despawn. The recorder now
sets the actual package name and discards the result in its unit closure.

The first sample of checkpoint faults let a quarantined release be
acknowledged. The next sample accepted two changes in the clock loan
guard and two changes to discard on an ordinary simulation. New tests
exercise an empty acknowledgement, retry after failure, a clock loan
without admission, quarantine, overflow and the exact boundary between
retained and discarded messages. The targeted checks keep regression
seeds for those branches. Sampling leaves other mutations untested.

## Dependencies and language friction

The core prelude provides the canonical digest and text primitives from
the vendored game data code. Queue and Events supply recording and input
operations. Delivery provides emission, ordering, transfer and discard.
No separate external library is needed by these paths. The closed Scene
specializes the empty allocator and held-input encodings in physics.lsrk.
The private history reservation table is local to this group. It covers
root ownership only. An owner that supplies actual pages or resources
must implement the final synchronous release behind each returned root.
A caller has to keep the presented frame and mutable view separate from
the capture. These constraints preclude claiming the full game.

A native signature with a callback type failed with
`[LSR0005] expected type; found fn`. A probe for catch_unwind reported
`[LSR0102] unknown K function`. Private K uses explicit phases and
completion results. Nested edit arguments need an explicit variable
and writeback. The longest state copies also needed field construction.
The audit cost includes reviewing the provider protocol and private
tests even when the native adapter bypasses only control decisions.

## Prior measurements before typed dispatch

The receipt on compiler 2f0700f0 has 306 approved and 120 residual
sites on each production target. The remaining checks are runtime
work. The standalone library includes the selected providers. These
are joint counts, so the change from the earlier 78 residual checks
cannot be attributed solely to the owner.

The 122 observations comprise 26 Scene hashes, 49 confirmations,
16 restore decisions, 10 text results, seven frame sequences, five
forks, one interrupted empty edit, six Brittle runs and two Dialed
runs. There are also 13 private checks. All 135 passed native,
forced sanitizer checks, Pilot and freestanding Wasm. The production
Wasm ABI received 26 additional direct Scene calls. All 21 fixed
mutations produced a failing history test. The additional kmutate
sample rejected five changes in each implementation file. These
sets overlap. No combined count of distinct mutations is inferred.

The differential extension ran while the unmodified Cargo suites
were executing. Before combining their results we compared the
production K join, native archive, Wasm, bindings, pins and all earlier
observations with the integrated build. Only the eight interruption
and retirement records were added to the reference data. The adapter
was unchanged. The current driver overlaps the Cargo suites with mutation testing.

## Typed values on Update 3

The signed-slice, dynamic needle, duplicate declaration and missing-call
scans found no affected History code. Its only f32 fields are storage.
The compiler accepts the Wasm builds without a larger stack. Private
records include sums and nested state so the PLAN join remains in use.
The active pin is recorded from the run.

Identity now reads and writes its exact canonical pair of u64 values.
The data derive still owns schema evolution. The adapter lends the
thread-local serial cell for non-Send lifetime issuance. K computes the
successor and compares stamps. Refused::Arguments carries one of seven
typed cases. Common data diagnostics use the unchanged vendored
game/data/wire.lsrk and the lead's data prelude. Offsets and capacities
wider than u32 use history's decimal path. The content provider owns
its private fragment string.

One million seeded inputs per Identity read, write and diagnostic entry
exercise EOF, surplus bytes, both sizes of render buffer, all tag bytes,
lone controls, UTF-8 fragments and invalid sequences. The first run
failed on display case 89, tag 17, with 5427337570942515215 in the
unused second word. The u32 guard belongs only to field and variant
tags. Retained the input and fixed that guard. The repeat passed.

## Closed Scene mutation audit

From history with HISTORY_CORE set to the absolute parent directory,
`kmutate physics.lsrk --root . --max 1000 --seed 1 --run 'python3 oracle/physics_mutation.py'`
found 49 possible faults. All 49 were refused and none timed out.
Each copy joins the shared base with its own physics source and checks
all the committed Rust Scene cases. This isolates the file from changes
to the private owner harness.

## Installing a capture

gc_history_apply_next drives the actual restore and open paths in the
adapter. Its requests select page installation, input and content
replacement, trace restoration, each capability by index, the world
boundary and the ordered release of five outgoing roots. Open skips
page replacement. A failed completion returns quarantine. The Rust
transport holds live typed loans, converts the outgoing values to
ManuallyDrop after the boundary and stops issuing completions on
unwind. The protocol tests cover open and restore with either trace
mode, zero to three capabilities and an interruption at each request.
Rust still materializes the provider payloads, including typed saved
capabilities. No complete store capture implementation is claimed.

## Call dispatch

The K dispatch table selects each operation during setup, tick, edit
and rebuild with explicit phases. It controls content admission,
callback scheduling, clock publication and the debug pause backlog.
The driver keeps the typed game functions and provider effects in
Rust. It passes a completion only on normal return. A callback panic
leaves the existing poison guard set. Private tests cover each dispatch
arm with and without optional content, every failed continuation,
the final representable tick, a held confirmation and backlog overflow.
The overlay compiled with cargo check and all 165 three-arm cases passed.

## Signed and Uneven edge fixtures

The supplemental recorder reads the original signed module in edges.rs.
For Signed it saves before ticking and loads the original twin. Both
then report their message's sign and the emission digest. The K replay
specializes the hook, encodes the argument with the data writer and
runs the tick effects and delivery against both answers. The K test
does not load a general save. The inputs include negative NaN, signaling
NaN, signed zeros, infinities, finite extrema and subnormals. We compare
the sign of the canonical argument's emitted value and its digest, never
the host's choice of NaN payload. The Uneven vectors exercise both a
valid false argument and a bool whose encoder writes 2. They check
the refusal, queue publication and unchanged clock.

The 13 observations passed native, forced ASan/UBSan, Pilot and Wasm.
The sign-bit change and inverted publication guard failed the replay.
These are partial replays of the two assigned test files together with
the interruption observations. A complete case replay would also need
the other registered games and original save and frame implementations.


## Native call audit

The adapter probe runs the same Rust Brittle scenario twice. The first
copy links the release reference, the second links the development
adapter. Each production binding records a hit only after returning
from the actual K call. The normal run must reach all 18 bindings and
match the reference observation. Each early return must miss its hit
and produce a different observation or fail the run.

Initially five skipped calls changed only the hit mask. The scenario
now releases through tick 1 before releasing through tick 2, exhausts
a one-tick fork, tries a foreign restore, checks the camera pair after
restoring the displayed state and tries a step after a failed edit.
Thirteen bypasses failed the scenario and five changed its output.
The separate example is compiled a second time with an immediate
return of zero. It must disagree with at least one frozen Rust hash.

The first integrated run left the probe's public re-exports in the
scratch crate. Two unmodified API checks looked for a corresponding
source module and failed. The probe now snapshots the private module
before adding its controls. After the probe the script restores that
module and points Cargo at the original generated bindings. The
instrumentation is absent from both Cargo test builds.

## Update 3 measurements

The production join has 415 approved and 191 residual sites per
target. The primary replay adds eight diagnostic and 18 Identity
observations to the earlier 122, plus four new private checks to the
earlier 13. It passes 165 cases on native, sanitizer, Pilot and Wasm.
The additional 13 edge observations use the same History sources with
the necessary provider declarations for their fixture.

The nine batches in oracle/update3.csv have median times of
1,103,326 ns for Rust, 4,207 ns for K and 1,048,464 ns for the Rust
control. Ranges were 1,020,682–7,157,885 ns, 3,825–4,677 ns and
1,036,516–12,025,963 ns respectively. Rust allocated 1,005,056 bytes
per batch. The Rust allocator recorded zero bytes for the K path.
These are shared-host observations for the empty Scene only.

## Audit and restore bounds

The two untested restore refusals concern different resources. With
no serial left, a same-view restore can still proceed. Crossing a view
must allocate a presentation stamp. Every admitted restore needs room
for another revision. Removing each check now breaks a separate test.
The atomicity checks observe both the owner and the retained pins.

The first exhaustive run found 151 passing changes among 1,339.
After adding cases for the owner, formatting, delivery, pause and
advance, the six-file repeat left 11 among 1,344. The extra five
possible mutations came from checking the u8 Player domain in K.
The Pilot sweep records any nonpassing mutation, including a failed
compile. The fixed mutations in the default check require a named
test failure. This distinguishes a behavior change from an unusable
test executable. Each passing change is explained in the TSV.

The original adapter always called Fragment::to_string. On release
wasm32 that trait implementation is absent. The probe now passes
the Fragment code through the production K export, copying between
the Rust and K Wasm memories. It requires the exact text E0494 and
at least one successful runtime call. A missing Rust target leaves
an explicit skip in the receipt. The K Wasm replay is mandatory.

## A detached World

The owner stages the loaded capture without touching the old live
simulation. It validates reference multiplicity before acquiring
pins. A failed serial allocation unwinds only the added references.
On success the original staging references are consumed. Calling
rebuild and then the World hooks closes the publication boundary.
An interrupted candidate is discarded in provider order. A failed
final release keeps the suffix in quarantine. Reconstructing the
published fields individually again avoids Clang's memmove import.

NoContentSetup requires an initial byte count of one. The new vectors
replace it with 2, 0 and u32::MAX. Opening the checkpoint and loading
the save must keep those values without running setup. The original
Rust fixture supplies the ticks, lifetime comparisons, confirmation
and next step. K uses the Queue frame and a detached World header,
with explicit argument slots. The test lends decoded fields to K.
It does not prove a general save reader or typed game callbacks.

In the first 161 load mutations, seven passed. The added cases cover
a missing alias check on the last schema root, a late hook completion,
an interrupted candidate at publication and polling releases too soon.
The repeat left only two equivalent changes. Neither the temporary
presentation stamp nor a release acknowledgement with no matching
outstanding handle can alter the published simulation.

## Update 4 measurements

The group check on 9d7587d8 ran 151 reference observations, 33 private
tests and 13 supplemental edges under native, sanitizers, Pilot and
Wasm. Lean approved 460 of 659 sites per target. The detached owner
and World and Queue providers account for the larger join. Both the
production and edge source hashes stayed identical when the new
compiler crates merged. Rebuilding the group from tracked sources with
an empty compiler cache and no Rust tree reproduced the production
source byte for byte.

The nine batches in oracle/update4.csv have median times of
1,168,194 ns for Rust, 4,276 ns for K and 1,158,720 ns for the Rust
control. The allocator still recorded 1,005,056 bytes per Rust batch
and zero on the K path. These figures apply only to the closed Scene.

## Shared payloads and arguments

The unchanged Update 6 run in oracle/update6-baseline.json used an
isolated checkout at 3dfd1fda9d and the archived 335a4d45 compiler.
Its primary and edge replays passed 184 and 13 cases on each target.
The native audit rejected 19 bypasses, Core passed 887 with 19 ignored
and Drift passed 16. The group had 470 approved and 196 residual
sites on each target. The shared binary changed during an earlier
run. The receipt comes from a repeat under a stable executable.

The new sources import five providers using oracle/imports.lsrk and
the lead's manifest. The same declarations enter the aggregate through
the lead's shared.py projection. The graph and aggregate builds have
different visibility rules. The graph exercises cross-file loans of
typed arenas. A loan lasts one invocation. The host cannot use an arena
as persistent storage for an arbitrary Rust Game.

Argument events occupy two ordered streams. The pending stream also
contains unrelated inputs. Inserting a value at the absolute position
in both would corrupt the decoded stream. K compares its rank with the
argument-only rank returned by Queue before committing either change.
A paused preview may set folded without draining the prefix. On a
running tick a mismatched due count leaves both prefixes intact. A
checkpoint stages a separate decoded root before acquiring the pins.
Aliased setup and current references take two pins per owner.

The Signed oracle uses the pinned game's own saved event bytes. The
decoder also compares raw f32 bit patterns and refusals on a million
seeded inputs. The save writer canonicalizes NaNs. The input decoder
itself preserves their payloads. Keeper tests use the shared byte pool.
A restored slot that already names the capture preserves its mark. A
replacement receives the requested revision and the saved digest.
The multi-slot driver tests a late kind mismatch with both a displaced
first slot and an unchanged first slot. A failure releases only new
claims. On success it installs all slots before releasing displaced
claims, since release can compact the byte pool.

Brittle stages five Shown values. A failed second entity clears only
the new prefix. A failed view callback leaves the camera in place.
A failed Touchy comparison consumes the latch and schedules a reset.
The next successful empty view clears the overlay. K checks tokens,
claims, anchors, serials and reset behavior. The recorder also checks
the original Rust panic messages. The tests cover the explicit failure
channel. Rust still owns stack unwinding and erased game components.

The paired measurement in oracle/3214567e.csv uses the unchanged
physics implementation at 36a2227070. The medians for nine batches
of 128 fresh Scenes were 1,165,360 ns for Rust, 3,605 ns for K
and 2,676,017 ns for the Rust control. The allocator saw 1,005,056
bytes on the Rust path and zero on the K path. The spread between
the Rust trials on the shared machine limits timing comparisons.

## Mutation evidence for shared storage

On 3214567e the sweep of the three changed implementations used
the Pilot driver and both frozen vector sets. The first run exposed
missing assertions about mixed suffix movement, terminal look values,
capacity and the untouched prefix of a failed restore. After the new
tests, all surviving edits matched mutation-survivors.tsv exactly.

| Implementation | Tried | Refused | Equivalent | Timed out |
|---|---:|---:|---:|---:|
| arguments.lsrk | 86 | 78 | 8 | 0 |
| retries.lsrk | 82 | 77 | 5 | 0 |
| resources.lsrk | 74 | 70 | 4 | 0 |

The other seven implementation files retain their 9d7587d8 sweep.
Their text is unchanged. The fixed regressions still run in every
default check, with a named test failure required for each mutation.

## Integrated build with the five shared modules

The Linux group run on 3214567e generated the same 101,464-byte
production source as an independent build from a tracked Core archive
with an empty cache and both Rust tree variables unset. Each target
had 549 approved and 292 residual sites. The direct-import graph
tested 216 cases. The joined provider variant ran 193 primary and
23 supplemental edge cases on native, sanitizers, Pilot and Wasm.
The combined Core build joined 232 sources, certified 7,254 of
13,065 sites on both targets and exported 872 functions on Wasm.

## Update 7 callback and codec integration

The direct-import replay stages the six new shared modules together
with the five earlier ones. The aggregate uses the same declarations
through the lead join. Registration and wire decoding need the same
Game Data writer. The graph exposes it once in the codec module and
imports it into the shape writer. The schema registration check uses
the existing READS validator, including the empty callback case.

The Rust recorder calls the original Scene, Field, Ordinary and Example
game implementations in a scratch crate. Nine observations capture
the registration id, list counts, shape bytes, initial values, queued
changes, row totals before and after three ticks, and presentation
counts. Each run takes a checkpoint, steps once more and restores.
K retains the registration tag with the saved state. Ordinary's fixed
single-field representation uses the u32 leaf for its bytes. The
shape comparison still uses its full descriptor. An unknown tag
or a mismatch between the restored game and live game is refused.

The pending directory stores generation and slot in one word. An
argument event is packed only after a successful decode. Publication
requires both insertion into the shared pending directory and a
matching decoded rank. The Signed replay resolves each token against
the batch and compares the saved bytes, the decoded value and tick.
A malformed value cannot become a queued argument.

The registered callback tests cover the interrupted Field tick with
one increment already visible, the external clock unchanged and the
guard still armed. Resize has a separate view-only binding. Its failed
update retains the last camera, leaves the simulation usable and allows
a later successful view. The rebuild probe checks separate outputs,
one epoch per pass, failure in each column and the posed revision.

In the native adapter, TypeId identifies the six primitive argument
types. K decodes and encodes the scalar. Rust converts the bits into
the declared type or translates the status into DecodeError. The
audit queues true for a bool game and reloads a save before calling
the tick that requires true. A default word therefore cannot substitute
for the native decode. The general Game implementation still supplies
its own callbacks and non-scalar schema evolution.

The seeded driver now checks six decoders and six encoders alongside
the four older entries. It compares all float bits, status, failure
offset, diagnostic bytes, output capacity and exact written bytes
against Rust. A million rounds cover 16 million entry comparisons.
The existing closed Scene timing baseline above is retained. It does
not measure these new game dispatch paths.

| Changed implementation | Tried | Refused | Equivalent | Timed out |
|---|---:|---:|---:|---:|
| arguments.lsrk | 94 | 82 | 12 | 0 |
| dispatch.lsrk | 163 | 155 | 8 | 0 |

This replaces the earlier 86-trial result for arguments.lsrk. The
other nine implementations retain their recorded sweeps. Reasons for
all 42 surviving mutations are in mutation-survivors.tsv.

The direct imports passed all 232 cases on the three test paths.
The aggregate passed the same 208 primary and 24 edge cases there
and on freestanding Wasm. Native64 and wasm32 each had 687 approved
and 369 residual sites for the production group. An archived Core
checkout with an empty cache and neither Rust tree variable set
reproduced the exact 130,588 bytes of production K. The combined
Core build on this revision joined 244 files and exported 884 Wasm
functions. Both targets had 7,421 approved sites and 5,918 residual.

## Second independent audit

The tag 3 restore refusal initially compared only equal ticks. A
permutation of the two operands passed the previous 208 primary
tests. The recorder now adds 3 and 4, 4 and 3, and the reviewer's
wide pair. The permutation failed test_gc_history_3 in Pilot.

Fixed-width decode entries borrow their maximum meaningful input
prefix and one trailing byte. The original bindings raised OverflowTrap
on the conversion of a 2^32-byte loan to u32. A 64-bit regression
checks both sides of that conversion and compares an actual 4 GiB
action between Rust Display and the native formatter. The input is
zero-filled and the comparison records all nonzero positions as well
as total length. It matched exactly over 4,294,967,382 bytes. A
separate test uses non-ASCII text that crosses the chunk boundary.

For arithmetic the original unpaused_steps was copied verbatim into
a probe with an observable backlog. In the case n=1, paused=false,
backlog=u64::MAX the Rust value after the panic was zero. The initial
K value was u64::MAX. K now returns the consumed backlog on this path,
and the adapter writes it back before the panic. In the paused case
the failed addition leaves the backlog intact. The generator pairs
the original method and Rust additions with the K entries across the
four combinations of overflow checking and debug assertions. All 96
rows passed, including the tick and charge comparisons. Both pinned
Cargo profiles check overflow.

### Changed-file sweeps

The receipt in oracle/audit-sweep.json includes hashes of the files,
the joined K with its tests, both vector sets, the two wire files,
the Pilot driver and the compiler pin. The check runs fresh trials.
No cached count substitutes for a test.

| File on 3214567e | Tried | Refused | Equivalent | Timed out |
|---|---:|---:|---:|---:|
| types.lsrk | 193 | 185 | 8 | 0 |
| control.lsrk | 116 | 116 | 0 | 0 |
| sim.lsrk | 509 | 507 | 2 | 0 |

The first run for types.lsrk found nine survivors. Testing code 2
with a second operand of 2^32 caught a guard that would incorrectly
narrow the unused operand. The remaining mutations are explained in
mutation-survivors.tsv. Unedited files retain the previous results.
Arguments, dispatch, resources and retries were swept on 3214567e.
Checkpoints, delivery, loaded and physics retain the older 9d7587d8
results. These older trials are historical, separate from this sweep.

## Shared pages, capabilities and diagnostics

The five rows now use seven further published interfaces. The History
join projects the lead's declarations in dependency order. A second
test compiles actual imports in scratch. The private symbols in the
Data diagnostics module receive the lead's own data_module prefix
so the module can coexist with the public codec's GDReader. No public
name, field, or body changes in this projection.

The edge recorder includes the crate's own Twins and Double fixtures.
It compares the duplicate name diagnostic on construction and load.
The load comparison includes the value before the reader, a truncated
payload, an exact payload, and a decoded value followed by junk. The
last case mutates a detached slot before Reader::finish fails. The
live arena remains untouched. The six-slot test distinguishes both
Counter makers even though their type lookup selects the first.

The Boundary recorder uses the original Probe and log. The World
iterator freezes the store while the hook runs. The K observation log
is distinct from each checkpoint. Failed hooks retain their last
observation. New worlds get their own logs. In the poison tests the
snapshot retains an additional claim for each occupied look during
a failed present or comparison. On success the new serial comes from
the detached bank. The failed Tally callback stops restoration after
the preceding slot and the original saved state still opens.

The checkpoint recorder uses Brittle at ticks 0, 1 and 7. After a
further tick it reads the sum of five Anchor values, opens the old
checkpoint and restores it in place. Both reads of the snapshot also
report Tally. The replay uses typed 64-row pages and separate links
for live, saved, opened and outgoing directories. A denied pin and
a mismatched schema leave the current directory and saved references
intact. Releasing the replaced directory drops its last page claim.
These observations do not cover Fragile ownership or arbitrary
column layouts.

The adapter passes a Content code and its private development text
as separate UTF-8 windows. Fragment::fmt is a single write of that
private string. K selects the published prefix. The release Rust
target omits the string entirely. The Wasm probe forwards its three
slice descriptors to the production K export. A custom code can be
displayed without a five-byte receipt. Schema identifiers never pass
through u32. DecodeError offsets and TooLong bounds through u32::MAX
use owned notes. Larger values use the wide wire implementation.
Tests exercise the last narrow and first wide values separately.

### Changed K files on compiler 3214567e

The preceding sweep used the same 269 tests in every copy. The receipt in
oracle/seams-sweep.json fingerprints the production join with tests,
the frozen inputs, the Pilot driver and each implementation file.

| File | Tried | Refused | Equivalent | Timed out |
|---|---:|---:|---:|---:|
| sections.lsrk | 72 | 70 | 2 | 0 |
| hooks.lsrk | 24 | 21 | 3 | 0 |
| interruptions.lsrk | 61 | 55 | 6 | 0 |
| versions.lsrk | 66 | 64 | 2 | 0 |
| fragments.lsrk | 61 | 59 | 2 | 0 |
| types.lsrk | 193 | 185 | 8 | 0 |
| Total | 477 | 454 | 23 | 0 |

An exploratory pass exposed omitted checks on refusal positions,
empty section offsets, failed writes to the directory, proof size,
occupied output arenas, and metadata on narrow DecodeError values.
The tests now assert those fields. The presentation candidate also
uses the detached scope's serial until retirement succeeds. The final
run started after these changes and matched mutation-survivors.tsv.
The earlier audit receipt is a separate historical run.

## Typed saves, input, delivery and content on 3214567e

The additional recorder uses Bell from the game fixtures and the
Ordinary resource from content.rs. It checks same-tick press and
release, a held action, the late request, message and cue bytes,
emission digest and order. The action directory may move on insertion.
The simulation retains names and resolves a row by name for each
query. A separate check reads without consuming, crosses a tick and
checks the zero-tick buffer window.

The registered Blob's save section starts with a presence byte.
The encoder for its contained value omits that tag. A 512-byte
repeated value exercises the real LZ block. The recorder compares
save_uncompressed followed by compact_save with the direct save.
It also creates a second resource ID and puts the higher ID first.
The reference rejects this directory at byte 424. The initial K
implementation used the scan option, which accepts unsorted rows.
The production lookup now requests increasing order. Invalid blocks,
short destinations, mismatched shapes, missing IDs and trailing
bytes leave no claim behind. A clone is separately encodable after
retiring the original.

K borrows a private outbox image for both confirmed prefixes. The
adapter only drains and reorders values after returning that loan.
The million generated delivery comparisons use the unmodified Rust
Data encoders and a separate Rust stable-sort model of prefix, policy
and cursor behavior. Direct comparisons with unmodified Sim::deliver
use the reference scenario and Cargo tests. The generated inputs
include nonmonotone queues, equal ticks, UTF-8 topics and replay.
The single-call ABI cannot represent every native outbox. Rust still
owns the live typed vectors, private count index and no-copy discard.

The content recorder uses Supplied and Computed from the unmodified
fixture. The K specialization uses the immutable argument on creation
and load, and a retained sealed claim on open. The computed edit
must fail before changing the queue. A registered empty continuation
exercises old, current and unknown identities in ordinary and reported
load. Preparation receives its completion from Saves. No custom
migration or resolver is claimed.

The checkpoint fixture owns one live Blob, a pending Blob at tick zero
and an ordinary Seen. A blank destination implements capture or open.
A populated destination receives only changed handles. A failed
later slot undoes each new claim without releasing any displaced
value. Repeated restore preserves revision marks. After a step the
opened branch and restored branch agree on both resources. Rust also
compares their complete saves. The K replay checks its own final pool
is empty. It does not construct an entire registered save for this game.

### Mutation review of the four new implementations

The first pass exposed 13, 11, 3 and 14 survivors respectively.
The new checks cover compact and unordered directories, capacity
equality, post-loan bytes, retained action state, zero-tick delivery,
corrupt Seen width, stale generations and rollback with unchanged
handles. The second pass left eight equivalent mutations. The TSV
records the reason at each site, including both disjunctions in the
read bounds check. The rerun used the frozen 298-case input. See oracle/ship-sweep.json.

| File | Tried | Refused | Equivalent | Timed out |
|---|---:|---:|---:|---:|
| incoming.lsrk | 83 | 82 | 1 | 0 |
| mailbox.lsrk | 47 | 42 | 5 | 0 |
| initial.lsrk | 23 | 21 | 2 | 0 |
| retained.lsrk | 79 | 79 | 0 | 0 |
| Total | 232 | 224 | 8 | 0 |

Earlier receipts cover the sixteen unchanged implementations separately.

## Twelve shared providers on 3214567e

The native callback binding lends a listing after pause validation.
K uses the shared look_bake decision. The synchronous callback holds
the original Fragment, or the original static rows until the provider
choice returns. The Rust fixture now rejects a failed look_bake at
construction. The same fixture serializes a nonzero Identity and its
derived shape. The live adapter passes the word pair and the generated
shape through K. The Rust Reader keeps its field-by-field position on
a short read. Its evolved field map and About are still private.

The Supplied recorder queues a change at tick 3 followed by a change
at tick 1. It compares a freshly opened checkpoint with the source
simulation after each tick. The K replay retains one typed batch and
copies the directory. A short projection returns GD_NONE. Validation
checks the entire starts and pending stream before the maker runs.
An over-budget value leaves the old candidate intact apart from the
refusal code. The detached pool holds two values for three claims.
The first value is both active and scheduled. The step loop transfers
due claims, and releasing the last live claim returns the pool to zero.

Checkpoint replay couples the captured resources to the pinned
slot and generation. Mismatches and foreign sessions fail before
restoring the first slot. A retired slot releases the set at its
corresponding acknowledgement. The page fixture authenticates
Tally through its registered key. A busy gate refuses a second loan.
Aborting a fresh loan releases its ticket without installing the word.

The publication fixture compares the camera's x bits with Brittle and
checks the cached shot at the same tick. The rig here projects the
closed orthographic case through kind 2. A renderer ticket owns its
own name and value until the overlay retires. A second loan fails
while the first is live. A rejected row rolls back both claims.

Direct registrations stage source pairs and keep a directory in
declaration order. The shared probe reads the saved header. A separate
test uses the generated Identity descriptor to stage and re-encode
the words. Two Rust descriptions exercise a leaf, Option, tool and
asset. The comparisons include the final digest, two tick rates,
both asset code flags and the maximum chance word. These are closed
fixture paths. No public game registration is inferred from them.

The sibling graph uses the lead's providers. It shares Content's work
and resolver between Load and Make and projects the same Span and Tick
for Mail and Roots. The derive codec, diagnostic reader and save parser
use private names in scratch. The group K files declare none of these
provider records.

| Implementation | Tried | Refused | Equivalent | Timeouts |
|---|---:|---:|---:|---:|
| session.lsrk | 77 | 70 | 7 | 0 |
| publication.lsrk | 53 | 50 | 3 | 0 |
| directory.lsrk | 51 | 49 | 2 | 0 |
| metadata.lsrk | 75 | 59 | 16 | 0 |
| Total | 256 | 228 | 28 | 0 |

The exploratory pass reported 47 survivors. The final sweep ran
the entire 307-case Pilot input on each of the four edited K files.
The remaining 28 match mutation-survivors.tsv, including repeated
edits to six overwritten fields. The receipt in
oracle/directory-sweep.json includes the joined test hash. The other
twenty implementation files retain their prior receipts.

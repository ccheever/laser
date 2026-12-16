# Depth keys and validation

A first run accepted the wrong sign at 0x80000000. The only inputs
with the minimum base lacked a matching unsigned index span.
Add the span from 0x80000000 to 0x80000004. The first post replay
also collapsed an internal encoded-only refusal and u32::MAX
during final validation. Check the internal outcome separately.
These two changes now fail independently. The grid comparison
at equality is equivalent as recorded in mutation-survivors.tsv.

## Inherited optimized comparison

The run at 31a620780c used 262,144 key evaluations per sample with
three warmup triples and 21 measured rotating triples. Each result
includes the moving flag. The K call is 23.67% slower than the
shipping expression (paired bootstrap 95% interval 18.50 to
23.72%) and 4.21% slower than the checked, non-inlined flat Rust
slice version (2.19 to 4.35%). Each loop uses prebuilt inputs,
no heap allocation during timing, and a digest. The flat inputs
are 64 bytes per view and 24 per pair. The adapter must construct
these buffers too. The timings omit sorting and construction,
so cannot establish a whole-frame improvement. Keep Rust.

## RFC candidate for borrowed fixed arrays

Allow length proofs on fixed-array loans to carry through an
exported call without rebuilding the array or checking the length
again. Keep checked entry points for dynamic callers. Compare a
batch operation with a single pair and the inlined Rust expression,
including the cost of packing, the first moving bit and signed-zero
ties. Independent review remains with the coordinator.

## Stable depth order

The initial slice compares 75 non-spatial traversals with the pinned
shared_sort_by_key, including equal, descending and seeded duplicate keys.
The same-depth tie must preserve traversal order. The K implementation
borrows the unmodified base 007 merge utility. Two u32 work arrays and
one u64 key array cost 16 bytes per instance, plus the result rows. The
adapter allocates those arrays on a cache miss. Its spatial path still
needs canonical owner comparison. See oracle/vectors.txt for the complete
permutations. The original provider copy was byte-identical to the lead's contract.
The production join now loads the declaration module directly.

## Current paired.csv

The new baseline uses the same depth-key workload as the original run
above. The paired median change is +16.44% versus shipping (+16.37 to
+21.60) and −2.09% versus flat Rust (−2.18 to −1.92). The likely costs of
packing and crossing the ABI remain unmeasured. Keep shipping Rust.

## Fitted depth schedules

The oracle borrows the original merge loop with real ScheduledPass
builders. A tile records its source index in the rectangle so reversing
two otherwise equal tiles is observable. K preflights capacity, groups
tiles in declaration order, emits one clear for an empty atlas, and
chooses the read suffix. Output scratch is 68 words. A refused plan
leaves the destination intact. The producer still supplies matrices.

## Batch construction and publication

Sixteen combinations of the four builders run against the original
Batch implementation. The oracle changes each field independently
including renderer, producer and the ignored counted function pointer.
The checked row uses the shared plan contract after store splitting.
One row borrows the two runs at offset zero. K refuses a malformed loan
before increasing the draw count. The adapter retains the typed
identifiers and the backing vectors for the lifetime of the frame.
The tracer uses a private local named mode, so the phase selector is
called choice to keep its u32 argument intact.

## Pixel configuration

K now owns the probe sequence, tombstones, growth requests, rehash,
publication and removal. Each live lookup charges actual comparisons.
The Rust shell lends 8 bytes of tagged key and 20 bytes of configuration
per bucket. It allocates exactly the length requested by K when the
table reaches half load. The old storage stays available until a
successful resize. The table has no release work beyond dropping both
buffers. Test traces cover 48 sequences of 14 operations. IDs with the
same low bits exercise a wrapped chain, removal, and lookup past a hole.
The oracle executes the original attach body on a Rust HashMap. The
256 bar colours check channel order and the exact little-endian upload.
The GPU still owns the clear pipeline, groups and buffers.

## Post schedules

The 512 transitions cover presence, all four hook tags, the colour-only
bit and changes in kind, name or extent. A row loan plus a logical length
replaces a sliced record window. Calling take on the record view gave
LSR0107. K interns static names by byte equality for the loan. The adapter
consumes the retirement decision before replacing the schedule.
K also folds successive changes for an unlisted effect. The registered
slot lookup remains the shared K provider. Rust retains the active
presentation, owner identity, external schedule callback and unwind guard.

## Dependencies and evidence limits

The standalone join borrows the lead's pinned game math and data code
through pose_math and receipts. The operations used directly here are
gm_lerp and gd_copy. The shared text helpers and local merge are from
base 007. The pass contract is resolved directly from shared/contracts.
No Rust source feeds the K build. The local open-addressed table replaces
the pixel HashMap. It uses the public view number and retains no host
object. The old table and replacement temporarily coexist during growth.

The oracle links the release crate and extracts private expressions
from the pin in scratch with small surrounding types. Its 1,835 rows
exercise decisions and transitions. Full frame inputs, GPU readbacks
and callbacks run separately through the unchanged Rust tests. A
successful trace alone does not prove that all Rust logic was removed.
Each negative control suppresses one exported call in a positive test
or a direct ABI probe. Direct probes establish the call boundary only.
The production overlay still uses host logic as described in NOTES.md.

The first sampled sweep left eight survivors. Additional cases cover
the boundaries those changes exposed. Repeating the same sample left
one equivalent assignment at the minimum table size. The fixed sample
covers 40 changes per implementation file. The 35 hand-seeded refusals
and the sweep execute against the Wasm replay. The unchanged replay
also runs on the three native configurations. That baseline Lean run
reported 204 approved sites and 89 residual sites on each target.

The first screen HUD check required the general renderer's ADAPTER
banner. This test reports unavailable hardware with NOT RUN and does
not print the banner on success. Require the named end-to-end case,
reject every NOT RUN and retain the renderer's independent adapter
check. Stock and integrated tests still require the workspace Bun
for the registration check. See REPORT.md for the full result.


One intermediate seeded run printed `./check.sh: line 30: ort: command
not found` after all 35 controls because the script changed during
execution. The saved script passed bash syntax validation and the
complete subsequent run. No result depends on the interrupted run.

## Update 7 and deferred order reuse

The unedited check reproduced 1,835 vectors, 32 tests on each target
configuration, 35 rejected seeds and the same registration failure.
The update was already installed at the start of this pass. The baseline
sweep retains its compiler pin, translation unit and vectors. Each added
module has an independent fast Wasm replay, native fallback, input hashes
and up to 40 sampled faults. No baseline module imports an added module.

RcDeferredKey carries the source range, producer, pipeline, geometry,
scope, span endpoints and revision. RcMotion retains a tick and binary32
phase. K compares both matrices as floats so signed zeros compare equal
and a NaN always misses. K rejects an invalid producer before updating
any revision. A wrap first walks affected orders and only then lowers
the recorded highs. Scratch for current descriptors and revisions is
retained with the frame. Rust still supplies the live view map, spatial
owner semantics and dynamic fit and draw calls.

The first cache sweep accepted one redundant assignment and two missing
end checks when both inputs had the same length. Unequal short inputs
now separate these checks. The batch seed initially matched two sites
(`AssertionError: ('batch_equal', 'a.count!=b.count')`). Qualifying the
original condition keeps the same fault in batch equality.

The generated comparison extracts the Rust holds expression and depth
calculation at the pin. It rotates the exceptional binary32 words over
every matrix slot, both pose translations and phase. The probe in
answers.rs uses a distinct payload after a successful native call.
Restoring the expected fixture answer must then fail the probe. These
are direct binding controls, separate from suppression in a positive
Rust test. They do not establish ownership of the remaining host paths.

## Phase plans with the published pass contract

The slot prefix is packed once per fit call. K resolves the renderer
and producer against the borrowed headers before dispatch. This costs
linear scratch in the slot number. The frame keeps the GPU draw calls.
For each window of at most 32 batches K builds the plan through the
shared function, validates the two loans and returns a stable index
permutation with an immediate prefix. Larger plans feed further windows
in the same traversal. The prefix comparison uses the two Rust filters
extracted from phases.rs. The unchanged tests exercise actual GPU emits.

The first isolated Wasm build rejected a public arena parameter in
rc_registration_find. Using the lead's linked_source keeps that parameter
internal just as the production join does. The mutation sweep exposed
uncovered registration allocation failure and indexed batch acceptance.
A one-byte arena and a valid indexed batch now catch both faults.

## Pixel command and byte prefixes

A loan into the current Writer carries the existing count, byte length
and upload charge. rc_writer_append selects a command or shader bytes.
rc_writer_buffer handles an upload, including a no-op for zero bytes.
K writes into the unpublished tail at the returned offset. The adapter
supplies initialized backing, typed command payloads and handles. A
refusal leaves both prefixes and the visible bytes unchanged.

K now finds a clear pipeline by format, sample count and depth, publishes
its key after device creation, and computes the missing uniform count in
64 bits. It also decides the epoch and uniform route. The initial stream
sample accepted an overstrict byte-limit check. A command after the last
byte now separates equality from overflow. The only remaining stream
survivor changes an initializer overwritten on both branches. The clear
sample accepts a redundant subtraction at equal limits.

### Registration, geometry and admission

The registration issuer and geometry id now cross together. Resolve
the pipeline and geometry bounds before filtering. After the filter,
compare the role and format runs and default the optional range in K.
For nonempty in-bounds ranges ask the original geometry for its reach
and lend RcReach to K. Empty ranges still validate the base vertex.
The adapter packs both layouts per ordinary draw. These temporary
vectors and the owner's live reach cache are outside the depth timing.
The generated run checks default and explicit ranges, u32 endpoint
overflow and signed bases against the pinned batch expressions.

### Post schedule replacement

Resolve the registration before invoking scene or schedule. SlotRoutes
in sync already executes rc_slot_find for membership. K installs the post
tag from the producer's lit and multi options. Both schedules lend one
byte run and end offsets, with one entry for each target. K interns names
by exact bytes for this comparison and retains no ids. It selects the
first matching pipeline pair, validates phase and evaluates retirement
with the action bits. The adapter still allocates the borrowed arrays
and keeps the original unwind guard around the live schedule. Generated
inputs vary view and named targets, dimensions, empty and UTF-8 names,
flags and schedule lengths. The Rust check uses post.rs at the pin.

The initial route sweep accepted deletion of the per-name offset
guard. Invalid final lengths failed independently. Keeping the final
length valid while decreasing or overshooting an interior offset now
catches the missing guard. All 40 sampled changes failed the rerun.

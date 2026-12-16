# World

This [group](../GROUPS.tsv) owns the 14 files in [coverage.csv](coverage.csv).
The lead already provides four World chance projections in base. Keep
the [production order](join) after the shared declarations. All public
names are mapped in the [core index](../README.md).

## Capability construction

Pass the registration ids and a byte per optional key to
[gc_world_construct](construct.lsrk). A zero flag means None. A one
flag with id zero means Some(ListId(0)). Keep both slices and the
pose id fixed until publication or failure. Action 1 requests one
factory. Acknowledge it with gc_world_constructed and the requested
slot. An unexpected slot or invalid next flag leaves the prefix
unchanged. Action 2 publishes the complete prefix with tick and
pose revision zero, the initial seed and the built-in pose key.
Action 3 ends construction and discards the prefix.

The [adapter](../oracle/adapter/construct.rs) binds the fallback
and creates typed resources first. It invokes only the requested
factories, keeps their boxes in order and resumes any panic with
the original payload. Rust drops the unfinished vector on unwind.
The [probe](oracle/construct/seed.rs) starts observation after
registration. It opens seven checkpoints, injecting a refusal
at each possible slot before the successful open. Both Rust test
executables declare the fixture as bypass::boundary so the generated
list id is identical. The [replay](oracle/construct/replay.lsrk)
checks each key, ordinal, refusal and publication.

## Transform storage and staging

This specialization supports the empty bundle and the built-in Transform
column. Lend at least six u32 words to gc_world_new. Each further 34 words
provides capacity for a live slot, a pending row and four pose breaks.
The loan stays exclusive and stable for the world's lifetime. Use the
same loan for all operations. Call gc_world_release_breaks after consuming
the break list. No slot holds a host pointer or owns a destructor.

gc_world_staging reserves n handles and n breaks together. A nested
staging or a world mutation during the loan is refused. gc_staging_world
gives batch progress and the committed live count. gc_staging_entity
predicts the k-th handle. Its invalid index is u32 max. Supply the saved
column id and canonical bytes to gc_staging_stage. The result gives
status and byte offset. gc_staging_cancel releases unpublished rows and
gc_staging_commit publishes in ordinal order, including empty bundles.
Breaks carry the committed handles. Read a Transform only after checking
gc_world_has. Despawn operates on leaves. [Tree](../tree/world.lsrk) supplies
postorder for a whole subtree. K scans free slots in index order and permanently
retires the terminal generation.

Run ./check.sh with the same environment as the [crate check](../README.md#reproduction).
Its 19,089 lines of oracle code include the Rust observers, K replay driver,
mutation runner and evidence writer. The two unchanged game/data files
under oracle/vendor are test dependencies from c1d03708. The retained
vectors and test dependencies are excluded from that count. The current runtime
bridge uses K for column lookup, both ordinal checks, duplicate
row admission and the pending pose break queue. Rust still stores arbitrary typed rows.
See [the receipt](evidence.json) for the last full run.

## Scratch ownership

Initialize one metadata loan per World with gc_scratch_init. Four u64
words hold the epoch, live slot count, ticket counter and total clears.
Each type uses another six. Assign one noncolliding key per specialized
type. gc_scratch_begin advances an epoch only outside outstanding loans.
gc_world_with_scratch returns a ticket and tells the caller whether to
restore the default value and clear before its callback. Status 1 means
a nested loan of the same type, 2 a full table, 3 an exhausted counter.
gc_scratch_return ends the loan even when the callback or clear failed.
Only a successful return makes the contents live for the current epoch.

The vector specialization partitions a separate stable u64 loan evenly
among all available slots. Keep its capacity fixed across calls. Clear
resets logical length. A fresh request also resets retained capacity.
gc_scratch_resize refuses stale tickets and sizes past the partition
before writing. On growth it fills only the newly visible suffix.
Shrink keeps the high-water capacity. The [callback replay](oracle/callbacks/replay.lsrk)
specializes CostGame and Panics. It advances epochs, applies the fault
flag for repeated clears and checks retry after both kinds of failure.
The proof comparison receives the three hash words from history and
returns all type keys used at the first mismatch. A short key output
reports the full count for retry.

The [proof driver](proof.lsrk) owns the tick budget, action order,
three hashes and first divergent tick. Start with gc_proof_begin on six
exclusive u64 words. Follow each returned request once, then pass its
number to gc_proof_finish with the returned tick or hash. At the third
hash, lend all current scratch metadata and one output key per registered
type. A refused completion returns 16 and leaves the request pending.
The mismatch action 12 reports state[2] and the first state[5] minus
one keys. Complete both release requests before returning a mismatch
(15) or success (0). The Rust adapter supplies the histories and runs
the individual operations. During unwinding its scoped variables
release the histories in reverse order. Scratch callbacks and typed
destructors remain Rust.

## Hook dispatch in the integrated build

The [bridge](../oracle/adapter/boundary.rs) creates a hook presence
byte per registered capability on the first boundary, then shares
that immutable table with copies using the same schema. K issues
one callback index at a time. Rust lends the actual trait object
and holds the store read-only guard for the requested interval.
On unwinding, the host signals an interrupted callback, restores the
boxes and continues with the original panic payload. Rust retains
the cause of that interruption. The K replay distinguishes the
write refusal and the explicit panic from the recorded fixture.

## Capability lookup

Use [gc_world_capability or gc_world_capability_mut](capabilities.lsrk)
with the number of registered capabilities. Keep the list unchanged
throughout the search. Action 1 requests a shared type check for the
given slot. Return its result to gc_world_capability_result. A different
slot or an answer after completion is refused. Action 0 signals absence.
Actions 2 and 3 select a shared or exclusive downcast, respectively.
The game can observe each as_any call, so the search stops requesting
comparisons as soon as one matches.

## Resources and capability boundaries

Resources currently specialize on one u32 payload per schema slot, as
in the Counter game. Open a GcResourceSlot with gc_resources_new and
two zeroed u64 loans. Reserve three words per retained version and one
word per simultaneous borrower. Keep these pools private to that slot.
Capture and restore use pinned handles. Drop each capture once via
gc_resource_release. A shared version detaches on the first write.
Read or mutable access returns a unique ticket. Use gc_resource_return
to end it. Mutable access refuses content and frozen worlds. Hash after
releasing the writer. K hashes the presence byte and canonical word
with game/data's length-prefixed SipHash and invalidates the digest on
change. A content owner supplies its sealed digest on replacement.

[GcResourceGuards](guard_owner.lsrk) stores a content flag and a u64
in a typed K arena per World. Each [transition](access.lsrk) operates
on the selected slot. The packed control retains its own copy of
that word to compare the same transitions. Zero is free,
u64 max means one writer, and other values count readers. Pass the
current word and the backing borrow result to gc_resource_open.
Only a zero status grants access. Status 1 means unset, 2 conflict,
3 frozen world, 4 immutable content and 5 exhausted reader count.
The session refuses a nonexistent physical slot with status 6.
Keep the returned word until another admission or release changes
it. Call gc_resource_close once for each successful guard, using
the current word and the guard's mode. The Rust host retains
RefCell for memory safety and for borrows through internal codecs.
A drop handler returns each guard to K during unwinding as well.
The Counter specialization uses these same K transitions.

gc_world_boundary borrows all capabilities, preserving the previous
read-only setting. Pass a stable registration-order vector of hook bits
to gc_world_next_hook. Complete each requested call once with
gc_world_hook_result. A refusal immediately restores the caller's mode
and releases the list. No hooks remain when the next index is u32 max
and taken is false. The fixture executes the Probe and Dropper behavior.
Arbitrary capability code needs a separate specialization.

## Lending a Copy column

Give gc_world_for_each_with a stable, exclusive column of live rows in
entity order. Each row holds an index, generation and raw value word.
The cursor allows one current writer at a time. gc_lending_get returns
a live copy by complete entity handle. gc_lending_other indexes peers
in entity order, skipping the writer. Status 1 means stale or absent,
2 an attempt to copy the current writer and 3 an expired loan. Call
gc_lending_write with the current handle to publish immediately and
gc_lending_end before advancing. The column owner supplies a unique
writable page before starting, then records marks on touched rows.
This specialization leaves page detachment, watch delivery and generic
query scheduling to store.

## Dense digest example

Call gc_dense_digest(ticks) with a u32 tick count. The return is the
u64 digest over the 1, 513 and 1,600-row games in Rust layout order.
K allocates one frame, initializes each world, lends matching runs of
up to 512 rows, applies both updates and reuses a slot every 37 ticks.
The frame holds 14,640 words. Every call starts fresh. The public
example contains no variable layout, presentation, input or panic
injection. Those general simulation operations remain separate.

[Twins](dense/twins.lsrk) stores the generation, presence mask, setup
ordinal, count, heat, vertical position and rotation of each row. Spin
repeats every 60 ordinals. The ordinal determines horizontal position
and Step except on a replacement row. [Digest](dense/digest.lsrk)
folds the allocator, pending input, outbox and the saved column roots
in wire order using game/data. One local implementation covers the
uncached row and root operations missing from game/store. Vendor
versions are pinned in [SNAPSHOT](vendor/game/SNAPSHOT).

The [recorder](oracle/dense/record.rs) links the unmodified example
and compares ordinary and dense hashes after every step. Native and
Wasm run all layouts. Pilot and the two other laser test arms use
the smaller layouts. The receipt gives the counts separately.

## Dense watches and failed ticks

Hold one GcTwinWrite across calls to gc_twin_advance. Its index names
the watched Count row and GS_NONE disables recording. A successful
tick resets seen and records the before and after values for the
matching slot. A nonzero panic_at stops the first loop after the
first write on that tick. A poisoned instance refuses both another
advance and gc_twin_read. The [checkpoint test](oracle/interrupt/replay.lsrk)
copies the allocator and the whole backing loan before the failed
tick and opens the copy with a fresh watch. The ordinary digest
entry has neither a watch nor a panic tick. The fixtures compare
numeric Count fields, the rejection and the hash. Unwinding, the
rendered diagnostic and source locations stay in the Rust oracle.

## Dense readers

Loan gc_twin_marked one u32 per allocator slot for the duration
of a tick. The two loops set the write bits at the point of mutation.
An empty slice disables collection. Drain the marks before stepping
again. [The reader operations](dense/readers.lsrk) use them to
distinguish live changes, removals and retained values. Pose page
bounds are half-open offsets within a 512-row page. The current
Twins layouts have no hierarchy and each Count scope produces
one Shown value. [The test](oracle/readers/replay.lsrk) checks
the seven ordered change lists, both work counters and six numeric
report fields. The no-outside-read case is checked in the Rust
observation. General scope ownership and rendering live elsewhere.

## Copy-on-write column

The [column](column.lsrk) specializes the dense Hot row of
cow_paging_020 to ten u32 words per entity. Lend gc_column_new
20 words per row plus one directory word per page. Page sizes are 64
and 512. A zero rows field indicates refusal. Populate the first bank
in entity order starting at the returned pages offset. Keep metadata
and both banks private. The second bank starts at pages plus stride.

One checkpoint may pin the current bank of each page. The first
gc_column_write into a shared page copies its populated prefix to
the alternate bank. Each subsequent write on that page reuses the
detached copy. Read offsets through gc_column_word and request the
captured offset only while pinned. An invalid row returns u32 max.
Never keep a returned offset across a write, restore or release.
Restore is repeatable and retains the checkpoint. Release unpins it.
Reset clears the copy and write counters and the 64-row attribution
mask without changing either bank. The fixture sends the computed counters to
[the Views audit](../views/audit.lsrk) and compares both findings
and the occupancy, amplification and projected byte values. The
large and small test suites together include every snapshot. Arbitrary
component destruction, nested checkpoints and general allocation
remain outside this specialization.

## Anchor guards

[Guard operations](guards.lsrk) use the [bounded store stack](holds.lsrk)
projected by the store's own tool from its unchanged vendored sources.
For the Anchor type lend a column of generation and value pairs in
dense index order. Prevent structural changes while any guard is live.
Initialize a stack with one u32 length header and nine words per
simultaneous guard, one u32 term count for the unfiltered query, and
a u64 serial followed by one ticket per guard. All headers start at
zero. Keep the loans private and stable. The owner checks the complete
handle and then acquires a row hold. A whole-column hold uses GS_NONE.

Status 1 is absent or stale, 2 a conflict and 3 a full or exhausted
owner. Use gc_guard_read or gc_guard_write with the returned value.
Release once with gc_guard_release. A stale ticket cannot release the
next occupant of its stack slot. The whole-column checks assume all
rows participate. Query filters, optional columns and fallback selection
need their actual presence probes in a general query engine.

## Dense traversal in the order test

Supply the matching entity indices in ordinary traversal order and
two u32 words per matching row to gc_world_query_order. The shift is
the log base two of the page size. The returned bank offset names
one source position per row, valid until the next use of the loan.
The function rejects an invalid shift or a short loan with u32 max
and leaves the entire loan unchanged. The default order is the identity.
For a permuted walk the K merge passes compare seeded page and row keys
with the vendored game/store comparator. The Summing test uses singleton
loans in this order. The store's unstable sort comparison count remains
outside this implementation.

## Runtime scratch bridge

The World check joins the base and World libraries and reuses the
[lead adapter](../oracle/adapter/test.sh) with --joined. The same
bridge serves the full combined build. Each World starts a
[GcScratchLoans](scratch_owner.lsrk) session at epoch zero. A K arena
keeps the successful epoch and live ticket of each type. It refuses
an epoch change during a loan. An interrupted clear or callback
returns the slot with the previous epoch marker. A retry in the
same tick must clear it again.

Only a proof needs a packed projection. For that comparison lend
gc_scratch_words(n) words for n types. A zero result refuses the
allocation. Keep all metadata private to the World. The separate
packed implementation remains in the differential controls.
The [search](scratch_search.lsrk) requests TypeId
equality one slot at a time in insertion order. A match selects
that slot. On exhaustion K asks for the default value of one new
slot. The adapter constructs it before publishing, so a panic
leaves the table unchanged. It borrows the associated Box only
after K grants its ticket. The
loan's Drop forwards its success flag on normal exit and unwind.
Rust issues the game's clear and callback calls, charges the shared
work counter when K requests a clear, and renders names for the keys
K reports. The proof still creates and steps three Sim histories in
Rust. K compares their hashes and selects all used keys in slot order.
The standalone Delivery check links its own base without these calls.

## Resource digests

The [hash plan](hash_plan.lsrk) selects the operation for each registered
resource. Pass whether the slot is sealed content, whether its debug
rehash fault is active, whether this is a cached hash, whether the cell
has a memo, whether a paged callback exists, and the memo word. Zero
refuses a missing seal. Actions 1 and 2 return a digest without a borrow.
Action 3 requests the typed page hash. If the page value is absent,
ask again with paged false. Action 4 requests the canonical encoded
value including its presence byte. Hash that slice with gc_resource_digest.
Only that action supplies a byte count to gc_resource_hash_finish.
Honor the returned validity, byte charge and publication bit. Rust
supplies the registered serializer or paged callback and the storage
for the memo, and posts charges to the original work counters.

## Resource checkpoint metadata

Use [gc_resource_capture_digest](restore.lsrk) on each slot when
retaining a reference. It drops ordinary cached digests and preserves
both the presence bit and value of a sealed digest. Keep the captured
reference and current reference live during gc_resource_restore_list.
For each slot supply five u64 words in this order.

1. Current identity, with zero for an empty slot.
2. Captured identity, in the same namespace.
3. Content bit.
4. Captured digest presence.
5. Captured digest, or zero when absent.

The function compacts the loan in place. A partial input row returns
u32 max and leaves the loan untouched. Otherwise the result counts
ordered four-word writes. Each names a slot, its revision and the new
digest presence and value. Install that slot's captured reference and
retain the displaced one, even for an empty slot. Do not drop these
references until all parts of the history have been installed. The
debug skip flag suppresses content restoration only. The planner never
dereferences a token or owns the typed resource.

## Test dependency on Pages

The [map replay](oracle/maps) uses the group at [pages/join](../pages/join)
with the shared text and digest functions. Only the map test driver needs
these sources. They are not repeated in the World production manifest.
The observer in the miri.rs map fixture records each original operation
as it happens. The K test holds forks in the same pool and compares every
returned option, count and iterated pair as well as hashes at clone and
release. A final count checks that all issued pages were freed.

## Registered staged writes

The runtime adapter creates one [GcStageDirectory](column_owner.lsrk)
per immutable schema on first lookup. Each arena entry holds the saved
id, physical slot and game writer flag together. Insertion checks order,
uniqueness and the reserved slot before publishing the entry. A failed
lookup leaves the directory intact. The host drops the session with
the schema. The separate packed comparison calls
[gc_staging_column](columns.lsrk) with a directory of saved
column ids in strictly increasing order. Each record holds three u64
words, the id, the physical slot and the writer. The writer is 1 for
a game and 0 for the engine. An accepted row returns its physical u32
slot. The sentinel u32 max covers a missing id, an engine column and a
malformed row. Resolve the slot before checking the entity ordinal.
The typed Rust store still validates and decodes registered rows. The
separate Transform specialization above owns all of those steps in K.

## First writes and replacement

Each registered slot holds one [stamp](writes.lsrk). Publish its
revision and optional digest together. gc_resource_touch takes the
guard's written bit and the strong and weak reference counts. Status
zero reuses a unique value. One requests the next Store revision.
Two also requests a clone after publication. Three refuses a missing
owner or an uncompleted copy on a repeated access. Retain the guard
bit across an unwind so a failed copy cannot grant mutable access to
an aliased object.

After swapping a payload, call gc_resource_exchange. A pending stamp
requests early release for the fault control. Resume with the old
slot empty only if the release returns. Publish a ready stamp before
releasing any held old payload. Rust still performs RefCell borrows,
dynamic type checks, registered callbacks, Rc retention and unwinding.
The K replay checks mark comparisons, copy decisions and the digest
and revision visible at release in the Rust trace.

## Binding a registered resource

Supply the validated physical slot and stable resource id to
[gc_resource_binding](directory.lsrk). The content loan holds sealed
slot numbers. The paged loan holds ids in registration order. Keep
the sealed flag and the first matching operation ordinal with
the typed slot. The u32 maximum means there is no paged callback.
Both loans end after construction.

[GcResourceLists](list_owner.lsrk) keeps each list id and u32 base
in a K arena for the world's lifetime. Lookups select the first
matching registration, even when consecutive lists have the same
base. The packed control still lends a flat table of u64 pairs. The
[Store lookup](vendor/game/store/base/listed_slot.lsrk) checks the
u32 addition. Results 4294967296 and 4294967297 distinguish a missing
list from overflow or a malformed loan. Rust still supplies the type
constants, registered names, payload operations and panic delivery.

## Owning rows in the fork test

The [test specialization](owned.lsrk) owns up to three live snapshots
of two 64-row string columns. Give gc_owned_new nine u32 words and
one or more 1,024-byte pages. Keep both loans stable and exclusive.
The replay gives four pages. Each row holds at most 15 bytes of UTF-8
plus a presence and length tag. The fixture has no empty allocation
identity check. Detaching a column clones every occupied row. Before
dropping the last reference to a Loose page, the caller must take
its rows. The last release of a Fragile page drops its remaining rows.

The recorder observes the original owning-component law in miri.rs
and a seed that appends one- and two-byte characters. The alias test
compares pointer equality while both values live. No address enters
the vectors. The K replay checks manual and automatic release counts
against all initial, cloned and inserted rows. These counters are a
private invariant. The Rust cases check actual values and sharing.
The harness runs with ordinary rustc. It does not invoke Miri or
implement the rest of the simulation, its allocator or its hash.

## EntityMap snapshots

[gc_world_liveness](liveness.lsrk) fills a u64 loan for the Pages
pruning operation. Supply one word per slot through the world's
highest allocated index. A shorter loan is refused before writing.
Zero represents absence. A live word has the generation in the low
32 bits and one in the high word. Reusing an output loan after
restoring a smaller world clears the old suffix. Consume the snapshot
before the next world mutation.

The [fixture replay](oracle/entities/replay.lsrk) joins the production
Pages owner and World. It checks every handle from the allocation
sequence, the encoded EntityMap resource and its digest, a separate
loaded map, the removal count, and the final bytes and digest. The
[whole-game replay](oracle/notes/replay.lsrk) constructs the two
entities, retains the stale key across slot reuse, and writes the
entire 640-byte save through Saves. Loading the matching frame
into fresh allocator, Tag and map storage checks the second Sim
hash independently. This is specific to the original Notes game.
The [other map cases](oracle/ergonomics) use the same Rust run.
The wide map lends 43,000 zeroed u64 words to Pages. An append-only
array of 2,003 u64 values preserves all payloads through the fork's
last read. The fixture checks the single changed key, both digests
before and after compaction and every retained entry. A second
world starts at 2^48 so a missing high half changes the answer.
A set needs no row root. Pages supplies the operation windows for
a failing update, a missing key's initializer and a retain predicate.
Rust still executes the real closures and catches their unwinds.

[The claim writer](oracle/claims.py) runs after the full adapter
suites and the receipt writer. It updates the World rows from the
actual file lists under rungs 2 and 3. The aggregate reader then
compares those lists to the group CSV. Focused runs leave both
published files alone.


## Comparing retained resources

Lend the two identities to [gc_resource_difference](difference.lsrk)
only while both references remain pinned. Use zero for an absent
row. Equal identities produce zero. A result of one asks for the
registered typed comparator. If only one value is present, lend at
least 13 bytes for both labels. The return value splits the output
into left and right UTF-8 strings. A short output returns two
without writing. The Rust probe normalizes identities before
recording them and checks how many times the callback runs.

## Body snapshots in the checkpoint fixture

The [Drift test](oracle/drift) places 150 bodies on the 32-column
grid. It rolls vx and vy for the 75 movers and phase for the 25
drifters using the numeric key at tick zero. The step uses the
entity key for jitter and the game/math rotation code. All twelve
frames, including the initial one, are comparison data. The [page pool](body_pages.lsrk)
lends three 64-row pages to each of four live roots. A write to a
shared page copies all 256 words before changing its directory entry.
The reader of row zero resolves the new page after the adjacent write.
Restore replaces the parent directory. The wide load copies the 150
live rows into independent contiguous storage in one page.

The observer adds twelve snapshots to the first miri.rs test. It
keeps the original assertions about hashes, load and fork lifetime.
The K comparison includes all four raw Body words per entity, tick,
entity generation and optional Drifter phase. The [hash](oracle/drift/digest.lsrk)
folds the allocator, registered arguments, Wind, pending input and
both saved columns. Each snapshot compares cached and uncached Rust
hashes. The [frame writer](oracle/drift/frame.lsrk) uses Saves to
serialize the checkpoint at tick two. It compares all 4,227 bytes of
the uncompressed frame, including the 25 separate Drifter runs.
A [second replay](oracle/drift/wide.lsrk) compares the 3,551-byte
compressed save from Sim::save, clears the source rows and phases,
and uses the Saves reader to locate and decompress its own output.
It rebuilds the 25 sparse phases and the 150 live rows in one wide
page. The two hashes cover the reloaded game and the next step.
This is a closed game with the pinned script and an unchanged Wind
resource. The [distance replay](oracle/drift/reach.lsrk) keeps a separate
Reach column for each root. An edit changes only Body. Moving
rows update Reach on the next step. A load rebuilds every row.
Narrow declares no looks, though its [first publication](oracle/drift/published.lsrk)
still advances the serial and publishes all 150 spawn breaks.
This comparison uses the Looks transaction and World allocator. The K step only
covers the fixture before the first gust and inside the turning
radius. Both the recorder and the wider suite use ordinary rustc.

## Direct Transform access

[gc_world_insert](transform.lsrk) accepts exactly ten u32 words in
translation, quaternion and scale order. Replace all ten words before
setting the presence bit. gc_world_get copies into the first ten
output words. gc_world_remove transfers the old value before clearing
that bit. The caller supplies the initialized World loan and a
disjoint row buffer. One means success. Zero means absent or stale.
The host maps a stale insert to a panic. Two means a wrong input
width or short output. Three refuses mutation during staging.
A failed operation leaves both loans unchanged.

For query iteration, keep the World immutable, begin at zero and pass
one past each returned index to gc_world_query. The u32 maximum ends
the scan. Use the returned handle with gc_world_get. The cursor has
no retained pointer. This specialization copies values and has no
write guard, revision clock or general query planner.

## Dense WorldPose reads

The [fallback replay](oracle/fallback) depends on Pose, Tree and the
World Copy column. It takes the first local pose and optional parent
per row, then adds one to the local y coordinate at each tick. Each
parentless read copies the ten local words. The fixture has one
depth-one edge. It requires the preceding row to have the exact
parent handle and uses Pose to compose both frames. The original
test compares both query and page-run order against the walked world.
K checks the resulting sequence, including signed zero and infinity.
Rust supplies initialization, raw local inputs and the two read paths.

For the counter cases the owner reuses two banks of 512 ten-word rows.
The live and captured banks remain distinct until all writes to that
page finish. Each page starts with y equal to three, as in the
checkpoint after two ticks. The Tree propagation decision selects an
early return or the injected full walk. This test tracks visits,
marked rows, prepared pages and copies. Parentless reads use no
derived values or presence writes. This specialization does not
retain the entire 64-page simulation in memory at once.

## Borrowing a Transform

For a shared World loan use [the guard API](transform_guard.lsrk)
and a single stack dedicated to Transform. Keep the existing guard
loans for the full lifetime of the World. A fresh stack takes one
length word plus nine u32 words per simultaneous borrow. The terms
loan needs one length word. Tickets use one u64 serial and one u64
per slot. Zero the lengths, tickets and marks before use. Keep the
ticket serial monotonic across slot reuse. Release each guard with
gc_guard_release. Resume structural access only with an empty stack.

gc_world_ref permits other readers. gc_world_get_mut refuses any
overlap on the same row. The [guarded update](transform_guard.lsrk)
uses a u64 revision followed by two u64 words per row for the last
writing ticket and revision. With compare enabled, floating-point
equality ignores the sign of zero and always treats NaNs as different.
Without compare, even an identical assignment counts as a write.
The first write under a ticket advances the revision. Repeated
writes use the same mark. A zero result means equal, one means
written, two refuses the guard, three refuses the buffer geometry
and four refuses revision overflow. This specialization has a
local clock for guarded writes. It does not update the generic
Store or support simultaneous structural edits.

## World receipt on 3214567e

The [checked-in receipt](evidence.json) covers the 03:17 UTC World
run with the adapter and scratch replay stages rerun after repairs.
Both targets approved 2,607 of 5,084 sites and retained 2,477 checks.
The group compared 30,982 events per arm across 283 three-arm tests
and rejected 1,024 seeded edits. All 98 adapter bypasses failed their
controls. Core passed 887 cases with 19 ignored. Drift passed 16.
The adapter matched six resource probes, four capability probes and
one comparison of retained resources.

The latest claims include dense checkpoint rewinds, both Drift save
forms, the distance cache and first presentation, ordinary Twins
traversal, copy attribution and the scratch histories. The five
newly replayed test paths still depend on Rust for the surrounding
simulation. See [coverage.csv](coverage.csv) for the limits.

## Dense checkpoint replay

Keep one exclusive loan for the live rows and another for the
[retained copies](dense/checkpoints.lsrk). A retained record needs
five words and the entire row loan. The caller publishes a record
by incrementing its count after gc_twin_hold succeeds. Use the same
geometry on restore. This fixture keeps all captures until the run
ends. It rewinds at tick 450 and compares fifty repeated hashes to
the first pass and the ordinary Rust simulation. The shorter fixture
rewinds at tick six. K runs through the save tick with its state
intact. Rust still owns the wire round trip in this comparison.

## Generated staging inputs

The [native comparison](oracle/generated/rows.rs) seeds 16,384
batches of 32 slots. Each batch tries 64 byte strings against
the unmodified Rust staging owner and the K status and staging
operations. Unknown columns, short values, trailing input and
duplicate entries are distinct. On commit it checks all 32 handles
and compares every present Transform as ten stored bit patterns.
The input carries the original bits including any NaN payload.
No floating-point calculation creates the compared NaNs. Each
batch despawns the entities and releases the K pose breaks.
These native checks are separate from the three-arm counts.

The [dense save replay](oracle/checkpoints/wire.lsrk) builds
the six column descriptions, allocator, presence spans and
typed rows from K's live twins. It uses the joined Saves writer
and Delivery codec for the plain and compressed variants. Both
targets compare every byte with Rust at the midpoint and end of
each history. The [reload driver](oracle/checkpoints/load.lsrk) uses the Saves
parser, the Store run checks and a fresh row loan to resume
from each captured byte stream. It decodes Transform before
Spin so x selects the correct entry of the shared spin table.
It verifies the first recovered hash before stepping through
the ordinary suffix. The checkpoint replay checks repeated
ticks independently.

The [generated comparison](oracle/checkpoints/generate.rs)
varies the arguments, generation, Heat, Count and pose of a
single-row game. It changes storage tags, header fields, run
boundaries and lengths and tries missing and extra bytes.
It compares admission and recovered hashes with Rust Sim::load.
This driver knows the exact game, column order, constant pose
fields and Step formula. It does not expose a general loader
or compare public diagnostic text.

## Scratch mismatch display

The [message writer](scratch_text.lsrk) formats ScratchMismatch
in chunks. Lend 128 bytes and start at index zero with scalar
0xfffffffe. Action 1 requests the first scalar of the indicated
name. Action 2 requests another. Send 0xffffffff at name end.
Action 0 completes the message. Action 3 refuses an invalid
cursor, scalar or short loan. Forward each completed chunk to
the formatter. The [oracle](oracle/diagnostics/message.rs)
compares the real debug-build ScratchMismatch for every valid
Unicode scalar. The high-level replay includes empty names,
multiple names, control characters and the maximum tick.

## Emission admission

The [planner](emission.lsrk) checks messages, cues and pose breaks
against the store's read-only state before calling the registered
cue lookup. A writable cue asks for its declaration once. Reply
with 1 for an unknown cue or 2 for a registered cue. Actions 2
and 3 request message and cue charges. Action 4 allows a break.
Actions 5 and 6 supply a refusal message within a 128-byte loan.
The caller inserts the borrowed cue name at the indicated split,
without copying it through the fixed buffer. The adapter passes
admitted payloads to the registered Data encoder and outbox.

## Three scratch histories

The [closed games](oracle/proof/games.lsrk) replay the scratch proof
for Example and Delay. Each kept game retains its own payloads between
calls. The opened game retains the derived row. Loading rebuilds it
from the default Transform. Each temporary game starts with fresh
scratch. The driver consumes the tick budget, steps the three games,
encodes Total and computes the three simulation hashes. Recorded
hashes are only read for comparison. The runtime adapter still asks
Sim to open, load and step arbitrary registered games.

## Resource refusals

The [reason writer](resource_text.lsrk) formats the public access
errors after gc_resource_open denies a guard. Supply the returned
status, whether the caller needs a writer, and 128 bytes. Insert the
type name at the split for missing, borrowed and read-only resources.
Immutable content uses its registered name. A zero length refuses
an inconsistent request before touching the buffer. The runtime
adapter retains Rust's panic payload type and forwards the text.

When gs_listed_slot reports an absent list, gc_resource_unlisted
formats the complete registration hint. Pass the type name plus
128 bytes of output space. The delivery flag omits the type name.
The [observer](oracle/resource_text/observe.rs) tries both read
methods, mutable access and insertion. A fifth case passes the
empty release name directly to Store. Each K call first gets a
loan one byte too short and then an exact fit.

The [restore replay](oracle/scratch_restore/replay.lsrk) uses the same
Example steps for the two original games and the loaded game. It
creates the engine column shapes and the Total resource, writes the
whole save through gc_saves_write and compares every byte. It reads
its own frame through gc_saves_parse and resumes a fresh set of
scratch slots. After the eight forward ticks the first game resets
Total to its checkpoint, advances the scratch epoch and repeats the
same ticks. Only the observations come from the Rust recording.

## Edits, rebuilds and escaping callbacks

The [boundary replay](oracle/scratch_edges/replay.lsrk) uses History's
tick, restore, edit and rebuild operations. It runs both edit rounds
directly, after load and after restore. A load rebuilds Cache before
the first edit. The restore keeps the captured derived state and
begins a new scratch epoch. Every path checks the callback's actual
buffer length, the written Total, the rebuilt Cache value and a
complete save. An escaping callback must return the scratch ticket
without committing the epoch and leave the simulation poisoned.
A subsequent step must report Poisoned and complete zero ticks.
The separate [retry replay](oracle/callbacks/replay.lsrk) covers
unwinding caught inside an edit.
After each caught panic the next tick borrows a Buffer alongside the
returned Panics slot. The trace compares its lengths before and after
the push, the new value and the change in the clear counter.

## Whole-game results of staging

The [frame replay](oracle/stage_frames/replay.lsrk) continues the
same World loan across transactions. At the six calls to Sim::hash
in the original tests it folds generations, liveness and the ten
canonical Transform words in K. The initial game has a unit
argument, empty mail and no resources. After a successful commit
it compares with both the actual staged hash and a second world
built with ordinary spawns. The two saves bracketing the dropped
staging are written with Saves and checked byte for byte. The
original Rust tests also run independently against the adapter.

## Anchor hashes

The [digest replay](oracle/anchors/replay.lsrk) runs the held write
through the same guard stack as the conflict tests. A second game
retains a checkpoint, despawns row two and inserts Anchor(9) in
the reused slot. It restores the allocator and the saved column
together. Each comparison checks the full game digest against both
the cached and uncached Rust results. Loose and Fragile are derived
and absent from this fold. The owning-row replay checks their
contents, allocation identities and release separately. The Drift
case above exercises the same digest functions for a different game.

## Required components

[Required Transform reads and writes](require.lsrk) use the ordinary
World guards. Successful loans keep their tickets. A conflicting
access preserves the borrow error. Only absence writes a diagnostic.
The [formatter](missing.lsrk) needs the type name length plus 64
bytes of scratch. Too little space leaves the destination unchanged.
The native adapter asks Store for the typed loan. On a miss it
calls World::alive. That method probes the allocator once through
Store::at. The [Store matcher](vendor/game/store/store/allocator.lsrk)
checks occupancy and compares the requested generation with the
row. K then formats the error. Rust unwinds with the returned
string. The release Wasm host keeps its numeric error path.
The [replay](oracle/missing/replay.lsrk) compares fourteen messages,
including a vacant slot at generation zero, a recycled index, a
generation differing only in its top bit and the maximum handle.

## The ignored scratch assertion

The [isolated check](oracle/attribution/record.sh) runs the ignored
scratch test explicitly after the ordinary run. It fails on the
pinned Rust tree. The assertion asks for Leaking alone. The actual
API returns Buffer and Leaking in that order. K reruns Example with
retained and fresh scratch, finds the first mismatch at tick one,
collects both names and compares the entire diagnostic. The other
[proof replay](oracle/proof/games.lsrk) compares all three histories
separately. Replaying the ignored input leaves its assertion failing.

## Ordinary traversal and Shown

[Twins by row](dense/ordinary.lsrk) iterates the two matching
component sets directly and selects the Heat ordinal by counting
live rows. It shares the row geometry and hash with the dense game.
[The observer](oracle/ordinary/record.rs) compares both Rust games
at ticks 0, 1, 2, 36, 37 and 38. For each Count it records the
entity, generation, Shown value and optional previous value.
K keeps three words per index and writes five per publication.
A new generation or an unchanged value has no previous look.
Both K traversals replay the published rows. The caller lends
buffers for retained and published rows to keep the Wasm stack
within 64 KiB. Generic settings and drawing stay with the host.

## Whole-column page refusals

Call [gc_page_reason](page_reason.lsrk) with the conflicting live
write guard. A single row owns a borrow and a whole column owns a
query. Lend the component name, the writer and reader locations,
and a separate destination. Allow 87 bytes plus the three input
lengths for a row or 86 plus those lengths for a query. The return
value is the number of bytes written. A stale ticket, a read guard
or insufficient space returns zero before the first write.

The [observer](oracle/guards/observe.py) keeps the Anchor assertion
and records its full message. A second case holds a mutable query
through the read. The recorder replaces its temporary file path
with miri.rs and keeps the original line and column numbers in
the instrumented source. The [comparison](oracle/page_reason/replay.lsrk)
checks both refusals and releases each guard before trying the
same ticket again. The Rust host catches the unwind.

## Tick unwind in Twins

A failed write leaves a poisoned watch on the affected game.
[gc_twin_read and gc_twin_reason](dense/digest.lsrk) use that watch
to refuse a hash and name the tick. The diagnostic occupies 180
bytes. A shorter loan or a clean read returns zero without writing.
The [observer](oracle/interrupt/observe.py) keeps the Rust comparisons
of both refusal strings and the hash of the checkpoint taken before
the panic. The [replay](oracle/interrupt/replay.lsrk) runs with
both ordinary and dense writes, checks the entire message and
still opens the separate checkpoint. Rust catches the actual panic.

## The Twins order control

The [recorder](oracle/permuted/observe.py) keeps the original
first_order_dependence call. It observes both writes to Count
and Heat together with Step, then the new translation and all
four rotation words of each Transform. Each fold includes both
queries in visit order. The full layout visits 848 Count rows
and 989 Transform rows per tick. The small layout visits 9 and 11.

The [replay](oracle/permuted/replay.lsrk) uses the Store query
comparison on matching slots. It runs the whole four-tick script
in ordinary order and then in the seeded order. Both games start
from the same layout. The ordered observations must differ while
the per-tick simulation hashes must agree. Rust checks the two
saves directly. The three-arm test runs the small shape. Native
and Wasm also run the original five seeds on the 1,600-slot input.

## Transactions with fixed-width game columns

Use [gc_fixed_open](fixed_rows.lsrk) with one World and one
zeroed companion buffer. Keep the two loans exclusive together.
For capacity C and S physical slots, the companion needs
C × (1 + 6 × S) u32 words. Each live row starts with its
generation. Each slot has a width and two payload words.
A second bank holds pending cells indexed by batch ordinal.
Transform still has its own ten words in the World. The companion
stores inline values only. Clearing a pending width releases a cell.

Keep the [saved column triples](columns.lsrk) and physical width
directory stable for the transaction. Width 1 selects a boolean,
4 a u32 and 8 a u64. Use zero for unhandled slots. A valid Transform
id uses the existing Transform reader. gc_fixed_stage checks the
writer before the ordinal and the duplicate before the bytes.
Status 7 is an invalid boolean. Status 8 means unsupported layout
or insufficient companion space. The [formatter](fixed_rows.lsrk)
writes the DecodeError message or ordinal panic into 64 bytes.
A column refusal carries the id. Use gc_staging_cancel to drop
the pending batch. The next open clears its presence words.

Publish through gc_fixed_commit. Each new row replaces the previous
generation and every slot, even one left absent. Read the resulting
low and high words with gc_fixed_get. The return value is the
width. Zero leaves the destination alone. The fixture uses slots
5, 6 and 7 for Wind, Weight and Stable. Slots, names and writer
bits come from the Rust registration. [The recorder](oracle/fixed_rows/record.rs)
exercises cancellation, out-of-order writes, duplicate refusal,
slot reuse and publication beside Transform. The [generated check](oracle/fixed_rows/generated.rs)
compares all three scalar types to the unmodified crate. Rust still
owns the generic live adapter and arbitrary game codecs.

### Recursive scratch loans

A recursive request leaves the original loan intact. The native
adapter passes the displayed type name to gc_scratch_busy. The
formatter needs 57 bytes plus the name and writes nothing on a
short loan. These names are literal. The mismatch list above uses
Rust Debug escapes. Release Wasm retains the E0460 refusal channel.
[The observer](oracle/diagnostics/recursive.rs) catches a second
request for each of three types, continues using the original
buffer and checks that the next loan sees both writes. The
[adapter control](../oracle/adapter/bypass.rs) compares each panic
with the byte string obtained from the unmodified crate.

### Pending pose breaks

Ordinary spawns, staging commits, parent changes and teleports
append to the same queue. [gc_pending_break_span](break_pages.lsrk)
accepts a u64 offset and the number still to append. It gives the
page, slot, count on that page and the next offset. A nonempty
request gets zero count if its final offset would overflow.

Each [GcBreakPage](break_owner.lsrk) owns an arena for 256
[GcEntity](../types.lsrk) rows. The [native adapter](../oracle/adapter/breaks.rs)
keeps the session directory and the u64 cursor between calls.
The generated host API constructs and drops each page. The K
owner refuses an append past the last slot. Its take method
retains a readable prefix for one exclusive loan. Further appends
reuse the arena and discard even an unread suffix. A second take
returns zero. Reads before take, past the prefix or into a short
buffer fail without writing. Tree filters dead generations and
determines unique roots.

The [packed ABI](pending_breaks.lsrk) also runs in a separate
control executable. The first u64 counts active requests. Each
subsequent word stores the index below the generation. Request
the backing length from gc_pending_break_words before each run.
Preserve the prefix on growth. A failed push leaves every word
unchanged. Hold the loan exclusively after gc_pending_break_take
while reading its prefix through gc_pending_break_entity.
[The replay](oracle/pending_breaks/replay.lsrk) compares every
queued handle with the bounded World owner and checks the six
flat-world presentations from the original Rust game.

The [packed](oracle/break_pages/replay.lsrk) and
[arena](oracle/break_pages/owner_replay.lsrk) comparisons check
1,032 returned handles over six drains, including an empty
drain and one stopped after its first row. The largest batch
spans three pages. The [offset tests](oracle/break_pages/limits.lsrk)
cross 2^32 requests, 2^32 pages and the u64 end. They exercise
the arithmetic without allocating all preceding pages.

### Missing capabilities

Both search modes finish with action zero after an unsuccessful
comparison walk. Pass the original type path to
gc_world_capability_missing. The output requires 70 bytes plus
the type name. A short loan returns zero and remains untouched.
The [recorded reasons](oracle/capabilities/capability_reasons.txt)
come from the original World using the same Rust module name
as the adapter. The K replay compares every refusal as it occurs,
after checking the access mode and sequence of as_any calls.

## Owned strings in staging

[gc_strings_open](text_rows.lsrk) uses the fixed-width companion
plus one final u32 for the byte cursor. Keep this companion and
the byte heap with their World across transactions. Supply a
separate scratch loan large enough for the live bytes at open.
The opening pass copies live strings in entity and column order,
skipping retired generations. It updates offsets only after the
copy and the batch reservation succeed. This recovers space from
canceled batches and despawned rows on the next successful open.

Use tag 9 in the width directory for a String. A present cell
holds its tag, offset and byte count. The tag distinguishes an
empty value from an absent column. gc_strings_stage accepts
fixed-width rows and Transform in the same batch. For a String it
reads a little-endian u32 length, validates that exact UTF-8 span
and checks for a suffix. Only then does it copy the payload and
publish the pending tag. The input can go away immediately.

Status 9 means an invalid declared length. Status 10 means invalid
UTF-8. gc_strings_reason writes the full message into a 64-byte
loan. Status 11 is a storage request internal to K. Preserve the
heap prefix up to the returned cursor, provide space after it for
the declared bytes and retry the same row. The original slot stays
free on refusal. gc_fixed_commit and gc_staging_cancel have the
same contracts as above. gc_strings_get copies the live UTF-8 and
returns its size, or GD_NONE for an absent value or short loan.

The [recorder](oracle/text_rows/record.rs) stages Note and Score
in the same batch. The [generated comparison](oracle/text_rows/generated.rs)
calls the original Staging API on each input, including random
Unicode, invalid sequences, duplicates and suffixes. The
[compaction test](oracle/text_rows/limits.lsrk) retains two rows
while canceling and then replacing the one between them. The
runtime adapter still calls Rust for arbitrary typed rows.

## Batch ordinal errors

[gc_staging_bounds](ordinals.lsrk) checks a handle request
directly. For a row, resolve the saved game column first.
An engine or unknown column still returns Unstaged::Column even
for an invalid ordinal. The adapter passes the count from the
original reservation. A valid ordinal returns zero and leaves
the text loan untouched. A refusal needs a 72-byte buffer.
GD_NONE signals insufficient space.

The [Rust observer](oracle/ordinals/observe.rs) catches each
panic and retries in the same batch. The handle error owns a
String containing the batch length and ordinal. The row error
uses a static str. The bridge retains one copy of that fixed K
message for the lifetime of the program. Both paths preserve
the panic payload type. The host still performs the unwind.

## Retained String resources

[The String specialization](string_resources.lsrk) uses the same
generation, capture, restore and guard functions as the Counter
pool. Dedicate one pool, byte heap and set of guard tickets to each
resource. Keep the loans alive while any version is held. Each
three-word pool row stores a reference count, generation and packed
span. The high 32 bits of the span give the start in the byte heap.
The low 32 bits give the UTF-8 byte length. An empty String has a
live version and a zero length. Absence has no version.

Pass ticket zero to gc_string_resource_put for insertion. A write
through a guard uses its current nonzero ticket. The function
validates UTF-8 and gathers the retained bytes in row order before
changing a reference count. A shared current version stays pinned
for other owners. An exclusive current version gives up its bytes.
The new value goes after the retained prefix. A new version needs
a vacant pool row for publication. The first write through a guard
detaches a shared version. A later write uses the same slot and
revision. No caller keeps a raw pointer into the compacted heap.

Size the scratch loan for the retained prefix. A short heap, scratch
loan or version pool refuses the change and leaves the original
owners in place. Grow the backing while preserving its contents and
retry. The encoder writes a presence byte followed, when set, by a
four-byte little-endian length and the payload. Zero means no bytes
were written. A cache miss needs this much scratch for the digest.
The [observer](oracle/string_resources/record.rs) keeps two independent
checkpoints and compares every encoding and digest after replacement,
write and restore. The [native sample](oracle/string_resources/sample.rs)
compares both accepted and refused UTF-8 inputs to the Rust codec.
This specialization is separate from the generic runtime bridge.

## Pose revision publication

[GcPoseCursor](propagation.lsrk) belongs to one World. Call
gc_world_begin_pose with the current store revision before handing
the World and cursor.published to hierarchy propagation. Finish
once with the outcome. A failed call discards the pending revision.
A successful call publishes the sampled revision even when writing
the computed poses changed the store. A checkpoint restore or a
derived-column rebuild uses gc_world_adopt_pose after the columns
are ready. A second start or adoption while running fails without
changing the cursor.

The [adapter](../oracle/adapter/propagation.rs) catches an unwind
to release the cursor and resumes the same panic. The hierarchy
code still owns traversal and composition. The [observer](oracle/propagation/observe.rs)
runs against the unmodified crate and a copy that logs the private
revisions. Of 20 propagation calls, seven changed the store revision
during the step. The trace also covers three rebuilds and three
checkpoint restores. Failed, nested and stale acknowledgements
have separate K controls.

## Stage a row once per column

The [admission bitset](staging_keys.lsrk) uses one bit per
ordinal in each column reached by a staging. Start each column
with an empty loan. After the column and ordinal checks, call
gc_stage_admit before the reader. A duplicate returns the text
of the Invalid reason at offset zero. A zero word count with no
reason means the caller supplied an invalid ordinal, bitset or
diagnostic buffer. Extend the bitset to the requested word count
with zeroes before lending it back. The limit is the batch size
rounded up to a whole word.

Keep the staging exclusive until gc_stage_finish receives the
reader's result. It sets the bit only on success. A decoder error
or panic leaves the row available for retry. Commit and cancel
both release the bitsets. The [adapter](../oracle/adapter/staging_keys.rs)
uses the selected physical slot in a generated session.
Each [GcStageKeys](stage_owner.lsrk) owns a growable arena of
u64 words for one physical column. Admission grows it only as far
as the requested word. The owner lends a single copied word at
ordinal k modulo 64 to the same packed admission and completion
functions. It writes the resulting word back after completion.
The [owner replay](oracle/staging_keys/owner_replay.lsrk) and
the separate packed control use the same Rust observations.

Store retains the typed payload
and checks its own table when it receives a fresh key. Duplicates
never reach its decoder. Readers for arbitrary game types and the
general move into Store still run in Rust.

The [Rust observer](oracle/staging_keys/observe.rs) submits 704
requests in two batches of 267. The first is cancelled and the
second committed. Both columns see truncated, valid and duplicate
writes on both sides of word boundaries. The native adapter also
checks the complete public error string and committed values.

## Scratch epoch exhaustion

[gc_scratch_epoch](epochs.lsrk) advances the same scratch metadata
used by the clear and loan operations. Give it 24 bytes for a
diagnostic. Zero means success. At the final epoch the call writes
the reason and returns its length without changing the owner. The
adapter raises an owned String, matching the payload of Rust's
checked increment. A malformed owner, a live loan or an undersized
diagnostic loan on exhaustion returns u32 max.

The [private observer](oracle/epochs/observe.rs) sets the starting
epoch in a temporary copy of the scratch module. Each of seven
starts has three calls. The six exhausted calls retain the
maximum value. Only the private comparison and omission probe
get the test accessor. Neither stock Cargo suite sees it.

## Retry after a resource clone panics

[gc_resource_write_claim](clone_failure.lsrk) checks uniqueness
on each mutable dereference. The adapter publishes the returned
guard state and marks the slot before calling a game's Clone
implementation. If that callback panics, the guard stays written
and the slot keeps its original shared value. A second request
while still shared returns the diagnostic. The adapter raises an
owned String as Rust's Option::expect does. If the last other
owner drops, a written guard can use its now exclusive value.

The [fixture](oracle/clone_failure/observe.rs) holds a checkpoint
through a failing clone and two retries. A new guard copies once
and makes three writes. Opening the checkpoint still yields the
original value. The comparison records values, clone counts and
both panic payload types over three rounds. Rust supplies the
opaque allocation, Clone callback and unwind.

## Resource presence and encoding

[GcResourceCell](cells.lsrk) owns the presence byte, revision
and cached digest of a physical slot. A zero presence byte is an
absent value. The digest of that one-byte encoding may itself be
cached. A present resource starts with byte one, followed by its
typed encoding. The adapter borrows the underlying cell on each
read to preserve borrow errors, even when it needs only the tag.
A restore installs the tag and any seal together. The host still
keeps the typed reference and calls the resource's encoder.

[GcResourceCells](cell_owner.lsrk) keeps those records in a K arena.
The host holds a shared session handle plus a physical ordinal per
slot. A read projects the revision, known bit, digest and tag in
that order. The projection is temporary. The packed comparison uses
the same transitions on an explicitly lent record.

Call gc_cell_swap after swapping the payload. On a normal write
it publishes the new revision and clears the cache. For the seeded
early destructor it publishes only the new presence byte and asks
for release. If release returns, repeat with first=false to finish
invalidation. The early destructor can unwind before that point.
The [control](oracle/cells/limits.lsrk) checks both states.

The [fixture](oracle/cells/observe.rs) runs 96 requests including
a stored zero, u32 max, mutable writes and restores to a retained
checkpoint and an empty one. The [private probe](oracle/cells/probe.rs)
calls the original presence test, encoder and hash methods. Its
adapter copy calls the replacements. The byte and digest replay
uses a single u32 resource. Arbitrary resource encoders remain
host callbacks.

## Content seals

[gc_seal_claim](seals.lsrk) accepts operation 0 for an insert,
1 for an ordinary decoded value and 2 for a digest read. A successful
read returns the stored digest, including zero. The first two calls
succeed only on ordinary slots. Give the check 128 bytes for its
diagnostic. Status 1 requests a static string. Status 2 requests
an owned String. For status 3, insert the registered resource name
at the split point. Release Wasm retains the E0498 callback. Status
4 reports an invalid operation or too little space for a refusal.

The [probe](oracle/seals/probe.rs) uses an ordinary resource, a
computed resource and two deliberately inconsistent setups in
private copies. One setup removes the digest. The other removes
the callback. Neither is a public setup path. The probe checks the
post-call value, the digest or the panic payload and its exact text.
The [K replay](oracle/seals/replay.lsrk) computes the content digest
from a single byte. It hashes the presence byte too for an ordinary
resource. The live adapter keeps the opaque codec and unwinding.

### Scratch storage limits

The [limits test](oracle/scratch/limits.lsrk) uses two more instances
of the same owner body. The first uses a 16-byte arena and begins two
tickets below exhaustion. An append past that capacity must leave
the first loan live and the last ticket available. The final loan can
then complete. The next request must refuse before charging a clear.
The second instance passes the first unrepresentable type count
to the size calculation. This exercises the zero-length refusal
without allocating hundreds of millions of entries.

### Fixed-vector fault checks

The World check first runs each unchanged test or Wasm comparison.
Its 58 fault runs then use oracle/sweep.py. The inputs following
`--` are the joined K containing all of the code under test and
its fixed vectors, plus the observer scripts and any external vector
files. The receipt also identifies the sweep script, caller, compiler
pin and digests of the compiler and checker. Only completed refusal
lists from successful runs are saved. The World output directory
holds a copy in sweeps/. A repeated invocation can verify a matching
copy under LASER_CACHE_DIR/core-world-sweeps. Any new inputs select
a fresh run. Invalid receipts fail the check. Set GC_WORLD_RESWEEP=1
to repeat every fault run when freezing a result.

## Detached typed rows

The shared [batch bridge](../shared/stagebatch.lsrk) combines the
World column lookup, the [row reader](../shared/rowread.lsrk)
and Store's [journal](../shared/detached.lsrk). It operates on
already reserved entity addresses. See [the ownership rules](../EXPORTS.md#typed-staging-and-store-page-install).
The aggregate harness checks this combination separately from the
group adapter. The Rust runtime still moves arbitrary typed rows.

The [World transaction](../shared/worldbatch.lsrk) now drives
the batch bridge from the allocator in this group. A focused
driver starts with 61 live entities and two free indices.
It checks both generations, a page transition, a cancelled batch,
commit order and the full row readback. The comparison runs in
the aggregate check. Custom game decoders and the live Rust
entity store still depend on the adapter.

## Retained resource edits

The aggregate [resource editor](../shared/resourceedit.lsrk)
combines the World guard and first-write rules, K-owned payloads
and History captures. Its comparison uses original Table, Blob and
Seen declarations, checkpoint restoration, raw float bits and
canonical encodings. It covers element assignment in fixed-length
values. Arbitrary games still supply their own resource behavior.

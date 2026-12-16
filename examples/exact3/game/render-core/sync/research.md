# Seat transitions and marked pages

The original drop guard and the K completion action agree on the
commit path and rollback with and without previous seat content.
Each marked page oracle records the ordered ranges and the action
for break indices before, inside and past that page. The first
borrow check caught an attempt to read producer and record IDs in
the argument list after the edit loan started. Copying the two IDs
before the call resolves it, without duplicating any owner.

## Earlier marked page timing

Each digest covers 16,384 pages of 512 rows with four bit patterns.
Across 21 rotating triples after three warmups, K took 33.38%
longer than the original Rust loop (bootstrap 95% interval 33.16%
to 72.55% longer). Compared with Rust producing the identical
packed buffer K took 0.31% longer (0.22% to 49.57% longer).
The original calls the consumer immediately. Both packed loops
use an additional 1,024 bytes of stack for up to 256 ranges and a
second traversal. No loop allocates heap memory. Do not adopt.
Profile dense and sparse pages separately with consumers attached.

## RFC candidate for iterator fusion

Investigate an inlinable iterator for maximal set-bit runs across
words. Require the same range order, no allocation and no escaped
page borrow. Compare a K consumer fused into the scan against the
Rust closure and the packed protocol on both targets. Astra 6.3,
Fable and Neon were left open under the lane rules.

## Sync lane baseline and marked rows

On the current pin the 21 triples in paired.csv agree on every digest.
The paired median overhead is 31.56% (95% bootstrap interval 27.88 to
36.46%) against immediate Rust consumption and -0.27% (-2.12 to 2.62%)
against the same packed buffer in Rust. The second interval crosses zero.
The page comparison measures neither the new singletons nor the callbacks.
Singletons borrow a 64-word stack buffer (256 bytes) with no heap allocation.
The Rust reference extracts the actual sparse loop and the break cursor
from renderer/world.rs. The extra 100 cases include present and absent
high bits, adjacent breaks, the final u32 boundary and restart runs.

## Session

The native owner uses the shared seat and pass contracts unchanged.
The lease packs a one-based storage index and a generation in u64.
The host keeps the RAII guard and the Seat fields borrowed by frame
and post. K allocates and reuses seat slots, rejects duplicate active
views and stale leases, and restores the last serial on unwind with
visibility off. A pixel-only seat acquires its first lease on read.
The live post and layer callbacks stay in Rust. K owns installation,
including duplicate post refusal and the sticky mip choice.

The native session has no Wasm ABI. Test the same helpers on local
arenas on Wasm, Pilot and both native arms. The linked Rust overlay
exercises the persistent generated API. The producer's callback can
panic while the Rust guard holds a K lease. No K call is active then.

## Logical poses and notifications

RcSyncSession holds two logical pose planes and separate free-linked user
rows. New subscriptions initialize from the latest endpoint. Removing a
user does not drop a pending movement. K retains a separate owner in an
ordered queue and releases its claim when the matching producer and scope
drain. Owner comparisons use the exact game/core/shared/owner.lsrk copy
and the lead's matching instance and payload modules. Repeated entity
indices with distinct generations and unequal byte prefixes exercise
both branches. The reference extracts the extra list update and moved
insertion from the pinned methods. The seeded sequence checks 128 edits,
18 emitted owners, and that the key pool drains completely.

Native and both portable builds share the operations on arenas.
Only native hosts have the generated persistent session interface. The
adapter reconstructs a Rust Owner on delivery to Changes, including
allocating an Rc for instance bytes. This can cost more than retaining
an existing Rc. The game/core interner scans its cell table and compacts
on final release. The ordered queue shifts a suffix on insertion. No
large-instance performance claim follows from the marked-page timing.
The first sweep deleted an arena push while the loop depended on that
arena growing. I stopped that runaway mutant, changed the loop to a
bounded range and repeated the sweep. The aborted pass earns no credit.

## Ordered look keys and publication

Each known set uses one sorted prefix of entity keys and another of
instance keys. The first compares index, generation and look. The second
uses the shared RcInstanceLook comparator on namespace, index and full
bytes before look. Removal releases the claim and shifts successors.
The arena keeps spare space. Inserting into a full sorted table has a
linear shift cost. A synthetic read of a stale claim and equal-look
entities with different generations killed two initial survivors.

The Rust adapter reconstructs a typed snapshot for a borrowed look
iterator. The snapshot lasts for that loan only. The restart and panic guards move
the whole K owner to preserve the old keys, without retaining pointers
into its arenas. World rotation consumes the last tick and lifetime.
The page watermark changes before the producer reads and the new
serial and tick publish only after the look callback returns. The host
mirrors clock fields needed by the rest of the renderer.

The renderer, logical poses and independent known sets each use an
instance of the same native owner. This is additional allocation and
keeps Rust in charge of tying their lifetimes together. The lane does
not claim a fully K-owned Renderer. There is no new local external
dependency. The K ordered prefixes, linked user free list, binary
search, payload claims and queue compaction replace uses of Rust Vec
and OrderedSet. No GPU or component handle is manufactured in K.

## Initial verification on compiler 3214567e

The portable group verified 22 functions with 32 of 46 sites approved
and 14 residual on each target. The arena operations verified 42 with
172 of 284 sites approved and 112 residual on each target. The production
join approved 2,245 of 3,010 sites on each target. The remaining 765
sites retain checks. Neither an entry precondition nor a Rust callback
is proved by these counts.

The differential compares 964 portable vectors plus 146 membership
and movement observations. The 14 portable and 10 owner-helper tests
ran on native optimized, ASan/UBSan, Pilot and Wasm. The native binding
probe rejected all 25 method bypasses. The Rust suites caught disabled
calls for 28 portable exports and 24 native methods. Remaining key
capacity is the diagnostic exercised only by the direct probe. The
full integration inputs stay in Rust. The vectors cover extracted
transitions and operations, not a serialization of every host call.

The 34 directed faults were refused. Bounded sweeps on 13 K files
refused 509 of 517 trials. The eight equivalent survivors are listed
in mutation-survivors.tsv. No final trial timed out. The native owner
uses the binding probe and the remaining files use the Wasm suffix
from the actual test run. The group verifies hashes of inputs including
the compiler revision, vendor assembly, test suffix and scripts. An
early owner pass had two timeouts. I reran after bounding pose growth,
separating the high-bit index and strengthening probes. Only the final
trials count.

The first full manifest check failed at
`AssertionError: game/render-core/src/faults.rs`. See NOTES.md for the
lead's aggregate audit changes. An intermediate build failed with
`error[E0308]: mismatched types` at rc_sync_commit, which borrows
the large clock record. Passing a reference fixed the overlay. A
slice literal as a receiver gave `[LSR0107] unsupported call target in K`.
Binding the slice first made the test portable. The open callback,
page loan and owner target limits are recorded in the lane BLOCKERS.md.

## Update 7 follow-up on renderer.rs

The baseline after the local merge used 3214567e again. All 736 default
Rust tests passed, including the 39 assigned cases. The new RcRoutes
owner replaces the Rust route vector. It binary-searches an arena and
supplies the first row at or after the requested look. The shared slot
operations decide whether a look matches and whether registration can
proceed. The native insert checks both neighbours again before growing
or shifting the suffix. The two-row registration window is stack-only.
The generated comparison uses the pinned game-core KeyMap for one
million edits and two million reads. The private tests include one full
16-byte arena and 32 descending keys. These caught a falsely successful
failed growth and an incorrect suffix index that survived earlier tests.
The renderer remains partial because externally installed producers and
their captured state are open-ended. See repro/producer.lsrk.

## Shared registration at 2eb275736a

The merged storage adapter changes the pose directory, including the
taken-owner loan. The live registry imports the published registration
module. It admits one immutable selector row per dense slot and records
whether any producer wants logical poses or orders by pose. The bridge
publishes only after validation, and routes pose tracking through the
checked renderer and slot lookup. The generated registry test compares
one million publications and two million reads to a Rust flag and
listener model. This model checks the private interface. It is distinct
from the unmodified programs that exercise real registrations. The
fixed tests reject wrong renderers, holes, unknown fields, a full
arena and a failed registration that would incorrectly set the latch.
All 40 mutations were refused by the fast replay.

## Update 7 follow-up on renderer/sync.rs

The Rust adapter no longer retains a second known-key table in a OnceCell.
It converts a snapshot only for the duration of a typed loan. Replaced
the placement sort and deduplication with the same K ordered owner set,
using a single constant look id. The transfer incurs a full key copy.
Motion owns the ordered sequence visited by ProbeEveryMover, computes
the placement write request and compares all ten raw pose components
as binary32. One million generated pose pairs use the pinned Pose
PartialEq, with both zeros, infinities, NaNs and subnormals in every
component. Equal break notifications are distinct from actual changes.
Probe, placement and motion tests each ran a million observations.
The shared scope accumulator remains a Records and Geometry loan. Sim's
public advance-around hook cannot be selected at K compile time.

The slot's pose subscription is read from RcRegistry with the renderer
identity and producer index via selector 2. The joined suites passed
500 and 236 tests. All 82 observed bypasses and 12 substituted answers
failed a previously passing test. Motion refused 40 mutations.

## Registered listeners and restart order in renderer/world.rs

RcRegistry remembers a listener when a registration sets selector 2
or installs a pose order rule. The world read asks for that aggregate
by renderer identity. It no longer scans Rust registrations on every
read. Subscriptions remain an independent reason to observe changes.

RcOrder borrows the published RcLookRow declaration from types.lsrk.
K stores the identity bytes beside the input index for this pass.
The row's owner and value refer to the input position, never to a host
pointer. K sorts a permutation by entity or instance, scope, bytes and
look id, then by changed before known and finally by input position.
The last comparison makes equal changes stable. K compacts equal keys.
For breaks the same operation emits distinct entity indices directly.
The comparator uses unsigned words and lexicographic bytes. Heap descent
takes at most 32 levels for the u32 length. A parent below floor(n/2)
has a left child and a representable right child index, possibly n.
A short destination refuses before the first write. A failed arena push
aborts the host request. The next begin clears both scratch arenas.

The generator compares with exact_game_core::Owner and Rust's stable
sort and deduplication. It includes binary keys, long shared prefixes,
empty inputs in the directed checks, and u64::MAX scopes. The first
sweep let two tie mutations through at lines 35 and 36. Explicitly
checking both directions of equal-key comparisons, including the
reflexive case, closed both gaps. All 40 seeded edits then failed.

Rust retains the typed LookChange borrows, marshals keys, supplies
the destination slice and gathers the resulting row references. There
is no API to keep a borrowed component behind the RcLookRow index
through a producer callback. The native owner ABI bounds each slice
and the total arena byte address space. A larger aggregate of instance
keys could still fail even if Rust would accept it.

The first full Cargo run reported
`tick_and_sync_sorts_allocate_nothing_after_warmup ... FAILED` and
`break sorts allocated 16 times` at 1,000 entities. The fresh Rust
destination allocated once per tick. Reusing the existing scratch
Vec as the output slice for both break keys and look indices removed
those allocations. The isolated unmodified test then reported zero
allocations in step and sync at both 1,000 and 8,000 entities. The
Rust allocator observes host allocations. This check does not count
native K arena growth. The ordering code and mutation inputs were
unchanged. The adapter no longer calls LookRow.order, which Cargo
reports as unused in the overlay.

The generated RcOrder.add and RcOrder.finish bindings check key.len()
and dst.len() against i32::MAX. Larger slices return Error::Bounds.
No new constant caps individual producer counts or truncates an owner
key. The allocator, offset and generated binding bounds are still a
restriction relative to native Rust usize. The ledger stays partial.

The next full pass then caught
`seeded_allocating_renderer_sort_is_refused_by_the_same_acceptance ... FAILED`
with `called Result::unwrap_err() on an Ok value: 0`. The old sort
helper discarded its scratch only under the AllocateSort debug fault
and only for two or more keys. The new adapter now follows that same
rule for the K output slice, using the renderer's existing K fault
selector. All 16 steady_alloc cases then passed together. Break sync
allocated zero times normally and 16 times with the renderer fault
at each size. The tests and their allocation counters stayed unchanged.

The full rerun passed the 500 render-core and 236 game-2d tests.
All 85 bypasses and 15 substituted answers were detected, including
all three ordering methods. The generated replay compared one million
look keys and one million break indices.

## Pose observer requests

RcRegistry.observer validates renderer and slot with
rc_registration_find, reads selectors 4 and 2 from the published row
and issues flags for Y filtering, pose reads, probe charging, scanning
drawn records and eager evaluation. An unknown renderer or slot returns
zero. Debug work requires the debug bit even if a caller sets either
fault input. The adapter requests the drawn count only on a scan,
retains the loan until Store.moved returns, and applies counter deltas.
This scope still needs the dynamic order rule and spatial observer.

Directed checks enumerate all 32 registration flag sets and all eight
debug, scan and eager combinations. The generated Rust comparison
uses a fresh renderer identity after every 32 registrations, verifies
the aggregate listener result and reads a prior or current observer.
The 2,048-iteration sample passed. The 40-edit sweep rejected every
mutation. The final replay verifies the same assembly and suffix
digests and checks the full million iterations.

The joined test rlib can substitute an answer after a successful K call.
Registry, motion, ordering and route calls use this path, as do the
suite-observed methods on the native session. A failed return and a
successful call with incorrect data exercise different adapter paths.
The K archive and Rust test files stay unchanged. The original direct
probe still checks the diagnostic capacity method. Some substitutions
trip a binding consumer's validation or stale-slot assertion before
a pixel or counter changes. Those tests establish dependence on the
reply. They do not exhaust all plausible wrong answers.

The integration merge at 6af607bf61 did not change render-core or the
vendored Owner source. At that merge the header in COMPILER.md named
dc92ac9b, while the lane pin and `laser --version` both identified
3214567e. All results here use the sourced lane compiler.

## Final verification after the shared imports

The joined build approved 2,311 of 3,087 sites on each target. The
portable and original native helper counts remain as recorded above.
The separate state test units approved 187 of 237 sites per target.
They passed 11 tests on each native configuration and Wasm. The
state generators checked one million registration edits and three
million reads, one million route edits and two million queries, one
million each of pose comparisons, placement requests and mover events,
and one million each of restart keys and break indices. The combined
17 sweeps refused 669 of 677 edits. The same eight documented
equivalents remain. Unchanged inputs used their recorded sweep hashes.

The unmodified Cargo tests passed 500 in render-core and 236 in
game-2d. The trace captured all 39 assigned cases. The joined suite
detected 86 individual bypasses and 62 substituted answers. The group
audit validated all twelve source and test paths. The separate
manifest still fails at game/render-core/src/faults.rs.

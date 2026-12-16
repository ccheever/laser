# Spatial envelopes and overlapping pairs

The tree owner keeps typed slots, moves and cached pairs across
calls. One slot per entity holds two nodes, two free-stack cells
and a leaf mapping. Each node contains a binary32 box, three
64-bit links, height and the minimum entity index. K allocates
and recycles nodes. Moving or growing the backing store preserves
the links. The move log needs no space until there is a listing.

Pair enumeration resumes at the next unvisited subtree or retained
pair when a batch fills. The stack holds 256 pairs of node indices.
Refitting restores the height difference to at most one. The
minimum number of leaves at height h is Fibonacci(h+2), so a tree
with at most 2^32-1 leaves has height below 46. Descending two
subtrees decreases the sum of their heights by at least one and
adds at most two siblings per step. Queries follow parent links.

P3ResidentTree owns the three native arenas. It allocates before
changing links, rolls back partially initialized rows on refusal,
and releases its arenas with the owner session. Cloning copies each
slot through scalar scratch space into a fresh session. A key has
32 bits and a cache entry packs a pair into 64 bits. Movement
deduplication partitions by successive bits, starting at the high
bit. The release Wasm tests use local arenas in each replay call.
Mode 3 reports insufficient capacity, mode 1 streams retained
pairs, mode 2 streams new pairs and mode 0 publishes the state.

The Rust observer activates the original test counters, stale-list
switch and pair limit in a scratch copy. It records the callback
sequence, tree sizes, visits, partial listings and a checksum of all
nodes, leaf mappings, free slots, moves and pairs after every operation.
The replay suspends every three results. The native projection uses
larger batches to check independence from suspension points. The
original Rust tests receive the same test-only switches as before.

The initial tree-only replay at ef4499e35 recorded the suites in
tree-integration.json. The broader projection installs the body and
geometry adapters in the same scratch workspace. It compares the
resting and endpoint bounds, swept motion envelope or first refusal,
both collision masks, canonical cold bounds, candidate admission and
the held predicate for target-only rows. World reads and transaction
publication still use the original Derived implementation. Restore
tests use the module name restore_contract at this pin.

## Proxy loans

The projection loans the child and root keys, both masks, surface data
and the bound to K. The bound supplied for a candidate can be a swept
query. The other endpoint always uses its stored bound. K normalizes the
missing mask and calls the established spatial intersection and root
filters. The validation observer uses the original Proxy::read with
rolling enabled and disabled, with and without a collider. Failure order
is observable for NaN, infinity, a negative subnormal and an arm on an
empty root. The sparse tree traces exercise two newly inserted leaves
while a previous listing is still active.

The retained path and the simultaneous descent both use
`p3_overlap_emit`. A batch of new hits accumulates in a private
`Arena[P3Overlap]` up to one entry beyond the cache limit. K writes
the batch to the persistent loan only after the extent check. Even
after overflow it delivers every hit. A short loan returns mode 3
with no batch for the caller to deliver. The replay checks that
each nonterminal callback batch advances its cursor.

The initial packed projection needed one slice of 25 words per
slot and a second slice of two words per pair. The resident K
owner now retains its own pages across calls. Only callback
batches, clone transfers and test observations use short loans.

## Family edits

`p3_family` receives one root's current child list in installation
order. Action zero emits the root and its children. One appends a
child and two removes that child without reordering its siblings.
The dense result is published only when the entire batch fits.
A zero-child family still emits its root. `p3_movers_retain` builds
a set of changed slots and emits the remaining movers in input order.
The native observer reparents every second child of a family and
checks the ordered lists under both roots, together with the movers
after each refresh. The largest case has 64 children.

## Compound ownership and refresh expansion

The World supplies each parent, rigid marker and optional local pose.
K stops at the first rigid entity. A missing parent ends an unowned
chain before any check of the last transform. The first invalid
nonroot pose stops composition. A missing transform contributes
identity. Composition multiplies the next local pose on the left.

Expansion uses two distinct sets of names. The initial names and
both previous and current roots are sorted and deduplicated first.
When an input pose fails, the prior root is still included and K
records the position of the first refusal. Each root contributes
its retained child list once. For a live rigid root K also walks
the current children, pruning any new rigid subtree. K keeps the
pending depth, root cursor and written extent. The adapter supplies
only the requested lists. K sorts and deduplicates the complete
result before the adapter returns the original refusal. Input
and output sets, including their order on error, are compared in
55 expansion traces. The unmodified allocation law exercises
families of eight and 64 children.

## Retry state and neighborhood queries

The refresh path hands K the prior retry lists, holds and dirty slots.
K owns snapshot, clear, filtering and target classification. The
retained hold carries the generation even when the edit that removes
it names only a physical slot. K validates and canonicalizes a held
target pose before comparing it with the prior pose. The observer
checks four kinematic targets for each of 32 edit and activation masks,
including the resulting hold order and the lists after acceptance.

The native step supplies the mode and a read of the visiting bitmap.
Mode zero visits all, one visits later indices and two also visits
unmarked earlier indices. K applies both endpoint filters and the root
exclusion, then orders the two full keys via physics-core. The 36
neighbor cases retain the actual tree hit order and high generations.

## Query measurement

The native query reads the typed node at the current cursor directly
from the immutable loan. The previous implementation made a typed
snapshot of all nodes on every batch. Both enforce the two nodes per
25 words limit. The query driver in oracle/tree_bench.rs measures
512 single-hit queries after building 4,096 disjoint leaves. It checks
the selected index, the terminal cursor, hit count and accumulated
visits. Process peak memory includes setup.

The two production inputs in query-bench.json predate neighbor mode
selection. In a disposable copy of this revision remove neighbors.lsrk
from broad/join. For the earlier input also restore broad/nodes.lsrk
and shared/adjacent.lsrk from 47467334ce. The second file is outside
the measured path. Generate the two libraries with broad/check.sh
in separate P3_BUILD directories. After the libraries are built, run
`python3 -B broad/oracle/tree_bench.py BEFORE AFTER` with those two
directories. The script alternates the execution order for seven
pairs of measurements. Compare the production digests before drawing
conclusions about the timings.

## Cold candidate cursor

A page holds the complete source key, count and number of enumerated
hits. On an absent or stale low, the caller keeps the prior page.
Otherwise K requests the tree only when the source changes or the
caller has reset the cursor. K counts all hits before comparing their
indices to the lower and upper limits. It admits pairs using canonical
bounds, root keys and collision masks, sorts the admitted prefix and
deduplicates it. Subsequent calls on that source reuse the prefix.
Physics-core supplies `pc_cold_keep` and `pc_cold_seek` unchanged.

A selected high has a separate successor flag. A proxy removed after
enumeration retains its slot with generation zero and both dimensions
zero. The original test seed also allows rejected candidates to occupy
quota. The observer preserves the test build's counters on a copy of
the same method in the scratch workspace. The projection takes its
own cursor state from K. Rust lends the retained index buffer and
supplies the requested proxy rows from Derived.

Each of the 24 traces checks 23 operations against the original
cold candidate method and ColdNeighbors. Coverage includes changing
the upper index with and without reset, changing the low generation,
a stale request and removing then restoring a high. Private guard
tests also exercise a duplicate hit at u32::MAX, short loans and
part counts above u32::MAX.

## Applying joint reads

An input loan pairs the previous sorted directory with one of three
reads. An unread directory keeps its rows. A full read removes all
old joints in index order before adding the new ones. A marked read
removes the prior generation and installs the replacement at each
index before moving to the next. A removal has an index and no
value. K returns slot ordinals into the immutable loan and the exact
sequence of incidence keys and operations. The adapter keeps the
borrowed Joint3D values alive until it consumes both outputs.

Two separate applications matter on failure. The known directory
must record even invalid new values before a retry. The live
directory validates every new pair and its required capacity before
issuing any callback. K uses the physics-core pair ordering, retains
both generations and keeps the required extent in 64 bits. The
observer checks 96 reads against JointRead::apply and the validation
loop from the pinned Broad code. Private guards check unordered
inputs and short order or event loans. Neither output changes on
a refused loan.

## Marked rows and owed endpoints

The marked path compares both ordered endpoint keys, all six anchor
coordinates, rest length, frequency and damping ratio. The provider
lends the materialized fields. K compares them with ordinary binary32
equality, including signed zero and NaN, only accepting a current
row with the same entity generation. The observer uses the original
World reads and mark lookup. Equal, stale, missing and rewritten
rows appear in the same list with repeated and unsorted dirty names.

Owed endpoints are gathered only for the original dirty prefix. A
replaced joint adds its prior pair first and the new pair second.
The expansion stage removes duplicates later. K performs the
lookup by physical index even after a generation changes.

## Marked links and intermediate ancestors

K combines changed links and transform names in their original order,
consumes the pending stack from the back, and requests each live
child list in World order. Missing names disappear. Duplicate output
survives until all joint endpoints have been added. The native adapter
now passes each integer sort and deduplication in Broad through the
same in-place K heap used by tree relisting.

When a marked transform belongs to an unindexed ancestor, K rejects
a stale read, a nested rigid root and any collider whose key, owner
or relative pose changed since the last read. The World supplies
the child iterators and the Rust projection still stores the
intermediate ancestor traversal stack. Twelve walks record names
both before and after deduplication. Another 144 probes compare
ancestor decisions including stale generations, reparenting, a
new collider, a new rigid root and an invalid pose.

## Proxy retirement and installation

K debits the old body, collider and swept-collider counts before
reading a replacement. The slot requirement includes both the
child and its rigid root. K checks this extent in 64 bits. It then
computes the change to the retained collider keys, movement,
activation, stationary holds and support wake list. The projection
still owns the persistent vectors and PagedMap. A separate observer
exercises the original retirement and installation blocks with
varying target, repair and rebuild state.

## Shape table repairs

The comparison with the last refresh and the comparison with the
accepted step are independent. K requests previous rigid roots for
shape references when either table has changed outside a rebuild.
A repair adds all marked indices since the last acceptance. A slop
change adds every indexed proxy and takes precedence over a time
step change, which adds only movers. The K merge checks the full
expanded length before writing. The shared work list sorts and
deduplicates holds by index and generation. The World still provides
the table digest, live rows and revision iterator.

## Support during refresh

K sorts the root list and uses the family operation to deliver a
root and all its retained children for waking. The projection
writes the resulting flags to the lent slot directory. K filters
the refresh set in input order. An incident row can remain after
its proxy has gone. Only an incremental refresh may drop held
proxies, and only for a command matching both index and generation
of the rigid root. A refused destination leaves the output intact.

## Comparing a marked column

The World provides the retained proxy and the current component
of the same generation. K checks the accepted revision flag,
presence and identity before asking for a column. A resident
child is compared with its own entity key. Its body columns always
count as changed. Missing mass, shape and pose values are distinct
from present default values. For a root a raw stored transform
must still place the body at its committed pose to match.

The adapter lends fields in provider schema order. A missing row
has no cells. The projection uses pc_same_input, pc_same_pose and
pc_same_collider from the vendored tier_inputs module. Tests cover
root and child columns, stale and missing keys, quaternion sign,
signed zero, NaN, primitive shape changes and reserved defaults.

## Query and rebuild inputs

For a current query K combines the marked names and targeted
names. It adds live shape references if the table digest changed.
A stale query enumerates bodies and colliders using an empty
expansion index. A refresh with no saved revision also carries
the retry list and uses its retained index for expansion. The
merge checks capacity before writing, sorts and removes duplicates.
The observer uses the original query and rebuild branches for
the expected names, including duplicates and missing entities.

## Saved pair refresh

World lends three roots and the prior snapshot when available.
K requests live rows, changed keys, or both. The binding supplies
the provider iterators and the presence of each changed key.
A reduced limit checks every surviving row even if unchanged.
K validates live pairs in touching, metadata, baseline order before
returning any incidence edits. Removal of a key outside the new
slot limit is allowed. The baseline is validated but contributes
no events. K creates the touching subshape sentinel and preserves
both subshape ordinals on metadata events. The observer captures
both snapshots and runs the pinned SavedPairs::refresh over them.

## Wide links

The two halves of a slot each contain a node and a free-list
index. All links, the free count, and the traversal cursors use
64 bits. A slot index still fits in u32. K checks available space
before growing the tree and uses a separate movement arena only
when retaining a listing. A direct test stores links above 2^32
and checks the last possible node index without allocating
billions of slots. The native test harness reads one numeric
row at a time and hashes each field in Rust order. The link checks cover the high halves that the historical
32-bit trace checksum omits.

## Cache capacity

Traversal counts pairs and resumes a listing with a u64 cursor.
A cache block contains 17 u64 cells. The high half of each cell
is the first callback argument, even when it is larger than the
second argument. The default maximum of 16 pairs per slot plus
64, with one extra cell to detect overflow, fits in 4,042,322,164
blocks for u32::MAX slots. The previous two-word layout ran out of
indices above 2,147,483,647 pairs. Fully seeded unbounded test
listings still require enough real address space and at most
u32::MAX blocks. The tests exercise the capacity arithmetic at
the last legal slot and every cell in two adjacent blocks. They
do not allocate a maximum-sized tree.

## Native binding

The portable join contains storage.lsrk and resident.lsrk. The
native build also compiles owner.lsrk with the declarations it
uses. oracle/resident.py takes those declarations from the same
join and records digests for the source, library and bindings.
The test methods held and held_bytes return retained heap space
from the K owner. The heap.c probe checks the size calculation
against the generated allocator, including its unused capacity.

## Updating a bound

K decides whether to wake a body and computes its predicted bound
using the updated flag. On failure the new flag is retained, the
prior bound is returned and the tree receives no update. The caller
only applies the returned change. The prediction vectors include
an empty point set, a displacement that moves just one rounded face,
and an unsaturated torque contribution. Tests of the internal travel
result distinguish a nonfinite displacement from a one-sided overflow
when that displacement is added to the original box.

The initial predict.sweep.json lists 20 missed edits. The audit_pred
seeds repeat each on the expanded vectors. The trace has two additions
on one line, so both locations are exercised separately.

## Generated fault checks

From the crate directory, run `./broad/check.sh sweep family` to
check family.lsrk or substitute another module name from broad/join.
The runner selects at most 40 edits and uses one job. It runs the
fixed Wasm vectors on a development build first and checks a release
build for edits that remain undetected. Each pass stores its table,
the input hashes, both pins and the command in
`$P3_BUILD/passes/<module>/receipt.json`. The default P3_BUILD is
`$CARGO_TARGET_DIR/broad`. A survivor makes the command fail on
both fresh and cached runs. Timeouts and missing results require
another run.

## Preparing root and attached shapes

K computes reach in the original frame, attaches a child with its
relative transform and places the result using the body pose. A
nonfinite radius takes precedence over a swept-domain error. The
physics-core check receives the largest coordinate, support and
linear or angular rate and returns the failing bound and exact
binary64 value. The bridge copies the resulting geometry frame and
maps the status to a StepError. The 56 new rows exercise both
placements and the domain refusals.

## Accepted and classified revisions

K uses separate presence bits for accepted and classified revisions.
Both zero and the largest unsigned revision are legal. A rebuild
keeps the old retry lists. Classification checks both lengths before
copying either list, including when expansion has already reported
a refusal. Acceptance clears both lists and publishes the new
revision. World still supplies revision values and mark streams.

## Collider directory

K now uses the Game Core numeric paged set. The production join
uses the provider files unchanged on disk and keeps their entry
points private. K creates and forks roots, selects capacity, changes
membership, seeks by index then generation, and releases each root.
The bridge lends zeroed words shared by the related roots. After a
miss at a page end the search cursor may already point into the next
subtree. The range reader takes a step on that path before reporting
exhaustion. Twelve traces cover growth, cloning, independent edits,
adjacent generations and removal of absent keys.

## Wide tree storage and native capacity

K packs three physical slots or cache blocks into a page. Page zero
holds the first entry and the exact number published. All later
pages hold three entries each. The normal maximum of 4,042,322,164
cache blocks needs 1,347,440,722 pages and a directory of 4,294,967,295
slots needs 1,431,655,766 pages. Both fit the signed arena limit.
The move log already fits at 536,870,912 entries. These are checked
index calculations. The largest actual allocation depends on the
host and the target address space.

K reports retained heap capacity from each high-water mark,
including a cleared pair list. This is specific to the pinned
native allocator. A separate test compiles the emitted C in scratch
and compares K to the actual arena counters at 12,295 points during
growth, retirement, reuse and overflow. The probe never links into
the production library. Fixed inline owner space is excluded from
the variable heap total.

## Persistent child lists

P3ResidentFamilies stores head, tail, count, parent and the two
sibling links per entity. A cell may be a parent in its own right
while its membership changes. K reserves the whole directory
extension before linking a node. Removal preserves peer order.
Cloning transfers only live lists to a fresh owner. The projection
returns an owned vector for a read to avoid borrowing the session
across a second request. The internal commit loop reads the list
once before updating the body and each child. No test changed.

The native fault run caught all 54 bypasses. Skipping proxy
retirement changed 107 answers and skipping child removal changed
59. The owner reports a duplicate separately from allocation
failure. The normal adapter requires every update to succeed.
The Wasm guard probes cover rollback after partial growth, invalid
links, short reads, duplicate insertion and removal while a child
has descendants.

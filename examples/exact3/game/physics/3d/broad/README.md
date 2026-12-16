# Spatial envelopes and overlapping pairs

The tree owner keeps three word loans across calls. The first has 25
words per entity slot. Each slot has room for two indexed nodes, two
cells of the free stack, and a leaf mapping. A node uses six binary32
bounds, parent and two child indices, height and the minimum entity
index. K allocates and recycles node indices. Moving or growing the
backing store preserves every link. The move log is a separate loan
and needs no space until there is a retained listing. The pair cache
is bounded by the smaller of the available pair combinations and one
entry past the listing limit. Crossing the limit drops the listing.

Queries traverse parent links. Pair enumeration resumes at the next
unvisited subtree or retained pair after a batch fills. The explicit
stack holds 256 pairs of node indices. Refitting after insertion or
removal restores the height difference to at most one. Even a tree
with the largest number of slots addressable by the 25-word layout
has height below 42 by the Fibonacci lower bound on its leaves.
Descending two subtrees decreases the sum of their heights at every
step and adds at most two siblings to the stack per step.

The caller supplies lengths from p3_tree_words, p3_tree_move_words and
p3_tree_cache_words. A size of u32::MAX indicates refusal. A short
node loan leaves the input tree unchanged. A short cache or stack
returns mode 3 before relisting. Mode 1 streams retained pairs and
mode 2 streams new pairs. Mode 0 publishes the new state.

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

Two size limits remain. The packed node store uses 25 words per
entity slot and the pair loan two words per pair. Their word counts
must fit a single K slice. The projection still holds the backing
vectors between calls. The source row stays partial.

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

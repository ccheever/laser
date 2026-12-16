# Arrival order and ready queues

The eight direct tests replay 528 rows. A lease of six u64 words
per ready wait bounds an AVL index of distinct producer IDs. Each
new scope finishes its drain before any callback for that scope.
The output is in ascending owner order. The initial idea of
shifting a sorted prefix for each insertion risks quadratic work
for distinct descending producers. The implementation uses the
vendored ordered index.

## Cost of ordering ready owners

Each timing measures 128 drains with 512 ready waits and 311 owners.
The digest includes every emitted owner. The K loan reserves 24,576
bytes for nodes and 2,048 bytes for the ready list before vector
slack. The compact Rust comparison sorts and deduplicates just
2,048 bytes. The original KeySet has one node per distinct owner.
Across 21 rotating triples after three warmups, median K time was
40.86% below the original KeySet (95% bootstrap interval 37.03% to
40.97% below) and 536.70% above a Rust sort and deduplicate pass
(521.53% to 541.57% above). The input is complete before callbacks
begin, so the compact comparison is valid for this phase. Keep
shipping Rust. Profile the batch with the callback cost included.

## RFC candidate for an ordered unique drain

Assess a standard library operation on an exclusive slice returning
the number of distinct sorted elements. Check empty and duplicate
runs and compare a no-allocation u32 sort with a reusable AVL
arena. Require a preserved suffix contract only if an actual caller
needs it. No reviewers were permitted in the lane. Astra 6.3,
Fable and Neon remain open.

## Scope lookup

The first 25 ordered scope vectors compare the game-data AVL with
the pinned Rust KeyMap, including world, view zero, the highest view,
replacements and seeded duplicates. Nine tests passed all three arms
and Wasm. Sixteen seeded edits were rejected. This checks key order
before replacing the integrated map. On this host the same 21-pair
owner drain repeated at −38.61% against KeySet and +530.73% against
flat Rust. See paired.csv. The 26,624-byte K scratch bound is unchanged.

## Linked waits

Each of 24 traces applies 32 operations to the original private
contains, push and forget methods. The harness copies these bodies
from arrival.rs into a scratch module with the real ScopeKey and
KeyMap. It compares every live owner/token in traversal order and
the queried producer's complete scope list after each operation.
Seeds include a duplicated registration, middle and tail deletion,
producer cancellation and whole-scope retirement. The 128 snapshot
vectors exercise both owner variants and unequal byte keys. The
snapshot oracle models equality. The real stale-order and stale-pose
laws remain necessary for full coverage.

A scope needs six u64 words. Its two ends fit in the AVL value.
Each wait uses a 24-byte RcShelfLink and one opaque host slot.
RcShelfPool holds the high water mark and first vacant link. The
sorted scope-head snapshot costs four bytes per active scope.
There is no local copy of any external provider. The join uses the
lead's vendored data tree, storage index sizing and producer checks.
The record import in queue.lsrk uses the frozen declaration. The
AVL functions are local to the combined module.

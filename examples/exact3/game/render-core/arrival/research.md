# Arrival queues and retained draws

## What changed

The old adapter used a Rust KeyMap of vectors. Each shelf now uses
one game-data AVL in K, keyed by the full packed optional ViewId.
World is zero. The highest valid view packs as 2^32. Each value
holds the head and tail of a FIFO in stable one-based slots. When
an AVL deletion replaces a key with its successor, the callback
slots stay put. A cancellation validates the adjacent links before
changing either. The next registration uses the most recently
vacated slot. A short backing loan leaves the committed links alone.

The frozen RcWaiting and RcRetainedDraw come from types.lsrk.
The producer registration, pending operation, storage and records
providers are already in the combined archive. No additional local
provider was needed. Arena owners in directory.lsrk and
layout_graph.lsrk illustrate reserving storage before changing
links. Here each callback requires returning to Rust with no live
loan. The Rust vectors supply backing across these calls. The K
pool chooses the callback slot and the K index owns the routes.

The host retains a parallel reference to each opaque shelf and
readiness closure, compares Rc identity, polls requests, drops the
requested references and invokes Producer::sync. It drives the loop
and merges registrations made during callbacks before retained
entries. K selects duplicates, ready actions, owner ordering and the
pending scope sequence. A private helper needs an edit loan to read
an editable row slice. Passing it as a read-only slice gave LSR0105.
A stored closure field fails to parse. Both are in BLOCKERS.md.

## Evidence

The 737 vectors include the original two-shelf rig linked against
the untouched release crate. Thirty-two readiness and retirement
sequences compare scope multiplicity and visit counts after each
step. The private queue harness uses the actual Rust contains, push
and forget bodies with KeyMap and ScopeKey. Each of 24 seeded
traces checks 32 edits. It compares every remaining owner and token
in order and the complete scope query for the selected owner. The
25 AVL cases include world, view zero, the highest view, duplicates
and empty inputs. Equality vectors for the snapshot selector model
the Rust fields. The real stale-pose and stale-order seeds exercise
the resulting writes through the adapter.

The 15 tests cover all vectors plus short loans and private cursor
misuse. They passed under optimized native, forced checks with
sanitizers, Pilot and Wasm. Lean approved 100 of 211 sites on each
target. The remaining 111 retain checks. The joined library had
2,269 approvals and 788 residual sites per target. The replay
rejected 24 directed edits. The first mutation sample missed a
detached head, a vacant predecessor whose free link looked live and
an out-of-bounds predecessor. The added private test caught all
three. The repeat rejected 181 of 187 sampled edits. See
mutation-survivors.tsv for the six equivalent mutations. The sweep
receipt covers the compiler, source inputs, providers, vectors,
replay and tools that generate the joined tests.

## Memory and elapsed time

For a ready-owner drain the benchmark rotates 21 measured triples
after three warmups. A sample drains 128 batches of 512 ids with
311 distinct producers. Each output contributes to the digest.
The K scratch bound is 24,576 node bytes and 2,048 id bytes.
The competing flat Rust sort uses only the id bytes. In the
persistent shelf, the AVL uses 48 bytes per allocated scope and
each callback needs a 24-byte link plus its Rust slot. Snapshotting
scope heads costs four bytes per active scope. The high-water
backing lasts until the shelf owner drops.

The median sample times in paired.csv are 5.549 ms for the original
Rust KeySet, 3.132 ms for K and 0.498 ms for flat Rust. Median paired
changes for K were −42.85% against KeySet (bootstrap 95% interval
−44.82% to −39.48%) and +521.71% against the flat control (+517.95%
to +546.30%). Nine fresh processes per arm in memory.csv had median
peak RSS of 1,982,464, 1,736,704 and 1,703,936 bytes respectively.
RSS includes runtime and executable pages. These measurements on a
shared host isolate ordering, exclude producer callbacks and give
no integrated replacement verdict. Keep the shipping renderer.

## Capture lifetime

The release comparison in oracle/lifecycle.rs imports the original
test's Stage and uses a producer that re-registers while draining.
It compares 16 snapshots across normal delivery, cancellation of
a new wait, a panic during polling and a panic in producer sync.
Each trace records polls (100 plus token), drops (200 plus token),
visits (300 plus count), strong reference counts and pending scopes.
Both runs preserved newly registered callbacks after producer
unwind, discarded the interrupted drain and released the last
reference at close. This tests one scope. It does not establish a
global destructor order across independently retired scopes.

## Limits

The ordered map and linked wait rows moved to K. The wider
arrival.rs row stays partial while the live Rc objects, foreign
producer and visitor calls, typed store access and snapshot clones
still need Rust. The capacity and publication helpers check
arithmetic. The comparison does not establish panic-side effects
after overflow of a renderer counter or allocations near the u32
binding limit. No performance or whole-file replacement claim follows.

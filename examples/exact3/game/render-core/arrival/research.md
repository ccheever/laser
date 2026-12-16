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

## Registration and pending dispatch

The producer overlay supplies the live registration header and call
table. The registrar lends the header to rc_arrival_payload. Only a
matching nonzero size sets selector 1. The lease receives that header's
identity. Geometry publishes selector 1 after geometry admission.
The geometry provider maps each attribute to its byte width. K sums
bounded spans of widths and plans both backing sizes. The two paths
therefore share the producer's arrival flag and its publication point.

The pending subscription is event 1 in RcProducerCalls. The shared
hook chooses the previous tick. The K change record selects the empty
row and movement spans, tick values and restart flag. The Rust callback
still borrows a real Records and Changes, including Looks and RestartRead.
RcRegistrar in the published pipeline book does not expose the initial
payload or geometry store. The missing loans are listed in NOTES.md.

Each callback slot now retains only its foreign captures. A K cursor
returns the packed scope and owner, consumes each keep or wake decision,
updates the previous link and selects the slot to release. The host
drops it before the next poll. K heap-sorts and deduplicates the wake
prefix in place, then reuses the backing for the next scope. Empty,
full and short loans, invalid ids and reentrant delivery are covered.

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

The 19 replay tests and two sibling-import tests passed under native
O3, ASan/UBSan, Pilot and Wasm. The group had 127 Lean approvals and
125 residual checks per target, the production join 2,356 and 813.
The group rejected 32 directed edits. The sweep rejected 239 of 243
sampled faults, including all 40 cursor and 16 registration edits.
See mutation-survivors.tsv for the four equivalent mutations. The new
replay exercises invalid cursors, invalid actions and a keep with no
room left for a wake. Those cases caught edits missed on the first
two samples. The queue, scope and snapshot samples were retained from
the verified 3214567e baseline with the original digest. The receipt
binds each selection to the pin, file, dependencies, tests, vectors
and replay scripts. The fast stage runs only the selected Wasm tests.
Only passing mutants need the three native arms.

The witness harness intercepts calls from arrival.rs alone. For each
of 24 entries it checks an early error and substitution following a
successful call. A positive unmodified case must fail for each fault.
The original suite tolerated one extra epoch in a preliminary test.
The arithmetic comparison now directly checks the epoch, byte count,
payload count and external bit after return or caught panic. The
substitution control for publication separately tests a false result.

The four independent debug-assertions and overflow-checks builds
each replay the same 250,000 generated capacities and publications
and 358 boundary cases. The adapter first asks K for checked edits.
On overflow it commits the preceding writes and executes an overflowing
Rust expression of the same kind. If the build wraps, K replays from
the initial values with wrapping enabled. All float-bearing poses
are opaque host loans. There is no float or parser argument in this
group's new operations.

## Memory and elapsed time

For a ready-owner drain the benchmark rotates 21 measured triples
after three warmups. A sample drains 128 batches of 512 ids with
311 distinct producers. Each output contributes to the digest.
K and the flat Rust control each use 2,048 id bytes. The prior K
implementation needed another 24,576 node bytes. In the
persistent shelf, the AVL uses 48 bytes per allocated scope and
each callback needs a 24-byte link plus its Rust slot. Snapshotting
scope heads costs four bytes per active scope. The high-water
backing lasts until the shelf owner drops.

The median sample times in paired.csv are 2.860 ms for the original
Rust KeySet, 0.721 ms for K and 0.296 ms for flat Rust. Median paired
changes for K were −76.38% against KeySet (bootstrap 95% interval
−77.22% to −72.60%) and +139.40% against the flat control (+125.54%
to +140.90%). Nine fresh processes per arm in memory.csv had median
peak RSS of 1,982,464, 1,687,552 and 1,687,552 bytes respectively.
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
still need Rust. The game-data tree permits 715,827,882 distinct
scope nodes in one slice. The new wake list accepts a u32 length.
No large allocations near those limits were attempted. No whole-file
replacement claim follows.

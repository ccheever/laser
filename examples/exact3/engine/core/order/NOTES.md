# Child orders

CorePendingSplices carries an immutable identity root, a retained-span
root and optionally an origin root. The arenas belong to the enclosing
session. Pass input ids separately so that the session can keep its own
copy after the call. A candidate can be discarded by restoring the
previous root and truncating the two append-only arenas to their saved
lengths. A successful turn preserves all previous snapshots. Before
publishing, call core_pending_retain for the new version and keep
its old version registered until the last reader releases it. On
failure truncate the candidate to its saved lengths. Drop the
three roots in order by calling core_rope_drop_start followed by
core_rope_drop_step until true. A false result marks a checkpoint
after 64 uniquely owned nodes. A release only follows both edges
when the last incoming reference goes away. On a safe point between
turns, core_rope_trim pops up to 64 dead trailing slots. Repeat until
true. Retain all issued identities until the last root is gone.
Independent groups of versions should use separate stores.

The AVL join uses an explicit path through the taller tree. Lengths
are bounded by u32. Height 64 exceeds the Fibonacci bound for any
permitted sequence. Insertions store one contiguous payload per run.
Adjacent retained spans across join boundaries count as one record.
Origin monotonicity detects when a permutation has been undone.

The 110 turns compare the pinned private Rust keeps method including
its comparison count, every current and previous child, head,
encoded size and each D2 splice. The first 13 turns plus a fork that
restores monotonicity supply the focused mutation replay. The budget test covers refusal during
path construction, retry, and publication to a short output arena.

# Counted order

Use core_order_change for a standalone insertion, removal or move
(tags 0, 1 and 2). The session can keep a root with core_order_clone
and call the in-turn versions. Discard a failed candidate. Release
the losing root with core_order_drop or resume core_order_release_step
using its 256-word stack and walk until it returns true. Keep the
tree immutable for the lifetime of a cursor.

Both selection and location return the row handle, its logical and
rendered prefixes, and width. A rendered offset is the requested rank
minus that rendered prefix. Slots locate a leaf independent of the
generation. The generation is checked at lookup. The B+ tree splits
at 33 entries, joins adjacent blocks below 16 and redistributes them
when they would exceed 32 after merging. Header plus 33 entries take
544 bytes. A free block stays available to this store.

The K directory indexes both blocks and locators with separate key
spaces. Rust uses a binary tree and special-cases a single leaf. K
uses the shared compressed radix directory even at a single leaf.
The storage work counters are therefore distinct. The Rust overlay
calls K for admission and splice predicates. It keeps its Rust tree.
The K native trace compares each edit result, both sizes, id selection,
both ranks and a second lookup in the retained root. Its 215 steps
include splitting, removal, redistribution, moves and collapse. A
second 14-step trace checks refusal priority at the width limit.

core_order_contribution projects a successful edit into an optional
replacement or move using the caller's child span. Hidden children
produce no edit. The allocation boundary is described in the parent
research notes. The native oracle includes 494 lines of Rust and
28 lines of Python. The scratch overlay adds 59 lines of setup.

Save core_order_reserved before preparing edits. After dropping an
aborted candidate, core_order_rewind checks for live rows in both
suffixes and returns false without mutation if another version uses
them. It unlinks recycled slots and pops all three arenas to their
prior lengths. The contiguous runtime keeps the physical capacity.
The private tests cover 500 placed rows and versions of size 1 and
128 with discarded preparations of size 2048. The shorter rewind
test reuses the saved tree after cancellation and checks the free
lists and the guard against rewinding a live candidate.

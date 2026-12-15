# Child orders

CorePendingSplices carries an immutable identity root, a retained-span
root and optionally an origin root. The arenas belong to the enclosing
session. Pass input ids separately so that the session can keep its own
copy after the call. A candidate can be discarded by restoring the
previous root and truncating the two append-only arenas to their saved
lengths. A successful turn preserves all previous snapshots. Pending
versions currently retain their arenas until destruction. Individual
versions still need asynchronous release.

The AVL join uses an explicit path through the taller tree. Lengths
are bounded by u32. Height 64 exceeds the Fibonacci bound for any
permitted sequence. Insertions store one contiguous payload per run.
Adjacent retained spans across join boundaries count as one record.
Origin monotonicity detects when a permutation has been undone.

The 108 turns compare the pinned private Rust keeps method including
its comparison count, every current and previous child, head,
encoded size and each D2 splice. The shorter first 11 turns supply
the focused mutation replay. The budget test covers refusal during
path construction, retry, and publication to a short output arena.

# Looks integration

Append join after base, motion, content and their dependencies.
The frozen GcOwner has a
key range into canonical bytes. The view and frame owners must keep that
range alive while the row or log entry is visible. GcPhase is constructed
from checked 16-bit phase words. Content supplies a sorted typed bake
directory. Its payload slots do not identify projection shapes or hold
runtime claims.

## Joining the session

Use gc_looks_default for each store. Lend persistent u64 rows (10 words
per slot), log (8 per entry), u32 sorted slot indices and a u32 free
stack. A GcLooksKey span refers to immutable canonical bytes. Keep the
same loans and their contents through the batch. Supply a distinct
ten-word scratch entry for each staged edit. Values must be interned by
the game's equality rule. Each occurrence transfers a claim. Use
gc_looks_prepare, gc_looks_stage for declarations then removals, and
gc_looks_publish. If preparation fails, gc_looks_abort yields those claims
in reverse order. gc_looks_retire transfers one at a time and advances
before drop. Retry after a failed drop. Reserve at least two releases per
edit. The frame must reserve its projection, deadline, dependency and
break deltas first. Publish the detached projection together with the
row root. Call gc_looks_restart_step on begin, clear and restore.

## For the lead

The ff3c572c and d45a2a5d3 handoffs accept this contract. No shared
record changes requested. Frames now supplies a stable
interned u64 token for immutable values with one claim per declaration and releases the
returned token after each gc_looks_retire. The current specialization
compares tokens. A producer whose equality can change under a shared
reference must supply the comparison instead. Content must assign unique
shape IDs under Data shape equality, independent of capacity.

The R6 audit requires one coverage row per path in the port. The lead's
aggregate at 9a723f226 also lists the eleven Looks paths. Keep only the
group ledger as the source for these rows when building the port-wide
table. The aggregate copy is outside this group's write scope.

The native projection uses gc_looks_directory_project with a borrowed
prior birth and u64 slot. The packed K projection uses
gc_looks_projection_step with eight-word descriptors and a bounded
text loan. It supports a compact birth table as well. A failed
prepared edit abandons the candidate.

The audit found that the lead's vendor/game/data/text.lsrk and
digest.lsrk differ from game/data. Their hashes still differ at
9f4afdc09. Please review these two files when updating base/join.
Looks has no private vendor directory or STALE-BASE.tsv entry.

For consecutive integer keys, lend gc_looks_index_batch a zeroed
six-word header followed by two equally sized u32 bitmaps. Keep the
same loan and key extent between calls. A range must be nonempty,
entirely absent on insertion or entirely present on removal. Delay
leaves one replay pending until the next successful edit. Held uses
one such index per 256-key entity band, plus user and instance maps.
This covers membership and replay work for the fixture. The generic
frame producer still needs its own typed storage and user mapping.

K scalar track reads now return GcLooksScalarSample. Check overflow
before taking value. The native request uses action 3 for the same
failure. Passing mode 4 skips the debug-only check for release.

The aa1a78cb3 integration adds a two-bank Frames owner.
oracle/edges_frame.lsrk joins its implementation and Reads with Looks,
exhausts the log reservation after interning the replacement, verifies
rollback of the token and retries. The table for mutable game values
and the Data declaration producer remain outstanding. The lead confirmed
that its CSV is derived, leaving this ledger authoritative for these paths.

The aggregate validator at 3b5476346 stops before Looks during the
compiler transition. With 9d7587d8 in compiler-pin, the command
`python3 -B ../oracle/ledger.py --groups --newlines` reports

    AssertionError: ('delivery', '2f0700f0c59dbe568fb89bcc0548a577065dcede')

The sibling receipts still use Update 3. Please account for that
version during the Update 4 transition or rerun after they refresh.
The 11 Looks rows pass a separate assignment, inventory, reference,
evidence and duplicate-path check.

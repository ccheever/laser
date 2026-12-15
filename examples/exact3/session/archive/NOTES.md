## For the lead

Use the parent types.lsrk once. Archive needs no new shared declaration.
SesCapability.kind is 0 for OneShot, 1 for Subscription, 2 for Durable
Idempotent and 3 for Durable Unknown, as in the model port. The byte
in the holder key is this ordinal plus one. Neither ticket nor generation
uses a sentinel. Carry the presence of the optional generation separately.

Archive uses sources.order with Studio's unchanged private member table
first. Keep that table once in a join. Base 006 files are public
providers referenced by relative imports. The standalone check joins
base.order, the parent types and sources.order for Pilot. The lead's
combined.py assembled checks, archive and sources together on both
targets. No shared type edits are needed.

For a new archive, size the u64 loan with ses_archive_size(ram), then
call ses_archive_new. One call borrows all words exclusively. Put a
SesAbandoned and the corresponding capability. Bind the typed payload
to the returned slot. A nonzero pending payload in ses_archive_view
requires ses_archive_encode and ses_archive_spill before another put.
Poll and acknowledge actions until op 0. Return 99 rejects misuse.
The resident supplies the session and epoch. Do not retain views across
a suspension. The pending host request carries the identity to echo.

For why, start ses_archive_find with an explicit generation presence
bit. Drive any reads to completion. The result tag uses the parent
enum convention. A found result uses a one-based RAM slot or zero for
a validated disk span identified by segment, byte offset and count.
An expired result uses 1 for uncertain and 0 for exact. Query
ses_archive_has_reference only after a successful qualified find cycle.
Close drains one outstanding operation, removes the two files, removes
the directory and releases its descriptor. Release all storage on end.

The scalar entry point uses one exchange cell, whose nonzero ID is 1.
The typed entry point checks both pool references. It copies the
capability fields and retains the requested reference for eviction.
The sequence in the input descriptor does not set the local spill clock.
After lookup, the RAM result is a slot number. The adapter uses it to
borrow the corresponding Rust payload. Replacing a row invalidates the
published lookup. The file adapter only uses projected values on disk.

The runtime binding list and captured stock and integrated failure output
are in evidence.json. The closest dependent used here is
exact-session-host-engine. The integration harness stages a private
archive-ffi crate in scratch to keep unsafe code outside exact-session.

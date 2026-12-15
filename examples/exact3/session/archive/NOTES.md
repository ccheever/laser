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

For the archive with retained values use ses_archive_begin on an empty
u64 loan, grow it to the returned word count and retry until zero. The
session and epoch identify one resident. Its second u64 loan is the pool
and starts empty. Both loans must preserve the previous contents when
they grow. Call ses_archive_retain with a typed positional projection
including a present Requested, sequence placeholder and valid UTF-8.
The trusted projection supplies the complete schema in declaration
order. A nonzero result identifies the assigned RAM slot. On zero,
need[0] and need[1] are the two loan sizes requested in words. Grow each
nonzero request and retry. Two zeros mean an invalid call. The resident
must check representability before growing either loan.

The adapter measures the typed value with u64 counters before making
a loan. Pass word and byte counts to ses_archive_route. Route zero uses
the ordinary retain protocol through ses_archive_receive. For either
nonzero route, lend only the capability, presence flag and sequence,
then keep the typed value in the one-based slot returned by K. The
displaced value stays available through spill. The pending value
0xfffffffe requests projection of a typed value when the block pool
cannot grow further. For 0xffffffff the individual tape exceeds the
slice range. Lend the capability with an absent Requested and the
assigned spill sequence. K checks the compact line against the budget.
These identifiers cannot overlap block numbers. A known live RAM slot
with zero extent refers to this typed backing.

An ordinary pending ID in ses_archive_view identifies a displaced chain.
Call ses_archive_extent with slot zero. The high 32 bits give the word
count and the low 32 bits give the UTF-8 byte count. ses_archive_project
fills those output loans and applies the spill sequence. Encode and
start ses_archive_spill before another retain. Poll and acknowledge
actions until op 0. Return 99 rejects misuse. Do not retain views across
a suspension. The pending host request carries the identity to echo.
The next admitted write can recycle the former spill chain.

For why, start ses_archive_find with an explicit generation presence
bit. Drive any reads to completion. The result tag uses the parent
enum convention. A found result uses a one-based RAM slot or zero for
a validated disk span identified by segment, byte offset and count.
An expired result uses 1 for uncertain and 0 for exact. Query
ses_archive_has_reference only after a successful qualified find cycle.
Close drains one outstanding operation, removes the two files, removes
the directory and releases its descriptor. Release all storage on end.

The lower-level ses_archive_new and ses_archive_put calls remain
available for a caller with a separate indexed payload pool. Use one
storage mode for the lifetime of a store. Both use the same insertion
order, retirement filters, file protocol and lookup rules. An entry's
sequence does not set the local spill clock. Replacing a row invalidates
the published lookup. In the retained form, project a found RAM slot
using ses_archive_extent and ses_archive_project as above.

The runtime binding list and captured stock and integrated failure output
are in evidence.json. The closest dependent used here is
exact-session-host-engine. The integration harness stages a private
archive-ffi crate in scratch to keep unsafe code outside exact-session.

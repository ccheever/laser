# Frames

Use the ordered join. The shared vocabulary includes nested records
and tags that exceed the current native plain field import format.

## For the lead

No changes to frozen types requested. The root ledger now contains
no duplicate Frames claims. The 16 group paths total 5,661 lines
by wc -l. On the compiler transition the merged ledger tool rejected
Delivery's older pin. The independent path check across all group
ledgers still passed. Include Update 3 in the transitional set while
moving to the next pin.

The immutable u64 token specialization now calls Reads and Looks.
Use gc_frames_new and gc_looks_default with fresh zeroed session loans.
Keep the key bytes stable across retained rows and change logs. Supply
one alternate bank for turns and dependencies. Read s.bank only after
gc_frames_publish succeeds. Retire claims before another attempt.

Each bank has separate turn and dependency slices, respectively two
and four u64s per entry. A dependency carries scope, tag and two words
from the Reads representation. Lend current turns to gc_frames_group
and current dependencies to gc_frames_begin, gc_frames_targets and
gc_frames_publish. Lend the alternate bank for all edits. Old rows
remain live on refusal. Advance only after successful publication.
Use distinct loans for active scopes, seven-word declarations and
the three-word token pool. Reserve the Looks edit, release, log, row,
order and free lists described in [Looks](../looks/NOTES.md).
Supply the pending break span on success and preserve its storage
until readers finish. The immutable specialization has no projection
callback. The look deadline here is a supplied u64.

Use the lead's base/data.join once. gc_frames_name and gc_frames_ordered
append canonical bytes with the shared data codec. Pass the original
offset and the difference between the returned end and that offset
as the key span. On GD_NONE leave the cursor in place and abandon
the candidate. Reserve 0xffffffff as the error end.

## Additional interfaces

Use `gc_frames_fold_step` for arbitrary caller-supplied operations.
Keep a code and a typed payload together for the lifetime of the
returned function. Start each invocation with state and event zero.
Acknowledge the column request before accessing the cache. Feed the
query in entity order and acknowledge exhaustion only after it returns.
Publish the payload with code 5 only when the machine requests it.
Each nested call reads the current slot code, including at exhaustion.
An interrupted caller discards its cursor. The closed u32 version uses
the same transition rule.

Use `gc_frames_delta` for a single scope's ordered dependency changes.
Start with both original lengths and zero cursors. The returned bounds
and cursors are carried unchanged to the next call. Actions 1 through 4
request equality of the two indicated entries. Actions 5 and 6 request
a removal at i or a staged insert at j. Acknowledge either edit with
same=false. Action 7 ends the batch. Keep both slices stable throughout.
Store must settle the edits on the spare after committing the batch.

## Retained rows

Use `gc_frames_refresh` only for unchanged keys, owners and deadlines
with a stable dependency bank. Lend Looks rows, order, free slots, log
and retired storage under the existing Looks contract. A hint consists
of three u64 words, the slot, its saved nonzero birth and the immutable
token. Supply the active physical slots in increasing order. The planner
checks the bound before narrowing the slot. An unchanged value borrows
its current token. For a change the producer supplies a new claim and
keeps it on failure. Only success transfers that claim. The former value
becomes the visible previous token, and the previous-previous claim, if
present, is retired. Drain those claims before the next transaction.

Status 1 requests the general path for a stale or unsorted hint. Status
2 requests storage and 3 reports invalid input or session state. Ignore
all scratch output on refusal. On a successful plan use only the first
`changed` ten-word edit descriptors. The publish helper copies the
Looks header and installs it after the entire batch succeeds.

### Update 6

At b6a8643bd7 the core import probe writes GcProgress without GcStatus
and stops with LSR0101. Please include the defining declarations of
nested records and import their dependencies directly. A sum field
still needs its own handling. Both targets built from the unmodified
200-file joined.lsrk directly, with 6,815 approved of 12,410 sites.
The aggregate newline ledger passed. Please provide the shared World
read loan and positioned mark cursor, typed Look list dispatch and
prepared owner and reader index when available. Frames keeps its own
closed game providers until these contracts land.

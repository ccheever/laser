# Frames

Use the ordered join. The shared vocabulary includes nested records
and tags that exceed the current native plain field import format.

## For the lead

No changes to frozen types requested. The root coverage.csv still
contains 16 Frames planning rows at rung 0. For the R6 audit count each
path once via the aggregate ledger. The coordinator should keep
planning rows in GROUPS.tsv only when splitting the root ledger. The
group ledger follows the brief's newline counts, totaling 5,661.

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

The aggregate validation attempt with `python3 -B ../oracle/ledger.py
--groups` stopped at Delivery's 378c10b8 receipt. The root receipt
names dc92ac9b and the current environment names 2f0700f0. Refresh
those receipts in their own lanes. The Frames ledger matches GROUPS.tsv
exactly and none of the other group ledgers claims a Frames path.

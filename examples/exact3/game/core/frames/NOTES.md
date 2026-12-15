# Frames

Use the ordered join. The shared vocabulary includes nested records
and tags that exceed the current native plain field import format.

## For the lead

No changes to frozen types requested.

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

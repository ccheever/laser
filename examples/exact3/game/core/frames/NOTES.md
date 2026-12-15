# Frames

Use the ordered join. The shared vocabulary includes nested records
and tags that exceed the current native plain field import format.

## For the lead

The 16 Frames paths total 5,661 lines by wc -l. The combined
ledger with --groups --newlines accepts them. No frozen type change
is needed for the closed games.

The core import probe at b6a8643bd7 emitted GcProgress without
GcStatus and stopped with LSR0101 and LSR0203. Include the defining
declarations of nested records and import their dependencies directly.
A sum field still needs its own handling. Building the unmodified
201-source join directly passed on both targets with 6,815 approved
of 12,411 sites.

The remaining integrated paths need these shared interfaces.

* World and Reads should lend a read-only generation across the game
  call with revision-specific column pages, row mark probes, generation
  checks and the charged visit counts. The current flattened mark
  input already visits unrelated rows before the first member probe.
* Looks should expose the registered producer per Look id, including
  comparison, clone, deadline, projection and resumable release by
  copy id. The immutable token contract below remains usable.
* Looks and Store should expose prepare, commit and settle on a spare
  owner and reader index that accepts the complete owner and type key.
  The private games use their fixed owner projections until then.

## Session loans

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

## Staged cleanup

Pass action and index zero for a fresh scope. Keep the scope active
until gc_frames_cleanup returns action 6. Actions 1 and 2 release the
current value and spare respectively. Action 3 clears the local drop
flag, 4 contracts the bank and 5 releases a dead scope. Take each
value out of its slot before calling a destructor. On interruption
restart at the top active scope. Action 7 reports an invalid cursor.
